//! Round 613 Batch EB -- dump-numeric alignment of 28 tiny functions (12..17 B).
//!
//! Code bytes and observed globals come from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) loaded through `tools/research/dump_align_kit.py`, which
//! maps VAs through each `*.full.bin.ranges.json` sidecar.  Hex-Rays reference:
//! `re/decompiled/all/<EA>_<name>.c`.  No reference-image or perceptual metric
//! is used.
//!
//! Observed highlights:
//! * 0x0047C1E0..0x0051ACE0: seven 13-byte bodies store EAX to [EBP-4] and
//!   leave EAX unchanged (decoded as an empty body, but the value is passed through).
//! * 0x0045EE30..0x0052EC10: seven identical 15-byte bodies store EAX, then XOR
//!   EAX,EAX; 0x0054AB60 is a distinct 17-byte zero-return stub with alignment LEAs.
//! * 0x0047C1F0 writes 0x0082651C to 0x005B3850; 0x00490310 and 0x00517A90
//!   clear 0x00729434 and 0x00853690 respectively.
//! * 0x005590C0's declared 16 bytes end in an alignment `lea`; the NOT-taken path
//!   falls through to 0x005590D0 (`mov eax,1; ret`) while the taken JNE lands on
//!   0x005590E0 (`xor eax,eax; ret`).  Both islands are pinned as dump bytes below.

#![allow(dead_code)]

/// Dump order used by every `R613EB_*` per-dump array.
pub const R613EB_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA and body size of each target (identical code in 7/7 dumps).
pub const R613EB_EAS: [u32; 28] = [
    0x00566AA0, 0x0047C1E0, 0x004BE3A0, 0x004E5980, 0x004E5990, 0x004E5B90, 0x0051A9C0, 0x0051ACE0,
    0x004010A0, 0x0045EE30, 0x0046F900, 0x0047C1F0, 0x0047D6D0, 0x00490310, 0x00513AE0, 0x00513AF0,
    0x00516330, 0x00517A90, 0x0052EC10, 0x00560590, 0x00572998, 0x0054F930, 0x005590C0, 0x00565DF0,
    0x0054AB60, 0x00557C10, 0x005605A0, 0x0056C790,
];

pub const R613EB_SIZES: [u16; 28] = [
    12, 13, 13, 13, 13, 13, 13, 13, 14, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 16, 16, 16,
    17, 17, 17, 17,
];

