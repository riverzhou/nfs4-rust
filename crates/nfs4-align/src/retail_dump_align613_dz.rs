//! Round 613 Batch DZ -- dump-numeric alignment of 28 tiny functions (6..8 B).
//!
//! Code bytes, tail-jump targets, common pointer references and observed
//! globals come from the seven sparse read-only dumps (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`,
//! `pause`) via `tools/research/dump_align_kit.py`, which maps VAs through
//! each `*.full.bin.ranges.json` sidecar.  No reference image or perceptual
//! metric is used.  `R613DZ_REFS[i]` lists pointer-sized little-endian
//! references to `R613DZ_EAS[i]` present in all seven dumps (these bodies
//! have no direct callers); five targets have none.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x00573D40 | 6 | `sub_573D40` | returns 8 (`mov eax,8; ret`) |
//! | 0x00548950 | 7 | `sub_548950` | increments dword_5C3A8C (`inc dword ptr [0x5C3A8C]; ret`) |
//! | 0x0054CA20 | 7 | `sub_54CA20` | EAX=0x5C44E0; tail jmp 0x54CA40 (ECX preserved) |
//! | 0x0054D630 | 7 | `sub_54D630` | EAX=0; tail jmp 0x566DA0 (ECX preserved) |
//! | 0x005519C0 | 7 | `sub_5519C0` | sar ebx,1; tail jmp 0x5649F0 |
//! | 0x005519D0 | 7 | `sub_5519D0` | add ebx,ebx; tail jmp 0x5649F0 |
//! | 0x00551A10 | 7 | `sub_551A10` | sar ebx,1; tail jmp 0x56AFAC |
//! | 0x00551A20 | 7 | `sub_551A20` | add ebx,ebx; tail jmp 0x56AFAC |
//! | 0x00551A60 | 7 | `sub_551A60` | sar ebx,1; tail jmp 0x564704 |
//! | 0x00551A70 | 7 | `sub_551A70` | add ebx,ebx; tail jmp 0x564704 |
//! | 0x00551AB0 | 7 | `sub_551AB0` | sar ebx,1; tail jmp 0x564868 |
//! | 0x00551AC0 | 7 | `sub_551AC0` | add ebx,ebx; tail jmp 0x564868 |
//! | 0x0055C9E0 | 7 | `sub_55C9E0` | increments dword_9EDAE0 (`inc dword ptr [0x9EDAE0]; ret`) |
//! | 0x0055C9F0 | 7 | `sub_55C9F0` | decrements dword_9EDAE0 (`dec dword ptr [0x9EDAE0]; ret`) |
//! | 0x0056B7C0 | 7 | `sub_56B7C0` | add ebx,ebx; tail jmp 0x548660 (callee receives ebx=2*a4) |
//! | 0x005804B0 | 7 | `sub_5804B0` | EAX=0; tail jmp 0x54A790 |
//! | 0x00585E90 | 7 | `sub_585E90` | EAX = dword[EAX+0xD4C] |
//! | 0x00586450 | 7 | `sub_586450` | EAX = dword[EAX+0xD4C] (byte-identical body) |
//! | 0x0054AF7D | 8 | `sub_54AF7D` | add eax,0x100; pop ecx; pop ebx; ret |
//! | 0x0054AF8A | 8 | `sub_54AF8A` | sub eax,0x100; pop ecx; pop ebx; ret |
//! | 0x0054AF92 | 8 | `sub_54AF92` | sub eax,0x200; pop ecx; pop ebx; ret |
//! | 0x0054E880 | 8 | `sub_54E880` | EAX=0x424D5144; ret 0x18 (stdcall, 6 stack args) |
//! | 0x00551A00 | 8 | `sub_551A00` | shl ebx,2; tail jmp 0x5649F0 |
//! | 0x00551A50 | 8 | `sub_551A50` | shl ebx,2; tail jmp 0x56AFAC |
//! | 0x00551AA0 | 8 | `sub_551AA0` | shl ebx,2; tail jmp 0x564704 |
//! | 0x00551AF0 | 8 | `sub_551AF0` | shl ebx,2; tail jmp 0x564868 |
//! | 0x0055A4F4 | 8 | `sub_55A4F4` | byte_9E6CB4 |= 2 |
//! | 0x0055AFB0 | 8 | `sub_55AFB0` | zero-extended byte_9EDAB3 (`xor eax,eax; mov al,[0x9EDAB3]; ret`) |

#![allow(dead_code)]

/// Dump order used by every `R613DZ_*` per-dump array.
pub const R613DZ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, and SHA-256/FNV-1a of the dumped code bytes (identical 7/7).
pub const R613DZ_EAS: [u32; 28] = [
    0x00573D40, 0x00548950, 0x0054CA20, 0x0054D630, 0x005519C0, 0x005519D0, 0x00551A10, 0x00551A20,
    0x00551A60, 0x00551A70, 0x00551AB0, 0x00551AC0, 0x0055C9E0, 0x0055C9F0, 0x0056B7C0, 0x005804B0,
    0x00585E90, 0x00586450, 0x0054AF7D, 0x0054AF8A, 0x0054AF92, 0x0054E880, 0x00551A00, 0x00551A50,
    0x00551AA0, 0x00551AF0, 0x0055A4F4, 0x0055AFB0,
];

pub const R613DZ_SIZES: [u16; 28] = [
    6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8,
];