pub const R613EB_CODE_SHA256: [&str; 28] = [
    "438dc820b8032c41433fb4ac655b95f8f33e263d20d33c5e3a03fa92d058dffe",
    "5d3cacb72e531e932857736ebdf8800b1a8a3a1782c40e2f742f1c4b7a8369c4",
    "5d3cacb72e531e932857736ebdf8800b1a8a3a1782c40e2f742f1c4b7a8369c4",
    "5d3cacb72e531e932857736ebdf8800b1a8a3a1782c40e2f742f1c4b7a8369c4",
    "5d3cacb72e531e932857736ebdf8800b1a8a3a1782c40e2f742f1c4b7a8369c4",
    "5d3cacb72e531e932857736ebdf8800b1a8a3a1782c40e2f742f1c4b7a8369c4",
    "5d3cacb72e531e932857736ebdf8800b1a8a3a1782c40e2f742f1c4b7a8369c4",
    "5d3cacb72e531e932857736ebdf8800b1a8a3a1782c40e2f742f1c4b7a8369c4",
    "9b883edbd78a7e1ca5deffadeffd94d0160777ccdf9d26af1722ab158dadd439",
    "7400eadaa4332d0542d373d0e022dcc465e672cd48a7472a0f963514499b6962",
    "7400eadaa4332d0542d373d0e022dcc465e672cd48a7472a0f963514499b6962",
    "b2065a804a9c8c3261b72260f71fb87dc27524c6d87f115dfe19d939f18545a8",
    "7400eadaa4332d0542d373d0e022dcc465e672cd48a7472a0f963514499b6962",
    "9837a13ec98cd2f3252ca9d0fe6096af4bac9401b62b25f41f1856a05d7d55a0",
    "7400eadaa4332d0542d373d0e022dcc465e672cd48a7472a0f963514499b6962",
    "7400eadaa4332d0542d373d0e022dcc465e672cd48a7472a0f963514499b6962",
    "7400eadaa4332d0542d373d0e022dcc465e672cd48a7472a0f963514499b6962",
    "739fa7318af5bba4d033b3f887d79014b332d61bf076e763bef8e0481f342d80",
    "7400eadaa4332d0542d373d0e022dcc465e672cd48a7472a0f963514499b6962",
    "85c93324b0dffabc2dba5e60e948c02e320a8eb582d05d4f9010998d29812acf",
    "2d94933fe5709b9d415379b4c8c44af9b61794cbd0f7236a2600595ab7affdee",
    "3fd1a25cd0af5ebc31ca98dca0a8917c2327bf18b9d3d771f5d57f05e718bb30",
    "43846af5465523b72ba14a5c5b2fa32e8eec7f05aced4ccc0b7f4aea8385b487",
    "6b17766445f9ccea8be9b94aff8abad19bcb6dbe4982e5797e0689e2858ab7a5",
    "a676a42ddb68d0cc459ea045a7346aa775e23ec907870f09252f8a8d75d1eee8",
    "59fd0b7fb54c49c66ef669e1e666b22e4d09808004399bc4fb282578ea359b6e",
    "3cdb36df851f634db4ee1807a9dc8da08785bd6d7a36d3ddfd9ca4e50b97ebec",
    "4cd88569c14fc0d399a0c92a5726054bf8409621249aa73487f353ac366e63ef",
];

pub const R613EB_CODE_FNV64: [u64; 28] = [
    0x51297D41BCD1CC1B,
    0x50C734D8E57ACC7A,
    0x50C734D8E57ACC7A,
    0x50C734D8E57ACC7A,
    0x50C734D8E57ACC7A,
    0x50C734D8E57ACC7A,
    0x50C734D8E57ACC7A,
    0x50C734D8E57ACC7A,
    0x6F24809B6F028B6F,
    0x198832CA9F52DE3B,
    0x198832CA9F52DE3B,
    0x6E289E2FBDCBD30C,
    0x198832CA9F52DE3B,
    0xB8F394028AF3022F,
    0x198832CA9F52DE3B,
    0x198832CA9F52DE3B,
    0x198832CA9F52DE3B,
    0x57B1560155FFA010,
    0x198832CA9F52DE3B,
    0xD9D860977DCD1EB9,
    0x2A0C7AEAE9A70B6B,
    0x9CC9194FB3E67744,
    0x3F71616EE478C2D7,
    0xC6D10E172895746B,
    0x39DDB1A929DB9046,
    0x271AFF37540E37CB,
    0x066C12BB1853FA99,
    0xA523CAC1EB1398C4,
];