pub const R613DZ_CODE_SHA256: [&str; 28] = [
    "accecba762116532de10ac30681ff4b25ad91fe217568ec41c8ffd67b9ef2bcf",
    "0ef15d83b11913ae8a41a3ef19e49744996e94b753c6b112c25e6bbc77743346",
    "c0411f55aa764dffba841c23f40370cf768ae346a1a1615adf009bd898691209",
    "cedc2426c5df9e62abb300d81665d2488a6b1a2bd30ac7513478cd59e2ddddfb",
    "c304545c62b33b8af9056b59b68c397226556543d900e2d229cf8a4ce6e570f5",
    "fa2ef3f4dc8dbe02a6f6cad63d3e694730dce46476a37157aab881233e34d743",
    "9fb4b39864dd38c153504d42499144f125bfc2236b768bc5e4bd501b4c9f7af2",
    "b1ee2cb65946b2c0e23272a60f32468e3898cdf4c711f9daef0af1b94a7bb72c",
    "19ff1b64086e84ac444806b119e950e0bf715ba419502bec098c551399f12d61",
    "d1f60784714eca6192d8eaff28e674b788635888e704bb8964c6bf159f58a8f1",
    "9ef6cd9d4e5f85fc78975a273e12f07eca42f5aad734c0747fa1bb204b1692d1",
    "3ec43e4b91b3a01caa0635b5d6e7c7fd10c6eb4d92d44f603f7b2496df3e888f",
    "d39ae5a72f2a92bde10764eacce154f41c38abc18c8665e593435b8571285b48",
    "5b149241db69a463c6f385bc0ac4ba43603a7e17bb756153217ec750af5f179e",
    "d99b4427857bfbc83d1664c6fa70409b30e4f91e925b524ef26f812b74a0c7d5",
    "e2e9568afe3b7aebe10201bf2e13f8f13bfea5be13bd0e7c0fa22cbae8df0bdf",
    "82e0a9b629c0e8210eccb0adad71b684df8cfa632267300c369b12e38dc87ab2",
    "82e0a9b629c0e8210eccb0adad71b684df8cfa632267300c369b12e38dc87ab2",
    "911eecd30a27bc3d1a9b2dde46d21b93c3e507ca9198bdfebdfc6774ab80313d",
    "bbab4afa36f33fbc63fb78a9842ba981ed322c915bb14343fd5eb04761b243d5",
    "cb9eee3eb4cedc9785aee0e12c85a5c711f23d933000e54b94eb8455598402c9",
    "c2260248b692173209c79d499c9f71eb67e40a8e54db6ffce3899d5adeb545c3",
    "eaa7c25c41f6fce611220687fd564b5cbf19d9da8cda843508c0a8042f9db176",
    "cc00095b9933aae7e9b68214e251b45b83ea51334629bf48ac613005addf7d14",
    "ae8cba7d37cdd5388493eb50bc61a79f541cb4849cd760967f51e5100f2b5bef",
    "9bae1f691a17d09161d0ff89650aeed488366e44de46f48dbbe21e84b474be53",
    "787ae6e7545f6a6a8661f9817c0fabe427f3dc4cf7f830b6ee8f388ccd94d6e5",
    "2983c2eb60811f4356c40941248386a85b21484adca671babbff248b3eeb88f3",
];

pub const R613DZ_CODE_FNV64: [u64; 28] = [
    0xA3DBCB2D9D6EF034,
    0x3C57B9CACAF08FD0,
    0x39D9B4C1475A1707,
    0x9F386535FA645516,
    0xCB44530D93826F44,
    0x5F66AEED75D4AA24,
    0xE24F0352FD3CDA7B,
    0x4B68203C6C46FCBB,
    0xB0F6AA922D0DEC74,
    0x1A0FC77B9C180EB4,
    0x0CD1B47CA8CC095F,
    0x75EAD16617D62B9F,
    0x22B3C5838BF3176A,
    0xA6DD834DC9374EE2,
    0x0A9A1C1983433457,
    0xD4F266DAB08B0739,
    0x2176CA300378D3BE,
    0x2176CA300378D3BE,
    0x50823D393AE5A93C,
    0xA0C2A45E109638E4,
    0x02323C90B83EEDEB,
    0x1EDD88F4F4E54AEF,
    0x92261B4E5D7973B8,
    0x51D19B2D657161D6,
    0xC47F93E8B0A1CF7D,
    0x0840FA41D211572A,
    0xF586A5558BD238DF,
    0xD508FDABC6526BF0,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R613DZ_CODE: [&[u8]; 28] = [
    &[0xB8, 0x08, 0x00, 0x00, 0x00, 0xC3],
    &[0xFF, 0x05, 0x8C, 0x3A, 0x5C, 0x00, 0xC3],
    &[0xB8, 0xE0, 0x44, 0x5C, 0x00, 0xEB, 0x19],
    &[0x31, 0xC0, 0xE9, 0x69, 0x97, 0x01, 0x00],
    &[0xD1, 0xFB, 0xE9, 0x29, 0x30, 0x01, 0x00],
    &[0x01, 0xDB, 0xE9, 0x19, 0x30, 0x01, 0x00],
    &[0xD1, 0xFB, 0xE9, 0x95, 0x95, 0x01, 0x00],
    &[0x01, 0xDB, 0xE9, 0x85, 0x95, 0x01, 0x00],
    &[0xD1, 0xFB, 0xE9, 0x9D, 0x2C, 0x01, 0x00],
    &[0x01, 0xDB, 0xE9, 0x8D, 0x2C, 0x01, 0x00],
    &[0xD1, 0xFB, 0xE9, 0xB1, 0x2D, 0x01, 0x00],
    &[0x01, 0xDB, 0xE9, 0xA1, 0x2D, 0x01, 0x00],
    &[0xFF, 0x05, 0xE0, 0xDA, 0x9E, 0x00, 0xC3],
    &[0xFF, 0x0D, 0xE0, 0xDA, 0x9E, 0x00, 0xC3],
    &[0x01, 0xDB, 0xE9, 0x99, 0xCE, 0xFD, 0xFF],
    &[0x31, 0xC0, 0xE9, 0xD9, 0xA2, 0xFC, 0xFF],
    &[0x8B, 0x80, 0x4C, 0x0D, 0x00, 0x00, 0xC3],
    &[0x8B, 0x80, 0x4C, 0x0D, 0x00, 0x00, 0xC3],
    &[0x05, 0x00, 0x01, 0x00, 0x00, 0x59, 0x5B, 0xC3],
    &[0x2D, 0x00, 0x01, 0x00, 0x00, 0x59, 0x5B, 0xC3],
    &[0x2D, 0x00, 0x02, 0x00, 0x00, 0x59, 0x5B, 0xC3],
    &[0xB8, 0x44, 0x51, 0x4D, 0x42, 0xC2, 0x18, 0x00],
    &[0xC1, 0xE3, 0x02, 0xE9, 0xE8, 0x2F, 0x01, 0x00],
    &[0xC1, 0xE3, 0x02, 0xE9, 0x54, 0x95, 0x01, 0x00],
    &[0xC1, 0xE3, 0x02, 0xE9, 0x5C, 0x2C, 0x01, 0x00],
    &[0xC1, 0xE3, 0x02, 0xE9, 0x70, 0x2D, 0x01, 0x00],
    &[0x80, 0x0D, 0xB4, 0x6C, 0x9E, 0x00, 0x02, 0xC3],
    &[0x31, 0xC0, 0xA0, 0xB3, 0xDA, 0x9E, 0x00, 0xC3],
];

/// `jmp rel8` (0xEB) / `jmp rel32` (0xE9) as `(offset-in-body, target)`.
pub const R613DZ_TAIL_JUMPS: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[(5, 0x0054CA40)],
    &[(2, 0x00566DA0)],
    &[(2, 0x005649F0)],
    &[(2, 0x005649F0)],
    &[(2, 0x0056AFAC)],
    &[(2, 0x0056AFAC)],
    &[(2, 0x00564704)],
    &[(2, 0x00564704)],
    &[(2, 0x00564868)],
    &[(2, 0x00564868)],
    &[],
    &[],
    &[(2, 0x00548660)],
    &[(2, 0x0054A790)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(3, 0x005649F0)],
    &[(3, 0x0056AFAC)],
    &[(3, 0x00564704)],
    &[(3, 0x00564868)],
    &[],
    &[],
];

/// Pointer-sized LE references to each EA found in all seven dumps.
pub const R613DZ_REFS: [&[u32]; 28] = [
    &[],
    &[],
    &[],
    &[],
    &[0x005C438C],
    &[0x005C4394, 0x005C4398],
    &[0x005C43B0],
    &[0x005C43B8, 0x005C43BC],
    &[0x005C43D4],
    &[0x005C43DC, 0x005C43E0],
    &[0x005C43F8],
    &[0x005C4400, 0x005C4404],
    &[0x0055CA4D, 0x005C3A08],
    &[0x0055CA09, 0x005C3A00, 0x005C3A04],
    &[
        0x005C6DD4, 0x005C6DF8, 0x005C6E64, 0x005C6E88, 0x005C6ED4, 0x005C6EF8, 0x005C6F64,
        0x005C6F88,
    ],
    &[0x005C8E58],
    &[0x00586044],
    &[0x005865DC],
    &[0x0054AF55],
    &[0x0054AF5D],
    &[0x0054AF61],
    &[0x0054EE9A],
    &[0x005C43A0],
    &[0x005C43C4],
    &[0x005C43E8],
    &[0x005C440C],
    &[0x005C955E],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R613DZ_DUMPS order).
// ---------------------------------------------------------------------------

/// `dword_5C3A8C` = 0x005C3A8C (incremented by `sub_548950`).
pub const R613DZ_DWORD_5C3A8C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `dword_9EDAE0` = 0x009EDAE0 (incremented/decremented by `sub_55C9E0`/`sub_55C9F0`).
pub const R613DZ_DWORD_9EDAE0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `byte_9E6CB4` = 0x009E6CB4 (OR 2 by `sub_55A4F4`; already 0x02 in all seven dumps).
pub const R613DZ_BYTE_9E6CB4: [u8; 7] = [0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02];