/// Dumped code bytes at each EA (pairfinal; identical in all 7 dumps).
pub const R613EB_CODE: [&[u8]; 28] = [
    &[
        0x56, 0x57, 0x51, 0xE8, 0xE4, 0xFF, 0xFF, 0xFF, 0x59, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0xE8, 0xB5, 0xFF, 0xFF, 0xFF, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xC7, 0x05, 0x50, 0x38, 0x5B, 0x00, 0x1C, 0x65, 0x82, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x89, 0x15, 0x34, 0x94, 0x72, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x89, 0x15, 0x90, 0x36, 0x85, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x89, 0xD0, 0x89, 0xDA, 0x8B, 0x1D, 0x20, 0xED, 0x9E, 0x00, 0xE9, 0x02, 0x77, 0xFE, 0xFF,
    ],
    &[
        0xBA, 0x01, 0x00, 0x00, 0x00, 0xB8, 0x28, 0xAC, 0x5A, 0x00, 0xE9, 0xC9, 0x01, 0x00, 0x00,
    ],
    &[
        0x51, 0x52, 0x50, 0x68, 0x90, 0x14, 0x55, 0x00, 0xE8, 0x59, 0xEF, 0x03, 0x00, 0x5A, 0x59,
        0xC3,
    ],
    &[
        0x8B, 0x40, 0x14, 0x66, 0x83, 0x78, 0x06, 0x00, 0x75, 0x16, 0x8D, 0x80, 0x00, 0x00, 0x00,
        0x00,
    ],
    &[
        0x52, 0x89, 0xC2, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x83, 0xC0, 0x34, 0x5A,
        0xC3,
    ],
    &[
        0x31, 0xC0, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x92, 0x00, 0x00, 0x00, 0x00, 0x8B,
        0xC0, 0xC3,
    ],
    &[
        0x53, 0x51, 0x8D, 0x48, 0x08, 0x89, 0xD3, 0x89, 0xCA, 0xE8, 0x42, 0x07, 0x00, 0x00, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x89, 0xD0, 0x89, 0xDA, 0x8B, 0x1D, 0x20, 0xED, 0x9E, 0x00, 0x01, 0xD2, 0xE9, 0xF0, 0x76,
        0xFE, 0xFF,
    ],
    &[
        0x53, 0x51, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x31, 0xDB, 0xE8, 0x02, 0xFC, 0xFF, 0xFF, 0x59,
        0x5B, 0xC3,
    ],
];

/// Direct relative transfers in each body: (opcode offset, target EA).
/// Opcodes are E8 call, E9 tail-jump and 75 short JNE.
pub const R613EB_LINKS: [&[(u16, u32)]; 28] = [
    &[(3, 0x00566A8C)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(6, 0x00401060)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(10, 0x00547CA1)],
    &[(10, 0x00572B70)],
    &[(8, 0x0058E896)],
    &[(8, 0x005590E0)],
    &[],
    &[],
    &[(9, 0x00558360)],
    &[(12, 0x00547CA1)],
    &[(9, 0x0056C3A0)],
];

pub const R613EB_DWORD_5B3850: [u32; 7] = [
    0x0082651C, 0x0082651C, 0x0082651C, 0x0082651C, 0x0082651C, 0x0082651C, 0x0082651C,
];
pub const R613EB_DWORD_82651C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R613EB_DWORD_729434: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R613EB_DWORD_853690: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R613EB_DWORD_9EED20: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R613EB_DWORD_58F4B4: [u32; 7] = [
    0x739AE180, 0x73B3E180, 0x73B3E180, 0x73B3E180, 0x73B3E180, 0x73A4E180, 0x73A4E180,
];

pub const R613EB_572998_MSG: u32 = 0x005A_AC28;
pub const R613EB_572998_FLAG: u32 = 1;
pub const R613EB_572998_TAIL: u32 = 0x0057_2B70;

pub const R613EB_CSTR_5AAC28: [&str; 7] = ["return from \"terminate\" function!"; 7];
pub const R613EB_BYTES_5590D0: [[u8; 6]; 7] = [[0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3]; 7];
pub const R613EB_BYTES_5590E0: [[u8; 3]; 7] = [[0x31, 0xC0, 0xC3]; 7];
pub const R613EB_BYTES_58E896: [[u8; 6]; 7] = [[0xFF, 0x25, 0xB4, 0xF4, 0x58, 0x00]; 7];

pub const R613EB_47C1F0_SLOT: u32 = 0x005B_3850;
pub const R613EB_47C1F0_VALUE: u32 = 0x0082_651C;
pub const R613EB_490310_SLOT: u32 = 0x0072_9434;
pub const R613EB_517A90_SLOT: u32 = 0x0085_3690;
pub const R613EB_560590_FILL_SLOT: u32 = 0x009E_ED20;
pub const R613EB_54F930_CALLBACK: u32 = 0x0055_1490;
pub const R613EB_54F930_IAT_SLOT: u32 = 0x0058_F4B4;
pub const R613EB_557C10_LEA_OFFSET: u32 = 8;
pub const R613EB_565DF0_BIAS: u32 = 52;