/// `byte_9EDAB3` = 0x009EDAB3 (zero-extended return value of `sub_55AFB0`).
pub const R613DZ_BYTE_9EDAB3: [u8; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

/// First 16 bytes at 0x005C44E0 (the constant EAX loaded by `sub_54CA20`).
pub const R613DZ_BYTES_5C44E0: [[u8; 16]; 7] = [
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
];

/// Decode an x86-32 `jmp rel8` (0xEB) or `jmp rel32` (0xE9) at `off` in a
/// dumped body.  Returns `None` for any other opcode or a truncated operand.
pub fn r613dz_jump_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    match *code.get(off)? {
        0xEB => {
            let rel = *code.get(off + 1)? as i8 as i32;
            Some(
                ea.wrapping_add(off as u32)
                    .wrapping_add(2)
                    .wrapping_add(rel as u32),
            )
        }
        0xE9 => {
            let rel = i32::from_le_bytes(code.get(off + 1..off + 5)?.try_into().ok()?);
            Some(
                ea.wrapping_add(off as u32)
                    .wrapping_add(5)
                    .wrapping_add(rel as u32),
            )
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// ===========================================================================
// Function bodies (EA order)
// ===========================================================================

/// `sub_573D40` @ 0x00573D40: `mov eax, 8; ret` (6 bytes).
pub const R613DZ_573D40_RET: u32 = 8;

pub fn r613dz_573d40() -> u32 {
    R613DZ_573D40_RET
}

/// `sub_548950` @ 0x00548950: `inc dword ptr [0x5C3A8C]; ret` (7 bytes).
pub const R613DZ_548950_ADDR: u32 = 0x005C_3A8C;

pub fn r613dz_548950(counter: &mut u32) {
    *counter = counter.wrapping_add(1);
}

/// `sub_54CA20` @ 0x0054CA20: `mov eax, 0x5C44E0; jmp short 0x54CA40`.
/// The tail callee `sub_54CA40(a1@eax, a2@ecx)` therefore receives
/// EAX=0x5C44E0 and the caller's ECX unchanged.  The 7-dump bytes at
/// 0x5C44E0 begin `44 4E 49 57 80 02 00 00 E0 01 00 00`.
pub const R613DZ_54CA20_A1: u32 = 0x005C_44E0;
pub const R613DZ_54CA20_TARGET: u32 = 0x0054_CA40;

pub fn r613dz_54ca20(a2_ecx: u32, callee: impl FnOnce(u32, u32) -> i32) -> i32 {
    callee(R613DZ_54CA20_A1, a2_ecx)
}

/// `sub_54D630` @ 0x0054D630: `xor eax, eax; jmp 0x566DA0`.
/// `sub_566DA0(a1@eax, a2@ecx)` sees a1=0 (its default-count branch) and
/// the caller's ECX unchanged.
pub const R613DZ_54D630_TARGET: u32 = 0x0056_6DA0;

pub fn r613dz_54d630(a2_ecx: u32, callee: impl FnOnce(u32, u32) -> i32) -> i32 {
    callee(0, a2_ecx)
}

// ---------------------------------------------------------------------------
// 0x005519C0..0x00551AF0: EBX-scaling tail thunks into four byte-copy
// backends.  Each body is one two/three-byte EBX transform followed by one
// E9 rel32 tail jump; the callee receives the transformed EBX.
// ---------------------------------------------------------------------------

pub const R613DZ_COPY_BYTE_BACKEND: u32 = 0x0056_49F0; // sub_5649F0 -> sub_5649F1
pub const R613DZ_COPY_X87_BACKEND: u32 = 0x0056_AFAC; // x87 double copy
pub const R613DZ_COPY_QWORD_BACKEND: u32 = 0x0056_4704; // sub_564704 -> sub_564705
pub const R613DZ_COPY_SSE2_BACKEND: u32 = 0x0056_4868; // sub_564868 -> sub_564869

/// `sar ebx, 1` (arithmetic, sign bit preserved).
fn r613dz_half_ebx(ebx: u32) -> u32 {
    ((ebx as i32) >> 1) as u32
}

/// `add ebx, ebx`.
fn r613dz_double_ebx(ebx: u32) -> u32 {
    ebx.wrapping_add(ebx)
}

/// `shl ebx, 2`.
fn r613dz_quad_ebx(ebx: u32) -> u32 {
    ebx.wrapping_shl(2)
}

/// `sub_5519C0` @ 0x005519C0: `sar ebx, 1; jmp 0x5649F0` (7 bytes).
pub fn r613dz_5519c0(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_half_ebx(ebx))
}

/// `sub_5519D0` @ 0x005519D0: `add ebx, ebx; jmp 0x5649F0` (7 bytes).
pub fn r613dz_5519d0(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_double_ebx(ebx))
}

/// `sub_551A10` @ 0x00551A10: `sar ebx, 1; jmp 0x56AFAC` (7 bytes).
pub fn r613dz_551a10(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_half_ebx(ebx))
}

/// `sub_551A20` @ 0x00551A20: `add ebx, ebx; jmp 0x56AFAC` (7 bytes).
pub fn r613dz_551a20(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_double_ebx(ebx))
}

/// `sub_551A60` @ 0x00551A60: `sar ebx, 1; jmp 0x564704` (7 bytes).
pub fn r613dz_551a60(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_half_ebx(ebx))
}

/// `sub_551A70` @ 0x00551A70: `add ebx, ebx; jmp 0x564704` (7 bytes).
pub fn r613dz_551a70(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_double_ebx(ebx))
}

/// `sub_551AB0` @ 0x00551AB0: `sar ebx, 1; jmp 0x564868` (7 bytes).
pub fn r613dz_551ab0(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_half_ebx(ebx))
}

/// `sub_551AC0` @ 0x00551AC0: `add ebx, ebx; jmp 0x564868` (7 bytes).
pub fn r613dz_551ac0(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_double_ebx(ebx))
}

/// `sub_55C9E0` @ 0x0055C9E0: `inc dword ptr [0x9EDAE0]; ret` (7 bytes).
pub const R613DZ_COUNTER_9EDAE0: u32 = 0x009E_DAE0;

pub fn r613dz_55c9e0(counter: &mut u32) {
    *counter = counter.wrapping_add(1);
}

/// `sub_55C9F0` @ 0x0055C9F0: `dec dword ptr [0x9EDAE0]; ret` (7 bytes).
pub fn r613dz_55c9f0(counter: &mut u32) {
    *counter = counter.wrapping_sub(1);
}

/// `sub_56B7C0` @ 0x0056B7C0: `add ebx, ebx; jmp 0x548660` (7 bytes).
/// `sub_548660(eax=a1, edx=a2, ecx=a3, ebx=2*a4)`.
pub const R613DZ_56B7C0_TARGET: u32 = 0x0054_8660;

pub fn r613dz_56b7c0(
    a1_eax: u32,
    a2_edx: u32,
    a3_ecx: u32,
    a4_ebx: u32,
    callee: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    callee(a1_eax, a2_edx, a3_ecx, a4_ebx.wrapping_add(a4_ebx))
}

/// `sub_5804B0` @ 0x005804B0: `xor eax, eax; jmp 0x54A790` (7 bytes).
/// The zeroed EAX is passed to the cdecl no-argument `sub_54A790`.
pub const R613DZ_5804B0_TARGET: u32 = 0x0054_A790;

pub fn r613dz_5804b0(callee: impl FnOnce(u32) -> i32) -> i32 {
    callee(0)
}

/// `sub_585E90` @ 0x00585E90: `mov eax, dword ptr [eax + 0xD4C]; ret`.
pub const R613DZ_OBJECT_FIELD_D4C: u32 = 0x0000_0D4C;

pub fn r613dz_585e90(a1_eax: u32, read_field: impl FnOnce(u32) -> u32) -> u32 {
    read_field(a1_eax.wrapping_add(R613DZ_OBJECT_FIELD_D4C))
}

/// `sub_586450` @ 0x00586450: byte-identical to `sub_585E90`
/// (`mov eax, dword ptr [eax + 0xD4C]; ret`).
pub fn r613dz_586450(a1_eax: u32, read_field: impl FnOnce(u32) -> u32) -> u32 {
    read_field(a1_eax.wrapping_add(R613DZ_OBJECT_FIELD_D4C))
}

// ---------------------------------------------------------------------------
// 0x0054AF7D..0x0054AF99: switch-target fragments inside the rounding helper.
// Each ends `pop ecx; pop ebx; ret` (restoring the parent's saved registers).
// ---------------------------------------------------------------------------

/// `sub_54AF7D` @ 0x0054AF7D: `add eax, 0x100; pop ecx; pop ebx; ret`.
pub const R613DZ_54AF7D_DELTA: u32 = 0x100;

pub fn r613dz_54af7d(a1_eax: u32) -> u32 {
    a1_eax.wrapping_add(R613DZ_54AF7D_DELTA)
}

/// `sub_54AF8A` @ 0x0054AF8A: `sub eax, 0x100; pop ecx; pop ebx; ret`.
pub const R613DZ_54AF8A_DELTA: u32 = 0x100;

pub fn r613dz_54af8a(a1_eax: u32) -> u32 {
    a1_eax.wrapping_sub(R613DZ_54AF8A_DELTA)
}

/// `sub_54AF92` @ 0x0054AF92: `sub eax, 0x200; pop ecx; pop ebx; ret`.
pub const R613DZ_54AF92_DELTA: u32 = 0x200;

pub fn r613dz_54af92(a1_eax: u32) -> u32 {
    a1_eax.wrapping_sub(R613DZ_54AF92_DELTA)
}

/// `sub_54E880` @ 0x0054E880: `mov eax, 0x424D5144; ret 0x18`.
/// stdcall: returns 1112363332 and pops six 4-byte stack arguments.
pub const R613DZ_54E880_RET: u32 = 0x424D_5144;
pub const R613DZ_54E880_ARG_BYTES: u32 = 0x18;

pub fn r613dz_54e880(_a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    R613DZ_54E880_RET
}

/// `sub_551A00` @ 0x00551A00: `shl ebx, 2; jmp 0x5649F0` (8 bytes).
pub fn r613dz_551a00(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_quad_ebx(ebx))
}

/// `sub_551A50` @ 0x00551A50: `shl ebx, 2; jmp 0x56AFAC` (8 bytes).
pub fn r613dz_551a50(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_quad_ebx(ebx))
}

/// `sub_551AA0` @ 0x00551AA0: `shl ebx, 2; jmp 0x564704` (8 bytes).
pub fn r613dz_551aa0(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_quad_ebx(ebx))
}

/// `sub_551AF0` @ 0x00551AF0: `shl ebx, 2; jmp 0x564868` (8 bytes).
pub fn r613dz_551af0(ebx: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(r613dz_quad_ebx(ebx))
}

/// `sub_55A4F4` @ 0x0055A4F4: `or byte ptr [0x9E6CB4], 2; ret`.
pub const R613DZ_55A4F4_ADDR: u32 = 0x009E_6CB4;
pub const R613DZ_55A4F4_MASK: u8 = 0x02;

pub fn r613dz_55a4f4(flags: &mut u8) {
    *flags |= R613DZ_55A4F4_MASK;
}

/// `sub_55AFB0` @ 0x0055AFB0: `xor eax, eax; mov al, byte ptr [0x9EDAB3]; ret`.
/// Returns the zero-extended byte at 0x9EDAB3.
pub const R613DZ_55AFB0_ADDR: u32 = 0x009E_DAB3;