/// Resolve a rel32 CALL/JMP or rel8 JNE at `off` inside dumped code at `ea`.
pub fn r613eb_branch_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let op = *code.get(off)?;
    let (len, rel): (usize, i64) = match op {
        0xE8 | 0xE9 => {
            let b = code.get(off + 1..off + 5)?;
            (5, i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as i64)
        }
        0x75 => (2, *code.get(off + 1)? as i8 as i64),
        _ => return None,
    };
    let target = (ea as i64)
        .wrapping_add(off as i64)
        .wrapping_add(len as i64)
        .wrapping_add(rel);
    Some(target as u32)
}

fn r613eb_fnv64(bytes: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// sub_566AA0: save ESI/EDI/ECX, call sub_566A8C with the same ECX/EDI/ESI,
/// restore them, return the callee's EAX.
pub fn r613eb_566aa0<R>(
    ecx: u32,
    edi: u32,
    esi: u32,
    callee: impl FnOnce(u32, u32, u32) -> R,
) -> R {
    callee(ecx, edi, esi)
}

/// The seven identical 13-byte bodies: store EAX into the scratch local but
/// never overwrite EAX, so the argument is returned unchanged.
pub fn r613eb_47c1e0(eax: u32) -> u32 {
    eax
}
pub fn r613eb_4be3a0(eax: u32) -> u32 {
    eax
}
pub fn r613eb_4e5980(eax: u32) -> u32 {
    eax
}
pub fn r613eb_4e5990(eax: u32) -> u32 {
    eax
}
pub fn r613eb_4e5b90(eax: u32) -> u32 {
    eax
}
pub fn r613eb_51a9c0(eax: u32) -> u32 {
    eax
}
pub fn r613eb_51ace0(eax: u32) -> u32 {
    eax
}

/// sub_4010A0: zero EDX, call sub_401060(EAX), return its EAX.
pub fn r613eb_4010a0<R>(a1: u32, callee: impl FnOnce(u32, u32) -> R) -> R {
    callee(a1, 0)
}

/// The eight identical 15-byte bodies: store EAX to the local, XOR EAX,EAX.
pub fn r613eb_45ee30() -> u32 {
    0
}
pub fn r613eb_46f900() -> u32 {
    0
}
pub fn r613eb_47d6d0() -> u32 {
    0
}
pub fn r613eb_513ae0() -> u32 {
    0
}
pub fn r613eb_513af0() -> u32 {
    0
}
pub fn r613eb_516330() -> u32 {
    0
}
pub fn r613eb_52ec10() -> u32 {
    0
}
pub fn r613eb_54ab60() -> u32 {
    0
}

/// sub_47C1F0: `mov dword ptr [0x005B3850], 0x0082651C`.
pub fn r613eb_47c1f0(slot: &mut u32) {
    *slot = R613EB_47C1F0_VALUE;
}

/// sub_490310: `xor edx,edx; mov [0x00729434],edx`.
pub fn r613eb_490310(slot: &mut u32) {
    *slot = 0;
}

/// sub_517A90: `xor edx,edx; mov [0x00853690],edx`.
pub fn r613eb_517a90(slot: &mut u32) {
    *slot = 0;
}

/// sub_560590: EDX->EAX, EBX->EDX, [0x009EED20]->EBX, tail-jump sub_547CA1.
pub fn r613eb_560590<R>(a1: u32, a2: u32, fill: u32, callee: impl FnOnce(u32, u32, u32) -> R) -> R {
    callee(a1, a2, fill)
}

/// sub_5605A0: same tail call, but EDX is doubled (`add edx,edx`).
pub fn r613eb_5605a0<R>(a1: u32, a2: u32, fill: u32, callee: impl FnOnce(u32, u32, u32) -> R) -> R {
    callee(a1, a2.wrapping_mul(2), fill)
}

/// sub_572998: EDX=1, EAX=&"return from \"terminate\" function!", tail-jump
/// __wcpp_4_fatal_runtime_error__ at 0x00572B70 (the stack argument is ignored).
pub fn r613eb_572998<R>(abort: impl FnOnce(u32, u32) -> R) -> R {
    abort(R613EB_572998_MSG, R613EB_572998_FLAG)
}

/// sub_54F930: DirectDrawEnumerateA(Callback=0x00551490, lpContext=ctx) via
/// the 0x0058E896 thunk (`jmp dword ptr [0x0058F4B4]`).
pub fn r613eb_54f930<R>(ctx: u32, enumerate: impl FnOnce(u32, u32) -> R) -> R {
    enumerate(R613EB_54F930_CALLBACK, ctx)
}

/// sub_5590C0: obj=[a1+0x14]; if word[obj+6]!=0 jump 0x005590E0 (return 0),
/// else fall through 0x005590D0 (return 1).
pub fn r613eb_5590c0(
    a1: u32,
    load_ptr: impl FnOnce(u32) -> u32,
    load_word: impl FnOnce(u32) -> u16,
) -> u32 {
    let obj = load_ptr(a1.wrapping_add(0x14));
    if load_word(obj.wrapping_add(6)) != 0 {
        0
    } else {
        1
    }
}

/// sub_565DF0: ((a1<<2)-a1)<<2 + 0x34 == 12*a1 + 52 (32-bit wrapping).
pub fn r613eb_565df0(a1: u32) -> u32 {
    let t = (a1 << 2).wrapping_sub(a1);
    (t << 2).wrapping_add(R613EB_565DF0_BIAS)
}

/// sub_557C10: ECX=EDX=EAX+8, EBX=old EDX, call sub_558360.
pub fn r613eb_557c10<R>(base: u32, extra: u32, callee: impl FnOnce(u32, u32, u32, u32) -> R) -> R {
    let p = base.wrapping_add(R613EB_557C10_LEA_OFFSET);
    callee(base, p, p, extra)
}

/// sub_56C790: ECX=1, EBX=0, call sub_56C3A0(EAX=a1, EDX=a2).
pub fn r613eb_56c790<R>(a1: u32, a2: u32, callee: impl FnOnce(u32, u32, u32, u32) -> R) -> R {
    callee(a1, a2, 1, 0)
}

mod tests {
    use super::*;
    use std::cell::Cell;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    #[test]
    fn r613eb_code_table_and_links_match_dump() {
        assert_eq!(R613EB_EAS.len(), 28);
        assert_eq!(R613EB_SIZES.len(), 28);
        assert_eq!(R613EB_CODE.len(), 28);
        assert_eq!(R613EB_LINKS.len(), 28);
        assert_eq!(R613EB_EAS[0], 0x0056_6AA0);
        assert_eq!(R613EB_SIZES[0], 12);
        assert_eq!(R613EB_EAS[1], 0x0047_C1E0);
        assert_eq!(R613EB_EAS[27], 0x0056_C790);
        assert_eq!(R613EB_SIZES[27], 17);
        let mut links = 0usize;
        for i in 0..28 {
            assert_eq!(R613EB_CODE[i].len(), R613EB_SIZES[i] as usize, "index {i}");
            assert_eq!(
                r613eb_fnv64(R613EB_CODE[i]),
                R613EB_CODE_FNV64[i],
                "index {i}"
            );
            for &(off, target) in R613EB_LINKS[i] {
                assert_eq!(
                    r613eb_branch_target(R613EB_CODE[i], R613EB_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} transfer at +{}",
                    R613EB_EAS[i],
                    off
                );
                links += 1;
            }
        }
        assert_eq!(links, 9);
        assert_eq!(
            R613EB_CODE_SHA256[0],
            "438dc820b8032c41433fb4ac655b95f8f33e263d20d33c5e3a03fa92d058dffe"
        );
        assert_eq!(R613EB_CODE_FNV64[0], 0x5129_7D41_BCD1_CC1B);
        assert_eq!(
            R613EB_CODE_SHA256[27],
            "4cd88569c14fc0d399a0c92a5726054bf8409621249aa73487f353ac366e63ef"
        );
        assert_eq!(R613EB_CODE_FNV64[27], 0xA523_CAC1_EB13_98C4);
    }

    #[test]
    fn r613eb_566aa0_and_4010a0_forward_register_arguments() {
        let seen = Cell::new((0u32, 0u32, 0u32));
        let ret = r613eb_566aa0(0x1111_2222, 0x3333_4444, 0x5555_6666, |a, b, c| {
            seen.set((a, b, c));
            0x99
        });
        assert_eq!(seen.get(), (0x1111_2222, 0x3333_4444, 0x5555_6666));
        assert_eq!(ret, 0x99);
        assert_eq!(R613EB_LINKS[0], &[(3, 0x0056_6A8C)]);

        let seen = Cell::new((0u32, 0u32));
        let ret = r613eb_4010a0(0x1234_5678, |a, d| {
            seen.set((a, d));
            0x77
        });
        assert_eq!(seen.get(), (0x1234_5678, 0));
        assert_eq!(ret, 0x77);
        assert_eq!(R613EB_LINKS[8], &[(6, 0x0040_1060)]);
    }

    #[test]
    fn r613eb_thirteen_byte_identity_batch_preserves_eax() {
        let fns: [fn(u32) -> u32; 7] = [
            r613eb_47c1e0,
            r613eb_4be3a0,
            r613eb_4e5980,
            r613eb_4e5990,
            r613eb_4e5b90,
            r613eb_51a9c0,
            r613eb_51ace0,
        ];
        for (i, f) in fns.iter().enumerate() {
            let idx = i + 1;
            assert_eq!(R613EB_CODE[idx], R613EB_CODE[1], "index {idx}");
            assert_eq!(R613EB_CODE_SHA256[idx], R613EB_CODE_SHA256[1]);
            assert_eq!(R613EB_SIZES[idx], 13);
            for v in [0u32, 1, 0x7FFF_FFFF, 0xDEAD_BEEF] {
                assert_eq!(f(v), v);
            }
        }
        assert_eq!(
            R613EB_CODE[1],
            &[0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3]
        );
    }

    #[test]
    fn r613eb_fifteen_byte_zero_batch_returns_zero() {
        let fns: [fn() -> u32; 7] = [
            r613eb_45ee30,
            r613eb_46f900,
            r613eb_47d6d0,
            r613eb_513ae0,
            r613eb_513af0,
            r613eb_516330,
            r613eb_52ec10,
        ];
        let idxs = [9usize, 10, 12, 14, 15, 16, 18];
        for (f, idx) in fns.iter().zip(idxs) {
            assert_eq!(R613EB_CODE[idx], R613EB_CODE[9], "index {idx}");
            assert_eq!(R613EB_CODE_SHA256[idx], R613EB_CODE_SHA256[9]);
            assert_eq!(R613EB_SIZES[idx], 15);
            assert_eq!(f(), 0);
        }
        assert_eq!(
            R613EB_CODE[9],
            &[
                0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
                0xC3
            ]
        );
    }

    #[test]
    fn r613eb_54ab60_zero_via_xor_eax() {
        assert_eq!(R613EB_SIZES[24], 17);
        assert_eq!(
            R613EB_CODE[24],
            &[
                0x31, 0xC0, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x92, 0x00, 0x00, 0x00, 0x00,
                0x8B, 0xC0, 0xC3
            ]
        );
        assert_eq!(R613EB_CODE_FNV64[24], 0x39DD_B1A9_29DB_9046);
        assert_eq!(r613eb_54ab60(), 0);
    }

    #[test]
    fn r613eb_47c1f0_stores_82651c_global() {
        assert_eq!(R613EB_DWORD_5B3850, [0x0082_651C; 7]);
        assert_eq!(R613EB_DWORD_82651C, [0; 7]);
        assert_eq!(R613EB_47C1F0_SLOT, 0x005B_3850);
        assert_eq!(R613EB_47C1F0_VALUE, 0x0082_651C);
        for seed in [0u32, 0x1234_5678, 0xFFFF_FFFF] {
            let mut slot = seed;
            r613eb_47c1f0(&mut slot);
            assert_eq!(slot, 0x0082_651C);
        }
        assert_eq!(
            R613EB_CODE[11],
            &[
                0x55, 0x89, 0xE5, 0xC7, 0x05, 0x50, 0x38, 0x5B, 0x00, 0x1C, 0x65, 0x82, 0x00, 0x5D,
                0xC3
            ]
        );
    }

    #[test]
    fn r613eb_490310_and_517a90_clear_dump_globals() {
        assert_eq!(R613EB_DWORD_729434, [0; 7]);
        assert_eq!(R613EB_DWORD_853690, [0; 7]);
        assert_eq!(R613EB_490310_SLOT, 0x0072_9434);
        assert_eq!(R613EB_517A90_SLOT, 0x0085_3690);
        let mut a = 0xFFFF_FFFF;
        let mut b = 0x1234_5678;
        r613eb_490310(&mut a);
        r613eb_517a90(&mut b);
        assert_eq!((a, b), (0, 0));
        assert_eq!(
            &R613EB_CODE[13][6..12],
            [0x89, 0x15, 0x34, 0x94, 0x72, 0x00]
        );
        assert_eq!(
            &R613EB_CODE[17][6..12],
            [0x89, 0x15, 0x90, 0x36, 0x85, 0x00]
        );
    }

    #[test]
    fn r613eb_560590_and_5605a0_tailcall_547ca1_with_9eed20() {
        assert_eq!(R613EB_DWORD_9EED20, [0; 7]);
        assert_eq!(R613EB_LINKS[19], &[(10, 0x0054_7CA1)]);
        assert_eq!(R613EB_LINKS[26], &[(12, 0x0054_7CA1)]);
        for &fill in &R613EB_DWORD_9EED20 {
            let seen = Cell::new((0u32, 0u32, 0u32));
            let ret = r613eb_560590(0x1234, 0x5678, fill, |a, b, c| {
                seen.set((a, b, c));
                0x99
            });
            assert_eq!(seen.get(), (0x1234, 0x5678, fill));
            assert_eq!(ret, 0x99);

            let seen = Cell::new((0u32, 0u32, 0u32));
            let ret = r613eb_5605a0(0x1234, 0x100, fill, |a, b, c| {
                seen.set((a, b, c));
                0x77
            });
            assert_eq!(seen.get(), (0x1234, 0x200, fill));
            assert_eq!(ret, 0x77);
        }
        assert_eq!(r613eb_5605a0(7, 0x8000_0000, 9, |_, b, _| b), 0);
    }

    #[test]
    fn r613eb_572998_tailcalls_fatal_with_terminate_message() {
        assert_eq!(
            R613EB_CSTR_5AAC28,
            ["return from \"terminate\" function!"; 7]
        );
        assert_eq!(R613EB_LINKS[20], &[(10, 0x0057_2B70)]);
        assert_eq!(R613EB_572998_MSG, 0x005A_AC28);
        assert_eq!(R613EB_572998_FLAG, 1);
        assert_eq!(R613EB_572998_TAIL, 0x0057_2B70);
        let seen = Cell::new((0u32, 0u32));
        let res = catch_unwind(AssertUnwindSafe(|| {
            r613eb_572998(|msg, flag| {
                seen.set((msg, flag));
                panic!("stop after capturing fatal-runtime arguments");
            })
        }));
        assert!(res.is_err());
        assert_eq!(seen.get(), (0x005A_AC28, 1));
    }

    #[test]
    fn r613eb_54f930_enumerates_directdraw_with_callback() {
        assert_eq!(
            R613EB_DWORD_58F4B4,
            [
                0x739A_E180,
                0x73B3_E180,
                0x73B3_E180,
                0x73B3_E180,
                0x73B3_E180,
                0x73A4_E180,
                0x73A4_E180
            ]
        );
        assert_eq!(
            R613EB_BYTES_58E896,
            [[0xFF, 0x25, 0xB4, 0xF4, 0x58, 0x00]; 7]
        );
        assert_eq!(R613EB_LINKS[21], &[(8, 0x0058_E896)]);
        assert_eq!(&R613EB_CODE[21][3..8], [0x68, 0x90, 0x14, 0x55, 0x00]);
        assert_eq!(
            u32::from_le_bytes([
                R613EB_BYTES_58E896[0][2],
                R613EB_BYTES_58E896[0][3],
                R613EB_BYTES_58E896[0][4],
                R613EB_BYTES_58E896[0][5]
            ]),
            R613EB_54F930_IAT_SLOT
        );
        let seen = Cell::new((0u32, 0u32));
        let ret = r613eb_54f930(0xCAFE_BABE, |cb, ctx| {
            seen.set((cb, ctx));
            0x8000_4005u32
        });
        assert_eq!(seen.get(), (0x0055_1490, 0xCAFE_BABE));
        assert_eq!(ret, 0x8000_4005);
    }

    #[test]
    fn r613eb_5590c0_returns_zero_on_nonzero_word_else_one() {
        assert_eq!(
            R613EB_BYTES_5590D0,
            [[0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3]; 7]
        );
        assert_eq!(R613EB_BYTES_5590E0, [[0x31, 0xC0, 0xC3]; 7]);
        assert_eq!(R613EB_LINKS[22], &[(8, 0x0055_90E0)]);
        assert_eq!(&R613EB_CODE[22][8..10], [0x75, 0x16]);
        for &(word, expected) in &[(0u16, 1u32), (1, 0), (0x8000, 0), (0xFFFF, 0)] {
            let seen_ptr = Cell::new(0u32);
            let seen_word = Cell::new(0u32);
            let ret = r613eb_5590c0(
                0x1000,
                |addr| {
                    seen_ptr.set(addr);
                    0x2000
                },
                |addr| {
                    seen_word.set(addr);
                    word
                },
            );
            assert_eq!(ret, expected, "word {word:#x}");
            assert_eq!(seen_ptr.get(), 0x1014);
            assert_eq!(seen_word.get(), 0x2006);
        }
    }

    #[test]
    fn r613eb_565df0_scales_by_twelve_plus_fifty_two() {
        assert_eq!(R613EB_565DF0_BIAS, 52);
        for a in [0u32, 1, 2, 3, 10, 100, 0x1000_0000, 0xFFFF_FFFF] {
            assert_eq!(r613eb_565df0(a), a.wrapping_mul(12).wrapping_add(52));
        }
        assert_eq!(
            [0u32, 1, 2, 10, 0xFFFF_FFFF].map(r613eb_565df0),
            [52, 64, 76, 172, 40]
        );
    }

    #[test]
    fn r613eb_557c10_forwards_base_and_base_plus_eight() {
        assert_eq!(R613EB_LINKS[25], &[(9, 0x0055_8360)]);
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let ret = r613eb_557c10(0x1000, 0xDEAD_BEEF, |eax, edx, ecx, ebx| {
            seen.set((eax, edx, ecx, ebx));
            0x99
        });
        assert_eq!(seen.get(), (0x1000, 0x1008, 0x1008, 0xDEAD_BEEF));
        assert_eq!(ret, 0x99);
        assert_eq!(
            r613eb_557c10(0xFFFF_FFFC, 7, |eax, edx, ecx, ebx| [eax, edx, ecx, ebx]),
            [0xFFFF_FFFC, 4, 4, 7]
        );
    }

    #[test]
    fn r613eb_56c790_forwards_ecx_one_ebx_zero() {
        assert_eq!(R613EB_LINKS[27], &[(9, 0x0056_C3A0)]);
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let ret = r613eb_56c790(0x1234_5678, 0x9ABC_DEF0, |eax, edx, ecx, ebx| {
            seen.set((eax, edx, ecx, ebx));
            0x42
        });
        assert_eq!(seen.get(), (0x1234_5678, 0x9ABC_DEF0, 1, 0));
        assert_eq!(ret, 0x42);
    }
}