pub fn r613dz_55afb0(byte_9edab3: u8) -> u32 {
    u32::from(byte_9edab3)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tail stub that returns the EBX value handed to it unchanged.
    fn r613dz_id(v: u32) -> u32 {
        v
    }

    type R613DZThunk = fn(u32, fn(u32) -> u32) -> u32;

    #[test]
    fn r613dz_code_bytes_and_tail_jumps_match_dump() {
        assert_eq!(R613DZ_DUMPS.len(), 7);
        assert_eq!(R613DZ_EAS.len(), 28);
        assert_eq!(R613DZ_SIZES.len(), 28);
        assert_eq!(R613DZ_CODE.len(), 28);
        assert_eq!(R613DZ_TAIL_JUMPS.len(), 28);
        assert_eq!(R613DZ_REFS.len(), 28);
        assert_eq!(R613DZ_EAS[0], 0x0057_3D40);
        assert_eq!(R613DZ_SIZES[0], 6);
        assert_eq!(R613DZ_EAS[27], 0x0055_AFB0);
        assert_eq!(R613DZ_SIZES[27], 8);

        let mut jumps = 0usize;
        for i in 0..28 {
            assert_eq!(
                R613DZ_CODE[i].len(),
                R613DZ_SIZES[i] as usize,
                "EA {:#x}",
                R613DZ_EAS[i]
            );
            let mut found: Vec<(u8, u32)> = Vec::new();
            for off in 0..R613DZ_CODE[i].len() {
                if matches!(R613DZ_CODE[i][off], 0xE9 | 0xEB) {
                    if let Some(target) = r613dz_jump_target(R613DZ_CODE[i], R613DZ_EAS[i], off) {
                        found.push((off as u8, target));
                    }
                }
            }
            assert_eq!(
                found.as_slice(),
                R613DZ_TAIL_JUMPS[i],
                "EA {:#x}",
                R613DZ_EAS[i]
            );
            jumps += R613DZ_TAIL_JUMPS[i].len();
        }
        assert_eq!(jumps, 16);

        assert_eq!(
            R613DZ_CODE_SHA256[0],
            "accecba762116532de10ac30681ff4b25ad91fe217568ec41c8ffd67b9ef2bcf"
        );
        assert_eq!(R613DZ_CODE_FNV64[0], 0xA3DB_CB2D_9D6E_F034);
        assert_eq!(R613DZ_CODE_SHA256[16], R613DZ_CODE_SHA256[17]);
        assert_eq!(R613DZ_CODE_FNV64[16], R613DZ_CODE_FNV64[17]);
        assert_eq!(R613DZ_CODE[16], R613DZ_CODE[17]);
        assert_eq!(R613DZ_CODE[16], &[0x8B, 0x80, 0x4C, 0x0D, 0x00, 0x00, 0xC3]);
        assert_eq!(R613DZ_CODE[0], &[0xB8, 0x08, 0x00, 0x00, 0x00, 0xC3]);
        assert_eq!(
            R613DZ_CODE[21],
            &[0xB8, 0x44, 0x51, 0x4D, 0x42, 0xC2, 0x18, 0x00]
        );

        assert_eq!(R613DZ_REFS[4], &[0x005C_438C]);
        assert_eq!(
            R613DZ_REFS[14],
            &[
                0x005C_6DD4,
                0x005C_6DF8,
                0x005C_6E64,
                0x005C_6E88,
                0x005C_6ED4,
                0x005C_6EF8,
                0x005C_6F64,
                0x005C_6F88
            ]
        );
        assert_eq!(R613DZ_REFS[26], &[0x005C_955E]);
        for i in [0usize, 1, 2, 3, 27] {
            assert!(R613DZ_REFS[i].is_empty(), "EA {:#x}", R613DZ_EAS[i]);
        }
    }

    #[test]
    fn r613dz_globals_match_seven_dumps() {
        assert_eq!(R613DZ_DWORD_5C3A8C, [0u32; 7]);
        assert_eq!(R613DZ_DWORD_9EDAE0, [0u32; 7]);
        assert_eq!(R613DZ_BYTE_9E6CB4, [0x02u8; 7]);
        assert_eq!(R613DZ_BYTE_9EDAB3, [0x00u8; 7]);
        for b in R613DZ_BYTES_5C44E0 {
            assert_eq!(&b[..4], &[0x44, 0x4E, 0x49, 0x57]);
            assert_eq!(u32::from_le_bytes([b[4], b[5], b[6], b[7]]), 0x280);
            assert_eq!(u32::from_le_bytes([b[8], b[9], b[10], b[11]]), 0x1E0);
        }
    }

    #[test]
    fn r613dz_573d40_returns_eight() {
        assert_eq!(R613DZ_573D40_RET, 8);
        assert_eq!(R613DZ_CODE[0], &[0xB8, 0x08, 0x00, 0x00, 0x00, 0xC3]);
        assert_eq!(r613dz_573d40(), 8);
    }

    #[test]
    fn r613dz_548950_increments_5c3a8c() {
        assert_eq!(R613DZ_DWORD_5C3A8C, [0u32; 7]);
        let mut v = R613DZ_DWORD_5C3A8C[0];
        r613dz_548950(&mut v);
        assert_eq!(v, 1);
        r613dz_548950(&mut v);
        assert_eq!(v, 2);
        let mut max = u32::MAX;
        r613dz_548950(&mut max);
        assert_eq!(max, 0);
        assert_eq!(R613DZ_548950_ADDR, 0x005C_3A8C);
        assert_eq!(R613DZ_CODE[1], &[0xFF, 0x05, 0x8C, 0x3A, 0x5C, 0x00, 0xC3]);
    }

    #[test]
    fn r613dz_54ca20_loads_a1_5c44e0_and_tail_jumps_54ca40() {
        assert_eq!(R613DZ_TAIL_JUMPS[2], &[(5, 0x0054_CA40)]);
        assert_eq!(R613DZ_54CA20_TARGET, 0x0054_CA40);
        assert_eq!(R613DZ_54CA20_A1, 0x005C_44E0);
        assert_eq!(R613DZ_CODE[2], &[0xB8, 0xE0, 0x44, 0x5C, 0x00, 0xEB, 0x19]);
        let mut seen = (0u32, 0u32);
        let r = r613dz_54ca20(0x1234_5678, |a1, a2| {
            seen = (a1, a2);
            -5
        });
        assert_eq!(seen, (0x005C_44E0, 0x1234_5678));
        assert_eq!(r, -5);
    }

    #[test]
    fn r613dz_54d630_zeroes_eax_and_tail_jumps_566da0() {
        assert_eq!(R613DZ_TAIL_JUMPS[3], &[(2, 0x0056_6DA0)]);
        let mut seen = (0xAAu32, 0xBBu32);
        let r = r613dz_54d630(0x99, |a1, a2| {
            seen = (a1, a2);
            17
        });
        assert_eq!(seen, (0, 0x99));
        assert_eq!(r, 17);
        assert_eq!(R613DZ_CODE[3], &[0x31, 0xC0, 0xE9, 0x69, 0x97, 0x01, 0x00]);
    }

    #[test]
    fn r613dz_copy_half_thunks_shift_ebx_arithmetic() {
        let cases: [(usize, R613DZThunk, u32, u8); 4] = [
            (4, |v, t| r613dz_5519c0(v, t), R613DZ_COPY_BYTE_BACKEND, 2),
            (6, |v, t| r613dz_551a10(v, t), R613DZ_COPY_X87_BACKEND, 2),
            (8, |v, t| r613dz_551a60(v, t), R613DZ_COPY_QWORD_BACKEND, 2),
            (10, |v, t| r613dz_551ab0(v, t), R613DZ_COPY_SSE2_BACKEND, 2),
        ];
        for (idx, call, target, jump_off) in cases {
            assert_eq!(
                &R613DZ_CODE[idx][..2],
                &[0xD1, 0xFB],
                "EA {:#x}",
                R613DZ_EAS[idx]
            );
            assert_eq!(R613DZ_TAIL_JUMPS[idx], &[(jump_off, target)]);
            for &v in &[
                0u32,
                1,
                2,
                0x7FFF_FFFF,
                0x8000_0000,
                0x8000_0001,
                0xFFFF_FFFF,
            ] {
                assert_eq!(
                    call(v, r613dz_id),
                    ((v as i32) >> 1) as u32,
                    "idx {idx} v {v:#x}"
                );
            }
            assert_eq!(call(0x8000_0001, r613dz_id), 0xC000_0000);
            assert_eq!(call(0xFFFF_FFFF, r613dz_id), 0xFFFF_FFFF);
        }
    }

    #[test]
    fn r613dz_copy_double_thunks_add_ebx_to_itself() {
        let cases: [(usize, R613DZThunk, u32, u8); 4] = [
            (5, |v, t| r613dz_5519d0(v, t), R613DZ_COPY_BYTE_BACKEND, 2),
            (7, |v, t| r613dz_551a20(v, t), R613DZ_COPY_X87_BACKEND, 2),
            (9, |v, t| r613dz_551a70(v, t), R613DZ_COPY_QWORD_BACKEND, 2),
            (11, |v, t| r613dz_551ac0(v, t), R613DZ_COPY_SSE2_BACKEND, 2),
        ];
        for (idx, call, target, jump_off) in cases {
            assert_eq!(
                &R613DZ_CODE[idx][..2],
                &[0x01, 0xDB],
                "EA {:#x}",
                R613DZ_EAS[idx]
            );
            assert_eq!(R613DZ_TAIL_JUMPS[idx], &[(jump_off, target)]);
            for &v in &[0u32, 1, 2, 0x4000_0001, 0x8000_0000, 0xFFFF_FFFF] {
                assert_eq!(call(v, r613dz_id), v.wrapping_add(v), "idx {idx} v {v:#x}");
            }
            assert_eq!(call(0x4000_0001, r613dz_id), 0x8000_0002);
            assert_eq!(call(0x8000_0000, r613dz_id), 0);
        }
    }

    #[test]
    fn r613dz_copy_quad_thunks_shift_ebx_left_by_two() {
        let cases: [(usize, R613DZThunk, u32, u8); 4] = [
            (22, |v, t| r613dz_551a00(v, t), R613DZ_COPY_BYTE_BACKEND, 3),
            (23, |v, t| r613dz_551a50(v, t), R613DZ_COPY_X87_BACKEND, 3),
            (24, |v, t| r613dz_551aa0(v, t), R613DZ_COPY_QWORD_BACKEND, 3),
            (25, |v, t| r613dz_551af0(v, t), R613DZ_COPY_SSE2_BACKEND, 3),
        ];
        for (idx, call, target, jump_off) in cases {
            assert_eq!(
                &R613DZ_CODE[idx][..3],
                &[0xC1, 0xE3, 0x02],
                "EA {:#x}",
                R613DZ_EAS[idx]
            );
            assert_eq!(R613DZ_TAIL_JUMPS[idx], &[(jump_off, target)]);
            for &v in &[0u32, 1, 2, 0x1234_5678, 0x4000_0000, 0xFFFF_FFFF] {
                assert_eq!(call(v, r613dz_id), v.wrapping_shl(2), "idx {idx} v {v:#x}");
            }
            assert_eq!(call(0x1234_5678, r613dz_id), 0x48D1_59E0);
            assert_eq!(call(0x4000_0000, r613dz_id), 0);
        }
    }

    #[test]
    fn r613dz_55c9e0_and_55c9f0_adjust_9edae0_counter() {
        assert_eq!(R613DZ_DWORD_9EDAE0, [0u32; 7]);
        assert_eq!(R613DZ_COUNTER_9EDAE0, 0x009E_DAE0);
        let mut v = R613DZ_DWORD_9EDAE0[0];
        r613dz_55c9e0(&mut v);
        assert_eq!(v, 1);
        r613dz_55c9e0(&mut v);
        assert_eq!(v, 2);
        r613dz_55c9f0(&mut v);
        assert_eq!(v, 1);
        r613dz_55c9f0(&mut v);
        assert_eq!(v, 0);
        r613dz_55c9f0(&mut v);
        assert_eq!(v, u32::MAX);
        r613dz_55c9e0(&mut v);
        assert_eq!(v, 0);
        assert_eq!(R613DZ_REFS[12], &[0x0055_CA4D, 0x005C_3A08]);
        assert_eq!(R613DZ_REFS[13], &[0x0055_CA09, 0x005C_3A00, 0x005C_3A04]);
        assert_eq!(R613DZ_CODE[12], &[0xFF, 0x05, 0xE0, 0xDA, 0x9E, 0x00, 0xC3]);
        assert_eq!(R613DZ_CODE[13], &[0xFF, 0x0D, 0xE0, 0xDA, 0x9E, 0x00, 0xC3]);
    }

    #[test]
    fn r613dz_56b7c0_doubles_ebx_length_for_548660() {
        assert_eq!(R613DZ_TAIL_JUMPS[14], &[(2, 0x0054_8660)]);
        assert_eq!(R613DZ_56B7C0_TARGET, 0x0054_8660);
        assert_eq!(R613DZ_REFS[14].len(), 8);
        assert_eq!(R613DZ_REFS[14][0], 0x005C_6DD4);
        assert_eq!(R613DZ_REFS[14][7], 0x005C_6F88);
        let mut seen = (0u32, 0u32, 0u32, 0u32);
        let r = r613dz_56b7c0(1, 2, 3, 0x4000_0001, |a, b, c, d| {
            seen = (a, b, c, d);
            31
        });
        assert_eq!(seen, (1, 2, 3, 0x8000_0002));
        assert_eq!(r, 31);
        assert_eq!(R613DZ_CODE[14], &[0x01, 0xDB, 0xE9, 0x99, 0xCE, 0xFD, 0xFF]);
    }

    #[test]
    fn r613dz_5804b0_zeroes_eax_and_tail_jumps_54a790() {
        assert_eq!(R613DZ_TAIL_JUMPS[15], &[(2, 0x0054_A790)]);
        assert_eq!(R613DZ_5804B0_TARGET, 0x0054_A790);
        assert_eq!(R613DZ_REFS[15], &[0x005C_8E58]);
        let mut seen = 0x55u32;
        let r = r613dz_5804b0(|eax| {
            seen = eax;
            42
        });
        assert_eq!(seen, 0);
        assert_eq!(r, 42);
        assert_eq!(R613DZ_CODE[15], &[0x31, 0xC0, 0xE9, 0xD9, 0xA2, 0xFC, 0xFF]);
    }

    #[test]
    fn r613dz_585e90_and_586450_load_dword_at_d4c() {
        assert_eq!(R613DZ_OBJECT_FIELD_D4C, 0xD4C);
        assert_eq!(R613DZ_OBJECT_FIELD_D4C, 3404);
        assert_eq!(R613DZ_REFS[16], &[0x0058_6044]);
        assert_eq!(R613DZ_REFS[17], &[0x0058_65DC]);
        let mut off = 0u32;
        let r = r613dz_585e90(0x1000, |a| {
            off = a;
            0xCAFE_BABE
        });
        assert_eq!(off, 0x1D4C);
        assert_eq!(r, 0xCAFE_BABE);
        let r = r613dz_586450(0xFFFF_F800, |a| {
            off = a;
            0x1357_9BDF
        });
        assert_eq!(off, 0x54C); // 32-bit wrap: 0xFFFF_F800 + 0xD4C
        assert_eq!(r, 0x1357_9BDF);
        assert_eq!(R613DZ_CODE[16], R613DZ_CODE[17]);
    }

    #[test]
    fn r613dz_54af_fragments_adjust_eax_and_restore_registers() {
        assert_eq!(r613dz_54af7d(0), 0x100);
        assert_eq!(r613dz_54af7d(0xFFFF_FFFF), 0xFF);
        assert_eq!(r613dz_54af8a(0x100), 0);
        assert_eq!(r613dz_54af8a(0), 0xFFFF_FF00);
        assert_eq!(r613dz_54af92(0x200), 0);
        assert_eq!(r613dz_54af92(0), 0xFFFF_FE00);
        for (idx, op) in [(18usize, 0x05u8), (19, 0x2D), (20, 0x2D)] {
            assert_eq!(R613DZ_CODE[idx][0], op, "EA {:#x}", R613DZ_EAS[idx]);
            assert_eq!(
                &R613DZ_CODE[idx][5..],
                &[0x59, 0x5B, 0xC3],
                "EA {:#x}",
                R613DZ_EAS[idx]
            );
        }
        assert_eq!(R613DZ_54AF7D_DELTA, 0x100);
        assert_eq!(R613DZ_54AF8A_DELTA, 0x100);
        assert_eq!(R613DZ_54AF92_DELTA, 0x200);
        assert_eq!(R613DZ_REFS[18], &[0x0054_AF55]);
        assert_eq!(R613DZ_REFS[19], &[0x0054_AF5D]);
        assert_eq!(R613DZ_REFS[20], &[0x0054_AF61]);
    }

    #[test]
    fn r613dz_54e880_returns_424d5144_and_pops_six_args() {
        assert_eq!(R613DZ_54E880_RET, 0x424D_5144);
        assert_eq!(R613DZ_54E880_RET, 1112363332);
        assert_eq!(R613DZ_54E880_ARG_BYTES, 0x18);
        assert_eq!(R613DZ_54E880_ARG_BYTES / 4, 6);
        assert_eq!(r613dz_54e880(1, 2, 3, 4, 5, 6), 0x424D_5144);
        assert_eq!(R613DZ_REFS[21], &[0x0054_EE9A]);
        assert_eq!(
            R613DZ_CODE[21],
            &[0xB8, 0x44, 0x51, 0x4D, 0x42, 0xC2, 0x18, 0x00]
        );
    }

    #[test]
    fn r613dz_55a4f4_sets_bit1_of_9e6cb4() {
        assert_eq!(R613DZ_55A4F4_ADDR, 0x009E_6CB4);
        assert_eq!(R613DZ_55A4F4_MASK, 2);
        assert_eq!(R613DZ_BYTE_9E6CB4, [0x02u8; 7]);
        assert_eq!(R613DZ_REFS[26], &[0x005C_955E]);
        let mut flag = R613DZ_BYTE_9E6CB4[0];
        r613dz_55a4f4(&mut flag);
        assert_eq!(flag, 0x02);
        let mut flag = 0u8;
        r613dz_55a4f4(&mut flag);
        assert_eq!(flag, 0x02);
        let mut flag = 0xFD;
        r613dz_55a4f4(&mut flag);
        assert_eq!(flag, 0xFF);
        assert_eq!(
            R613DZ_CODE[26],
            &[0x80, 0x0D, 0xB4, 0x6C, 0x9E, 0x00, 0x02, 0xC3]
        );
    }

    #[test]
    fn r613dz_55afb0_zero_extends_the_9edab3_byte() {
        assert_eq!(R613DZ_55AFB0_ADDR, 0x009E_DAB3);
        assert_eq!(R613DZ_BYTE_9EDAB3, [0u8; 7]);
        for i in 0..7 {
            assert_eq!(r613dz_55afb0(R613DZ_BYTE_9EDAB3[i]), 0, "dump {i}");
        }
        assert_eq!(r613dz_55afb0(0xA5), 0xA5);
        assert_eq!(r613dz_55afb0(0xFF), 0xFF);
        assert!(R613DZ_REFS[27].is_empty());
        assert_eq!(
            R613DZ_CODE[27],
            &[0x31, 0xC0, 0xA0, 0xB3, 0xDA, 0x9E, 0x00, 0xC3]
        );
    }
}
