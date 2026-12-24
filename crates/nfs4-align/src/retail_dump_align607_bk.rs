//! Round 607 Batch BK -- dump-numeric alignment of eight 3-caller helpers.
//!
//! Every constant below was read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (never by mmap[VA]), or produced by
//! the Unicorn oracle `build/recon/agent_round607/batch_bk/oracle_bk607.py`,
//! which executes each dumped x86-32 body against that same dump's mapped
//! memory. No reference image, perceptual metric or parameter search is used.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x004512E0 | `sub_4512E0` | `mov eax,4; call 0x450D70`: 7/7 opcode-4 forwarding; selector 4 row size 172 / template 0x67BA04 |
//! | 0x00451300 | `sub_451300` | `mov eax,2; call 0x450D70`: 7/7 opcode-2 forwarding; selector 2 row size 12 / template 0x679748 |
//! | 0x00480B70 | `sub_480B70` | `(dword_726C9C << 24) | 0xFFFFFF`: 7/7 0x726C9C=0xFF -> 0xFFFFFFFF |
//! | 0x00480B90 | `sub_480B90` | `(dword_726C9C << 24) | 0x34F9D5`: 7/7 0x726C9C=0xFF -> 0xFF34F9D5 |
//! | 0x00526630 | `sub_526630` | `sub_54AE20(EAX=dword_87F334, EDX=0, EBX=-1)`: 7/7 handle 0 -> slot lookup -8, no write; probes write slot[5]/slot[6] |
//! | 0x0054F6D0 | `sub_54F6D0` | Kernighan popcount: 7x7 dump dwords -> 8,1,2,0,0,3,2 (dialog 1/3, pause 0) |
//! | 0x0055B820 | `sub_55B820` | `sub_545990("THRASHFONT", size, dword_5C3998)`: 7/7 0x5C3998=0 |
//! | 0x004522A0 | `sub_4522A0` | `*(u32*)(a1+0x18) & 1`: 7/7 x60 cache flags 0xFFFFFFFF -> 1 |
#![allow(dead_code)]

pub const R607BK_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub fn r607bk_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub const R607BK_CODE_LEN: [usize; 8] = [28, 28, 28, 28, 26, 26, 23, 22];

pub const R607BK_4512E0_CODE: [u8; 28] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xB8, 0x04, 0x00,
    0x00, 0x00, 0xE8, 0x79, 0xFA, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];

pub const R607BK_451300_CODE: [u8; 28] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xB8, 0x02, 0x00,
    0x00, 0x00, 0xE8, 0x59, 0xFA, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];

pub const R607BK_480B70_CODE: [u8; 28] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xC7, 0x45, 0xFC, 0xFF, 0xFF, 0xFF, 0x00, 0xA1, 0x9C, 0x6C,
    0x72, 0x00, 0xC1, 0xE0, 0x18, 0x0B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R607BK_480B90_CODE: [u8; 28] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xC7, 0x45, 0xFC, 0xD5, 0xF9, 0x34, 0x00, 0xA1, 0x9C, 0x6C,
    0x72, 0x00, 0xC1, 0xE0, 0x18, 0x0B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R607BK_526630_CODE: [u8; 26] = [
    0x53, 0x52, 0x55, 0x89, 0xE5, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0xA1, 0x34, 0xF3, 0x87, 0x00, 0x31,
    0xD2, 0xE8, 0xDA, 0x47, 0x02, 0x00, 0x5D, 0x5A, 0x5B, 0xC3,
];

pub const R607BK_54F6D0_CODE: [u8; 26] = [
    0x52, 0x31, 0xD2, 0x85, 0xC0, 0x74, 0x0F, 0x51, 0x89, 0xC1, 0xF7, 0xD9, 0xF7, 0xD1, 0x21, 0xC8,
    0x42, 0x85, 0xC0, 0x75, 0xF3, 0x59, 0x89, 0xD0, 0x5A, 0xC3,
];

pub const R607BK_55B820_CODE: [u8; 23] = [
    0x53, 0x52, 0x8B, 0x1D, 0x98, 0x39, 0x5C, 0x00, 0x89, 0xC2, 0xB8, 0xAC, 0xA7, 0x5A, 0x00, 0xE8,
    0x5C, 0xA1, 0xFE, 0xFF, 0x5A, 0x5B, 0xC3,
];

pub const R607BK_4522A0_CODE: [u8; 22] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x18, 0x83,
    0xE0, 0x01, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R607BK_CODE_SHA256: [&str; 8] = [
    "1e63ef3110060cefcb9e380e7000bc5ce5f5d3a4a3252d3d5abfc536b0b6f5ca",
    "455edeb403fb46c8324efc73f9fa6ab3a32ea91910c79c1b7007aa9133d95442",
    "657efd457a79cc1aa1fe8efa0a1199bb57c18de3db15f8f3f0147d7ea84c8d62",
    "9af596faee4b54db418bf740c1c4cf671f948c9aa4faef2732af7a70a24e9e0f",
    "8b076d7cf454ef145cf49ae84cda05ee0d151297292ac31e9b53279b4130a8c0",
    "5cb4b0176b8c00b15ecdecdf0aca4421bab13ac35de00e1ffbd7a39ceed5efa2",
    "47e07039383da034ee9b1d719f729f9b751c57d9e0305f6692dd56154fe166c2",
    "1b22d175a3c7fb85c9f7c64a4dd62094b87c97b7c7f37220f595951e47dd9a7b",
];

pub const R607BK_CODE_FNV1A64: [u64; 8] = [
    0xA0B21681EA7220FB,
    0xAA9B3B7BE5A0951,
    0x5FEEC71EDC49B1A5,
    0x35896886A0C25C30,
    0x39C4868371710FB0,
    0xA9D658A10A651BDE,
    0x457658E02E0F3E4B,
    0x32B863F9EB142D91,
];

/// Decode an x86 `E8 rel32` call at `call_offset` inside the dumped function
/// bytes starting at `ea`, returning the call target.
pub fn r607bk_call_target(code: &[u8], call_offset: usize, ea: u32) -> Option<u32> {
    if code.get(call_offset) != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([
        *code.get(call_offset + 1)?,
        *code.get(call_offset + 2)?,
        *code.get(call_offset + 3)?,
        *code.get(call_offset + 4)?,
    ]);
    Some(
        ea.wrapping_add(call_offset as u32)
            .wrapping_add(5)
            .wrapping_add(rel as u32),
    )
}

// ---------------------------------------------------------------------------
// sub_4512E0 / sub_451300 -- selector wrappers around sub_450D70
// ---------------------------------------------------------------------------
pub const R607BK_450D70_EA: u32 = 0x00450D70;
pub const R607BK_4512E0_OPCODE: u32 = 4;
pub const R607BK_451300_OPCODE: u32 = 2;

/// Seven-dump `dword_5B0718[0..8]`: record dword count per CDB loader.
pub const R607BK_5B0718: [u32; 8] = [1, 2, 2, 2, 2, 1, 1, 40];
/// Seven-dump `dword_5B0734[0..8]`: record byte size per CDB loader.
pub const R607BK_5B0734: [u32; 8] = [0x28, 0xA8, 0xC, 0x22B0, 0xAC, 0x6C, 0x150, 0x5B06BC];
/// Seven-dump `off_5B07A0[0..8]`: current-record scratch buffer per loader.
pub const R607BK_OFF_5B07A0: [u32; 8] = [
    0x00679678, 0x006796A0, 0x00679748, 0x00679754, 0x0067BA04, 0x0067BAB0, 0x0067BB1C, 0x005B06D8,
];

/// First register-argument image seen by the stubbed `sub_450D70`
/// (oracle forward cases, all seven dumps):
/// 4512E0 -> (4, record, context); 451300 -> (2, record, context).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R607bk450d70Args {
    pub opcode: u32,
    pub record: u32,
    pub context: u32,
}

pub fn r607bk_4512e0_args(record: u32, context: u32) -> R607bk450d70Args {
    R607bk450d70Args {
        opcode: R607BK_4512E0_OPCODE,
        record,
        context,
    }
}

pub fn r607bk_451300_args(record: u32, context: u32) -> R607bk450d70Args {
    R607bk450d70Args {
        opcode: R607BK_451300_OPCODE,
        record,
        context,
    }
}

pub fn r607bk_4512e0_forward(
    record: u32,
    context: u32,
    callee: impl FnOnce(R607bk450d70Args) -> u32,
) -> u32 {
    callee(r607bk_4512e0_args(record, context))
}

pub fn r607bk_451300_forward(
    record: u32,
    context: u32,
    callee: impl FnOnce(R607bk450d70Args) -> u32,
) -> u32 {
    callee(r607bk_451300_args(record, context))
}

/// The `sub_450D70` head guard: `v6 = dword_5B0718[selector]`; when `v6 > 1`
/// and `(int)record[1] < 1` the function returns 0 before touching a loader.
/// The seven dump templates are all zero, so `record[1] == 0` is rejected.
pub fn r607bk_450d70_rejects_key(selector: u32, record_dword1: i32) -> bool {
    let v6 = R607BK_5B0718[selector as usize];
    v6 > 1 && record_dword1 < 1
}

/// Observed counters of the patched (`record[1]=1`) replay of both wrappers,
/// all seven dumps: one call each to sub_4536F0 / sub_4502A0 / sub_453660 and
/// none to sub_4500D0, final EAX=1. The unmodified replay calls none and
/// returns 0 through the guard above.
pub const R607BK_SELECTOR_PATCHED_CALLS: [u32; 4] = [1, 1, 1, 0];
pub const R607BK_SELECTOR_UNMODIFIED_CALLS: [u32; 4] = [0, 0, 0, 0];
/// (EAX, EDX, ECX, EBX) at the first sub_4536F0 call in the patched replay.
pub const R607BK_SELECTOR_4536F0_ARGS: [[u32; 4]; 2] =
    [[4, 1, 0x10019000, 0x67BA04], [2, 1, 0x10019000, 0x679748]];

// ---------------------------------------------------------------------------
// sub_480B70 / sub_480B90 -- alpha byte lookup OR a colour constant
// ---------------------------------------------------------------------------
pub const R607BK_480B70_RGB: u32 = 0x00FFFFFF;
pub const R607BK_480B90_RGB: u32 = 0x0034F9D5;
/// Seven dumps: dword_726C9C == 0xFF (all other nearby probes are separate).
pub const R607BK_DUMP_726C9C: u32 = 0xFF;

/// `sub_480B70`: `(dword_726C9C << 24) | 0x00FFFFFF`.
pub fn r607bk_480b70(alpha: u32) -> u32 {
    alpha.wrapping_shl(24) | R607BK_480B70_RGB
}

/// `sub_480B90`: `(dword_726C9C << 24) | 0x0034F9D5`.
pub fn r607bk_480b90(alpha: u32) -> u32 {
    alpha.wrapping_shl(24) | R607BK_480B90_RGB
}

/// Oracle probes of dword_726C9C: (alpha, sub_480B70, sub_480B90).
pub const R607BK_COLOR_PROBES: [(u32, u32, u32); 7] = [
    (0x00000000, 0x00FFFFFF, 0x0034F9D5),
    (0x00000001, 0x01FFFFFF, 0x0134F9D5),
    (0x0000007F, 0x7FFFFFFF, 0x7F34F9D5),
    (0x00000080, 0x80FFFFFF, 0x8034F9D5),
    (0x000000AB, 0xABFFFFFF, 0xAB34F9D5),
    (0x000000FF, 0xFFFFFFFF, 0xFF34F9D5),
    (0x12345678, 0x78FFFFFF, 0x7834F9D5),
];

// ---------------------------------------------------------------------------
// sub_526630 -- sub_54AE20(EAX=dword_87F334, EDX=0, EBX=-1)
// ---------------------------------------------------------------------------
/// Seven dumps: dword_87F334 == 0 (wrapper loads EAX from here).
pub const R607BK_87F334_DUMP: [u32; 7] = [0; 7];
pub const R607BK_526630_DURATION: u32 = 0;
pub const R607BK_526630_TARGET: i32 = -1;

/// First dword of audio slot 0 (`0x9EF3B8`) per dump. 0 is never a live id.
pub const R607BK_526630_SLOT0_FIRST: [u32; 7] = [1184, 1184, 1184, 1184, 1184, 32, 1184];
pub const R607BK_526630_SLOT0_BYTE12: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];
/// Number of live slots (`byte+12 == 1` and `(first & 31) == idx`) per dump.
pub const R607BK_526630_LIVE_SLOTS: [u32; 7] = [10, 9, 9, 8, 8, 2, 2];

/// Oracle probe pairs: `probe_*` uses the first live slot id as handle (no
/// byte+55 override, so only the selected slot is written); `branch_*` first
/// sets byte+55=1 on the probe slot and on `branch_idx`, so the 32-slot scan
/// writes both. `d5_after` / `d6_after` are the post-call dwords +20 / +24.
/// `d7` is the dump's dword +28 used in `(target<<16 - d7) / 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R607bk526630Probe {
    pub probe_idx: u32,
    pub probe_first: u32,
    pub probe_d7: u32,
    pub probe_d5_after: u32,
    pub probe_d6_after: u32,
    pub branch_idx: u32,
    pub branch_first: u32,
    pub branch_d7: u32,
    pub branch_d5_after: u32,
    pub branch_d6_after: u32,
}

pub const R607BK_526630_PROBES: [R607bk526630Probe; 7] = [
    R607bk526630Probe {
        probe_idx: 0,
        probe_first: 1184,
        probe_d7: 0x00180000,
        probe_d5_after: 0xFFE70000,
        probe_d6_after: 0xFFFF0000,
        branch_idx: 1,
        branch_first: 1057,
        branch_d7: 0x000E0000,
        branch_d5_after: 0xFFF10000,
        branch_d6_after: 0xFFFF0000,
    },
    R607bk526630Probe {
        probe_idx: 0,
        probe_first: 1184,
        probe_d7: 0x00180000,
        probe_d5_after: 0xFFE70000,
        probe_d6_after: 0xFFFF0000,
        branch_idx: 2,
        branch_first: 1058,
        branch_d7: 0x00150000,
        branch_d5_after: 0xFFEA0000,
        branch_d6_after: 0xFFFF0000,
    },
    R607bk526630Probe {
        probe_idx: 0,
        probe_first: 1184,
        probe_d7: 0x00140000,
        probe_d5_after: 0xFFEB0000,
        probe_d6_after: 0xFFFF0000,
        branch_idx: 2,
        branch_first: 1058,
        branch_d7: 0x00240000,
        branch_d5_after: 0xFFDB0000,
        branch_d6_after: 0xFFFF0000,
    },
    R607bk526630Probe {
        probe_idx: 0,
        probe_first: 1184,
        probe_d7: 0x00180000,
        probe_d5_after: 0xFFE70000,
        probe_d6_after: 0xFFFF0000,
        branch_idx: 1,
        branch_first: 1057,
        branch_d7: 0x00160000,
        branch_d5_after: 0xFFE90000,
        branch_d6_after: 0xFFFF0000,
    },
    R607bk526630Probe {
        probe_idx: 0,
        probe_first: 1184,
        probe_d7: 0x00180000,
        probe_d5_after: 0xFFE70000,
        probe_d6_after: 0xFFFF0000,
        branch_idx: 1,
        branch_first: 1057,
        branch_d7: 0x00180000,
        branch_d5_after: 0xFFE70000,
        branch_d6_after: 0xFFFF0000,
    },
    R607bk526630Probe {
        probe_idx: 1,
        probe_first: 65,
        probe_d7: 0x004B0000,
        probe_d5_after: 0xFFB40000,
        probe_d6_after: 0xFFFF0000,
        branch_idx: 16,
        branch_first: 560,
        branch_d7: 0x00250000,
        branch_d5_after: 0xFFDA0000,
        branch_d6_after: 0xFFFF0000,
    },
    R607bk526630Probe {
        probe_idx: 0,
        probe_first: 1184,
        probe_d7: 0x00000000,
        probe_d5_after: 0xFFFF0000,
        probe_d6_after: 0xFFFF0000,
        branch_idx: 13,
        branch_first: 1453,
        branch_d7: 0x00000000,
        branch_d5_after: 0xFFFF0000,
        branch_d6_after: 0xFFFF0000,
    },
];

/// Register image passed to `sub_54AE20` by the 26-byte stub:
/// `mov eax,[0x87F334]; xor edx,edx; mov ebx,-1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R607bk54ae20Args {
    pub handle: u32,
    pub duration: u32,
    pub target: i32,
}

pub fn r607bk_526630_args(handle: u32) -> R607bk54ae20Args {
    R607bk54ae20Args {
        handle,
        duration: R607BK_526630_DURATION,
        target: R607BK_526630_TARGET,
    }
}

/// `sub_54AE20`: `if (edx <= 0) edx = 1;` (disassembly `test esi,esi; jle`).
pub fn r607bk_54ae20_duration(a1: i32) -> i32 {
    if a1 <= 0 {
        1
    } else {
        a1
    }
}

/// `sub_54AE20` slot write: `slot[6] = target << 16` and
/// `slot[5] = ((target << 16) - slot[7]) / max(duration, 1)` (signed idiv).
/// Returns `(slot[5], slot[6])` as u32 bit patterns.
pub fn r607bk_54ae20_ramp(target: i32, slot_d7: u32, duration: i32) -> (u32, u32) {
    let target16 = target.wrapping_shl(16);
    let step = target16.wrapping_sub(slot_d7 as i32) / r607bk_54ae20_duration(duration);
    (step as u32, target16 as u32)
}

/// `sub_564F18` slot lookup: accept iff `x >= 0`, `byte+12 != 0` and the
/// selected record's first dword equals x; returns `x & 31`, else -8.
pub fn r607bk_564f18_slot_index(x: i32, rec_first: u32, rec_byte12: u8) -> i32 {
    if x < 0 {
        return -8;
    }
    let v2 = (x as u32 & 0x1F) as i32;
    if rec_byte12 != 0 && x as u32 == rec_first {
        v2
    } else {
        -8
    }
}

/// Predicate of the 32-slot scan branch in `sub_54AE20` (byte+55 tag match,
/// `byte+12 == 1`, signed first dword >= 0).
pub fn r607bk_54ae20_slot_selected(first_dword: i32, byte12: u8, byte55: u8, tag: u8) -> bool {
    byte55 == tag && byte12 == 1 && first_dword >= 0
}

// ---------------------------------------------------------------------------
// sub_54F6D0 -- population count (Kernighan: x &= x - 1)
// ---------------------------------------------------------------------------
pub const R607BK_54F6D0_CASE_ADDRS: [u32; 7] = [
    0x00726C9C, 0x00726C98, 0x009EF372, 0x005C3998, 0x0087F334, 0x009EF3B8, 0x009EF3D4,
];
/// Seven dumps x 7 real dwords read from the addresses above.
pub const R607BK_54F6D0_CASE_VALUES: [[u32; 7]; 7] = [
    [
        0x000000FF, 0x00000010, 0x01000020, 0x00000000, 0x00000000, 0x000004A0, 0x00180000,
    ],
    [
        0x000000FF, 0x00000010, 0x01000020, 0x00000000, 0x00000000, 0x000004A0, 0x00180000,
    ],
    [
        0x000000FF, 0x00000010, 0x01000020, 0x00000000, 0x00000000, 0x000004A0, 0x00140000,
    ],
    [
        0x000000FF, 0x00000010, 0x01000020, 0x00000000, 0x00000000, 0x000004A0, 0x00180000,
    ],
    [
        0x000000FF, 0x00000010, 0x01000020, 0x00000000, 0x00000000, 0x000004A0, 0x00180000,
    ],
    [
        0x000000FF, 0x00000010, 0x00010020, 0x00000000, 0x00000000, 0x00000020, 0x00250000,
    ],
    [
        0x000000FF, 0x00000010, 0x01000020, 0x00000000, 0x00000000, 0x000004A0, 0x00000000,
    ],
];
/// Seven dumps x 7 oracle results (bit counts of the dwords above).
pub const R607BK_54F6D0_CASE_POPCOUNT: [[u32; 7]; 7] = [
    [8, 1, 2, 0, 0, 3, 2],
    [8, 1, 2, 0, 0, 3, 2],
    [8, 1, 2, 0, 0, 3, 2],
    [8, 1, 2, 0, 0, 3, 2],
    [8, 1, 2, 0, 0, 3, 2],
    [8, 1, 2, 0, 0, 1, 3],
    [8, 1, 2, 0, 0, 3, 0],
];
pub const R607BK_54F6D0_SYNTH: [(u32, u32); 9] = [
    (0x00000000, 0),
    (0x00000001, 1),
    (0xFFFFFFFF, 32),
    (0x80000000, 1),
    (0x7FFFFFFF, 31),
    (0x12345678, 13),
    (0xF0F0F0F0, 16),
    (0x00010000, 1),
    (0xDEADBEEF, 24),
];

/// `sub_54F6D0(EAX=x)`: count set bits; EDX is pushed/restored, ECX is
/// pushed/restored inside the loop. `x == 0` returns 0.
pub fn r607bk_54f6d0_popcount(mut x: u32) -> u32 {
    let mut count = 0u32;
    while x != 0 {
        x &= x.wrapping_sub(1);
        count += 1;
    }
    count
}

// ---------------------------------------------------------------------------
// sub_55B820 -- sub_545990(EAX="THRASHFONT", EDX=a1, EBX=dword_5C3998)
// ---------------------------------------------------------------------------
pub const R607BK_55B820_TAG_EA: u32 = 0x005AA7AC;
pub const R607BK_55B820_TAG_BYTES: [u8; 16] = [
    0x54, 0x48, 0x52, 0x41, 0x53, 0x48, 0x46, 0x4F, 0x4E, 0x54, 0x00, 0x00, 0x52, 0x45, 0x54, 0x52,
];
pub const R607BK_55B820_TAG_CSTR: &[u8; 11] = b"THRASHFONT\0";
/// Seven dumps: dword_5C3998 == 0 (arena/flag selector 0).
pub const R607BK_DUMP_5C3998: u32 = 0;
pub const R607BK_55B820_PROBE_SIZES: [u32; 4] = [0x00000000, 0x00000040, 0x0003329C, 0x7FFFFFFF];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R607bk545990Args {
    pub tag: u32,
    pub size: u32,
    pub arena: u32,
}

/// `sub_55B820(EAX=size)` -> `sub_545990(tag=0x5AA7AC, size, arena=[0x5C3998])`.
pub fn r607bk_55b820_args(size: u32, arena_dword_5c3998: u32) -> R607bk545990Args {
    R607bk545990Args {
        tag: R607BK_55B820_TAG_EA,
        size,
        arena: arena_dword_5c3998,
    }
}

pub fn r607bk_55b820_forward(
    size: u32,
    arena_dword_5c3998: u32,
    alloc: impl FnOnce(R607bk545990Args) -> u32,
) -> u32 {
    alloc(r607bk_55b820_args(size, arena_dword_5c3998))
}

// ---------------------------------------------------------------------------
// sub_4522A0 -- record flag getter
// ---------------------------------------------------------------------------
pub const R607BK_4522A0_RECORD_BASE: u32 = 0x0067BE74;
pub const R607BK_4522A0_RECORD_STRIDE: u32 = 172;
pub const R607BK_4522A0_RECORD_COUNT: usize = 60;
pub const R607BK_4522A0_FLAG_OFFSET: u32 = 0x18;
/// The 60 Players.CDB cache slots at 0x67BE74 + 172*i: flags (+0x18) are
/// 0xFFFFFFFF in all seven dumps, so the getter returns 1 sixty times.
pub const R607BK_4522A0_DUMP_FLAGS: [u32; 60] = [0xFFFFFFFF; 60];
pub const R607BK_4522A0_PROBE_ADDRS: [u32; 5] =
    [0x007C4B80, 0x00726C98, 0x00726C9C, 0x009EF3B8, 0x009EF3D4];
pub const R607BK_4522A0_PROBE_VALUES: [[u32; 5]; 7] = [
    [0x00000001, 0x00000010, 0x000000FF, 0x000004A0, 0x00180000],
    [0x00000001, 0x00000010, 0x000000FF, 0x000004A0, 0x00180000],
    [0x00000001, 0x00000010, 0x000000FF, 0x000004A0, 0x00140000],
    [0x00000001, 0x00000010, 0x000000FF, 0x000004A0, 0x00180000],
    [0x00000001, 0x00000010, 0x000000FF, 0x000004A0, 0x00180000],
    [0x00000001, 0x00000010, 0x000000FF, 0x00000020, 0x00250000],
    [0x00000001, 0x00000010, 0x000000FF, 0x000004A0, 0x00000000],
];
pub const R607BK_4522A0_PROBE_RESULTS: [[u32; 5]; 7] = [
    [1, 0, 1, 0, 0],
    [1, 0, 1, 0, 0],
    [1, 0, 1, 0, 0],
    [1, 0, 1, 0, 0],
    [1, 0, 1, 0, 0],
    [1, 0, 1, 0, 0],
    [1, 0, 1, 0, 0],
];
pub const R607BK_4522A0_SYNTH: [(u32, u32); 7] = [
    (0x00000000, 0),
    (0x00000001, 1),
    (0x00000002, 0),
    (0x00000003, 1),
    (0xFFFFFFFE, 0),
    (0xFFFFFFFF, 1),
    (0x80000001, 1),
];

/// `sub_4522A0(EAX=a1)`: `*(u32*)(a1 + 0x18) & 1` (returns 0 or 1).
pub fn r607bk_4522a0_flag(record_dword24: u32) -> u32 {
    record_dword24 & 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r607bk_code_pins_match_seven_dump_hashes() {
        let codes: [&[u8]; 8] = [
            &R607BK_4512E0_CODE,
            &R607BK_451300_CODE,
            &R607BK_480B70_CODE,
            &R607BK_480B90_CODE,
            &R607BK_526630_CODE,
            &R607BK_54F6D0_CODE,
            &R607BK_55B820_CODE,
            &R607BK_4522A0_CODE,
        ];
        for (i, code) in codes.iter().enumerate() {
            assert_eq!(code.len(), R607BK_CODE_LEN[i]);
            assert_eq!(r607bk_fnv1a64(code), R607BK_CODE_FNV1A64[i]);
            assert_eq!(R607BK_CODE_SHA256[i].len(), 64);
        }
        assert_eq!(R607BK_CODE_LEN, [28, 28, 28, 28, 26, 26, 23, 22]);
        assert_eq!(R607BK_DUMP_ORDER.len(), 7);

        // call rel32 targets decoded from the dump bytes
        assert_eq!(
            r607bk_call_target(&R607BK_4512E0_CODE, 0x12, 0x004512E0),
            Some(R607BK_450D70_EA)
        );
        assert_eq!(
            r607bk_call_target(&R607BK_451300_CODE, 0x12, 0x00451300),
            Some(R607BK_450D70_EA)
        );
        assert_eq!(
            r607bk_call_target(&R607BK_526630_CODE, 0x11, 0x00526630),
            Some(0x0054AE20)
        );
        assert_eq!(
            r607bk_call_target(&R607BK_55B820_CODE, 0x0F, 0x0055B820),
            Some(0x00545990)
        );
        // the three leaf helpers contain no E8 call
        for code in [
            &R607BK_480B70_CODE[..],
            &R607BK_480B90_CODE[..],
            &R607BK_54F6D0_CODE[..],
            &R607BK_4522A0_CODE[..],
        ] {
            assert!(!code.iter().any(|&b| b == 0xE8));
        }

        // wrapper immediates
        assert_eq!(&R607BK_4512E0_CODE[0x0D..0x12], &[0xB8, 4, 0, 0, 0]);
        assert_eq!(&R607BK_451300_CODE[0x0D..0x12], &[0xB8, 2, 0, 0, 0]);
        // 55B820: mov ebx,[0x5C3998]; mov edx,eax; mov eax,0x5AA7AC
        assert_eq!(
            &R607BK_55B820_CODE[0x02..0x0F],
            &[0x8B, 0x1D, 0x98, 0x39, 0x5C, 0x00, 0x89, 0xC2, 0xB8, 0xAC, 0xA7, 0x5A, 0x00]
        );
        assert_eq!(R607BK_55B820_CODE[0x0F], 0xE8);
        // 526630: mov ebx,-1; mov eax,[0x87F334]; xor edx,edx
        assert_eq!(
            &R607BK_526630_CODE[0x05..0x11],
            &[0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0xA1, 0x34, 0xF3, 0x87, 0x00, 0x31, 0xD2]
        );
        // 480B70 / 480B90 immediate constants
        assert_eq!(&R607BK_480B70_CODE[0x09..0x0D], &[0xFF, 0xFF, 0xFF, 0x00]);
        assert_eq!(&R607BK_480B90_CODE[0x09..0x0D], &[0xD5, 0xF9, 0x34, 0x00]);
        assert_eq!(
            &R607BK_480B70_CODE[0x0D..0x12],
            &[0xA1, 0x9C, 0x6C, 0x72, 0x00]
        );
        // 4522A0: mov eax,[eax+0x18]; and eax,1
        assert_eq!(
            &R607BK_4522A0_CODE[0x0C..0x12],
            &[0x8B, 0x40, 0x18, 0x83, 0xE0, 0x01]
        );
        // every copied body ends in C3
        for code in codes {
            assert_eq!(*code.last().unwrap(), 0xC3);
        }
    }

    #[test]
    fn r607bk_selector_wrappers_forward_opcode_and_match_dump_tables() {
        assert_eq!(R607BK_4512E0_OPCODE, 4);
        assert_eq!(R607BK_451300_OPCODE, 2);
        assert_eq!(R607BK_5B0718, [1, 2, 2, 2, 2, 1, 1, 40]);
        assert_eq!(R607BK_5B0734[4], 172);
        assert_eq!(R607BK_5B0734[2], 12);
        assert_eq!(R607BK_5B0734[0], 40);
        assert_eq!(R607BK_OFF_5B07A0[4], 0x67BA04);
        assert_eq!(R607BK_OFF_5B07A0[2], 0x679748);
        assert_eq!(R607BK_5B0718[4], 2);
        assert_eq!(R607BK_5B0718[2], 2);

        let a = r607bk_4512e0_args(0x67BA04, 0x10019000);
        assert_eq!(
            a,
            R607bk450d70Args {
                opcode: 4,
                record: 0x67BA04,
                context: 0x10019000
            }
        );
        let b = r607bk_451300_args(0x679748, 0x10019000);
        assert_eq!(
            b,
            R607bk450d70Args {
                opcode: 2,
                record: 0x679748,
                context: 0x10019000
            }
        );
        // closure forward + return value pass-through (oracle sentinel)
        let mut seen = None;
        let ret = r607bk_4512e0_forward(0x67BE74, 0x1001A000, |args| {
            seen = Some(args);
            0x5A5A5A5A
        });
        assert_eq!(ret, 0x5A5A5A5A);
        assert_eq!(
            seen,
            Some(R607bk450d70Args {
                opcode: 4,
                record: 0x67BE74,
                context: 0x1001A000
            })
        );
        let mut seen = None;
        let ret = r607bk_451300_forward(0x67BE74, 0x1001A000, |args| {
            seen = Some(args);
            0x5A5A5A5A
        });
        assert_eq!(ret, 0x5A5A5A5A);
        assert_eq!(seen.unwrap().opcode, 2);
        assert_eq!(seen.unwrap().record, 0x67BE74);

        // unmodified dump templates at off_5B07A0[4] / [2] are all zero:
        // record[1]=0 with v6=2 -> head guard rejects, replay returns 0 with
        // no sub_4536F0 call; a record[1]=1 probe passes and reaches EOF path.
        assert!(r607bk_450d70_rejects_key(4, 0));
        assert!(r607bk_450d70_rejects_key(2, 0));
        assert!(!r607bk_450d70_rejects_key(4, 1));
        assert!(!r607bk_450d70_rejects_key(2, 1));
        assert!(!r607bk_450d70_rejects_key(0, 0)); // v6=1: no second-dword check
        assert!(!r607bk_450d70_rejects_key(5, 0));
        assert!(!r607bk_450d70_rejects_key(6, 0));
        assert!(r607bk_450d70_rejects_key(7, 0)); // v6=40 > 1

        assert_eq!(R607BK_SELECTOR_UNMODIFIED_CALLS, [0, 0, 0, 0]);
        assert_eq!(R607BK_SELECTOR_PATCHED_CALLS, [1, 1, 1, 0]);
        for (i, args) in R607BK_SELECTOR_4536F0_ARGS.iter().enumerate() {
            assert_eq!(args[0], if i == 0 { 4 } else { 2 });
            assert_eq!(args[1], 1);
            assert_eq!(args[2], 0x10019000);
            assert_eq!(args[3], R607BK_OFF_5B07A0[if i == 0 { 4 } else { 2 }]);
        }
    }

    #[test]
    fn r607bk_colors_match_dump_alpha_byte() {
        assert_eq!(R607BK_DUMP_726C9C, 0xFF);
        assert_eq!(R607BK_480B70_RGB, 0x00FFFFFF);
        assert_eq!(R607BK_480B90_RGB, 0x0034F9D5);
        assert_eq!(r607bk_480b70(R607BK_DUMP_726C9C), 0xFFFFFFFF);
        assert_eq!(r607bk_480b90(R607BK_DUMP_726C9C), 0xFF34F9D5);
        for (alpha, e70, e90) in R607BK_COLOR_PROBES {
            assert_eq!(r607bk_480b70(alpha), e70, "alpha {alpha:#x}");
            assert_eq!(r607bk_480b90(alpha), e90, "alpha {alpha:#x}");
        }
        // shift discards bits above bit 7, like `shl eax,24`
        assert_eq!(r607bk_480b70(0x12345678), 0x78FFFFFF);
        assert_eq!(r607bk_480b90(0x12345678), 0x7834F9D5);
        assert_eq!(r607bk_480b70(0), 0x00FFFFFF);
        assert_eq!(r607bk_480b90(0), 0x0034F9D5);
    }

    #[test]
    fn r607bk_526630_fades_dump_audio_slot_ramp() {
        assert_eq!(R607BK_87F334_DUMP, [0; 7]);
        assert_eq!(R607BK_526630_DURATION, 0);
        assert_eq!(R607BK_526630_TARGET, -1);
        assert_eq!(
            r607bk_526630_args(0),
            R607bk54ae20Args {
                handle: 0,
                duration: 0,
                target: -1
            }
        );
        assert_eq!(r607bk_54ae20_duration(0), 1);
        assert_eq!(r607bk_54ae20_duration(-5), 1);
        assert_eq!(r607bk_54ae20_duration(3), 3);

        for d in 0..7 {
            // native dump state: handle 0, slot0 first != 0 -> lookup -8
            assert_ne!(R607BK_526630_SLOT0_FIRST[d], 0, "dump {d}");
            assert_eq!(
                r607bk_564f18_slot_index(
                    0,
                    R607BK_526630_SLOT0_FIRST[d],
                    R607BK_526630_SLOT0_BYTE12[d]
                ),
                -8,
                "dump {d}"
            );
            assert!(R607BK_526630_LIVE_SLOTS[d] >= 2);

            let p = R607BK_526630_PROBES[d];
            assert_eq!(p.probe_idx, p.probe_first & 31);
            assert_eq!(
                r607bk_564f18_slot_index(p.probe_first as i32, p.probe_first, 1),
                p.probe_idx as i32
            );
            let (d5, d6) = r607bk_54ae20_ramp(-1, p.probe_d7, 0);
            assert_eq!(d6, 0xFFFF0000, "dump {d}");
            assert_eq!((d5, d6), (p.probe_d5_after, p.probe_d6_after), "dump {d}");
            assert_eq!(p.probe_d6_after, 0xFFFF0000);

            assert_eq!(p.branch_idx, p.branch_first & 31);
            assert_ne!(p.branch_idx, p.probe_idx);
            let (b5, b6) = r607bk_54ae20_ramp(-1, p.branch_d7, 0);
            assert_eq!(b6, 0xFFFF0000, "dump {d}");
            assert_eq!((b5, b6), (p.branch_d5_after, p.branch_d6_after), "dump {d}");

            assert!(r607bk_54ae20_slot_selected(p.probe_first as i32, 1, 1, 1));
            assert!(!r607bk_54ae20_slot_selected(p.probe_first as i32, 1, 0, 1));
            assert!(!r607bk_54ae20_slot_selected(p.probe_first as i32, 0, 1, 1));
        }
        // concrete pairfinal slot0: d7=0x180000 -> slot5=0xFFE70000, slot6=0xFFFF0000
        assert_eq!(
            r607bk_54ae20_ramp(-1, 0x180000, 0),
            (0xFFE70000, 0xFFFF0000)
        );
        // dialog probe slot 1: d7=0x4B0000 -> slot5=0xFFB40000
        assert_eq!(
            r607bk_54ae20_ramp(-1, 0x4B0000, 0),
            (0xFFB40000, 0xFFFF0000)
        );
        // pause slot0: d7=0 -> both dwords become 0xFFFF0000
        assert_eq!(r607bk_54ae20_ramp(-1, 0, 0), (0xFFFF0000, 0xFFFF0000));
        // negative id / wrong first dword rejected
        assert_eq!(r607bk_564f18_slot_index(-1, 0, 1), -8);
        assert_eq!(r607bk_564f18_slot_index(1184, 0, 1), -8);
    }

    #[test]
    fn r607bk_54f6d0_popcount_matches_dump_dwords() {
        assert_eq!(
            R607BK_54F6D0_CASE_ADDRS,
            [0x726C9C, 0x726C98, 0x9EF372, 0x5C3998, 0x87F334, 0x9EF3B8, 0x9EF3D4]
        );
        for d in 0..7 {
            for c in 0..7 {
                let v = R607BK_54F6D0_CASE_VALUES[d][c];
                assert_eq!(
                    r607bk_54f6d0_popcount(v),
                    R607BK_54F6D0_CASE_POPCOUNT[d][c],
                    "dump {d} case {c}"
                );
                assert_eq!(r607bk_54f6d0_popcount(v), v.count_ones());
            }
        }
        assert_eq!(
            &R607BK_54F6D0_CASE_VALUES[0],
            &[0xFF, 0x10, 0x01000020, 0, 0, 0x4A0, 0x180000]
        );
        assert_eq!(R607BK_54F6D0_CASE_POPCOUNT[0], [8, 1, 2, 0, 0, 3, 2]);
        assert_eq!(R607BK_54F6D0_CASE_VALUES[5][5], 0x20);
        assert_eq!(R607BK_54F6D0_CASE_POPCOUNT[5], [8, 1, 2, 0, 0, 1, 3]);
        assert_eq!(R607BK_54F6D0_CASE_VALUES[6][6], 0);
        assert_eq!(R607BK_54F6D0_CASE_POPCOUNT[6], [8, 1, 2, 0, 0, 3, 0]);
        for (v, c) in R607BK_54F6D0_SYNTH {
            assert_eq!(r607bk_54f6d0_popcount(v), c, "synth {v:#x}");
            assert_eq!(r607bk_54f6d0_popcount(v), v.count_ones());
        }
        assert_eq!(r607bk_54f6d0_popcount(0), 0);
        assert_eq!(r607bk_54f6d0_popcount(0xFFFFFFFF), 32);
        assert_eq!(r607bk_54f6d0_popcount(0x80000000), 1);
        assert_eq!(r607bk_54f6d0_popcount(0x7FFFFFFF), 31);
    }

    #[test]
    fn r607bk_55b820_forwards_thrashfont_tag_size_arena() {
        assert_eq!(R607BK_55B820_TAG_EA, 0x5AA7AC);
        assert_eq!(R607BK_55B820_TAG_CSTR, b"THRASHFONT\0");
        assert_eq!(&R607BK_55B820_TAG_BYTES[..11], b"THRASHFONT\0");
        assert_eq!(&R607BK_55B820_TAG_BYTES[11..], b"\0RETR");
        assert_eq!(R607BK_DUMP_5C3998, 0);
        assert_eq!(R607BK_55B820_PROBE_SIZES, [0, 0x40, 0x3329C, 0x7FFFFFFF]);
        for size in R607BK_55B820_PROBE_SIZES {
            let args = r607bk_55b820_args(size, R607BK_DUMP_5C3998);
            assert_eq!(
                args,
                R607bk545990Args {
                    tag: 0x5AA7AC,
                    size,
                    arena: 0
                }
            );
            // sub_545990 stub returned 0x5A5A5A5A at the oracle; the wrapper
            // is a tail call, so the sentinel passes through.
            let mut got = None;
            let ret = r607bk_55b820_forward(size, R607BK_DUMP_5C3998, |a| {
                got = Some(a);
                0x5A5A5A5A
            });
            assert_eq!(ret, 0x5A5A5A5A);
            assert_eq!(got, Some(args));
        }
        // arena comes from dword_5C3998, not from a constant
        assert_eq!(r607bk_55b820_args(0x40, 7).arena, 7);
    }

    #[test]
    fn r607bk_4522a0_flag_getter_matches_dump_records() {
        assert_eq!(R607BK_4522A0_RECORD_BASE, 0x67BE74);
        assert_eq!(R607BK_4522A0_RECORD_STRIDE, 172);
        assert_eq!(R607BK_4522A0_RECORD_COUNT, 60);
        assert_eq!(R607BK_4522A0_FLAG_OFFSET, 0x18);
        assert_eq!(
            R607BK_4522A0_RECORD_BASE + R607BK_4522A0_FLAG_OFFSET,
            0x67BE8C
        );
        assert_eq!(R607BK_4522A0_DUMP_FLAGS.len(), 60);
        for (i, flag) in R607BK_4522A0_DUMP_FLAGS.iter().enumerate() {
            assert_eq!(*flag, 0xFFFFFFFF, "record {i}");
            assert_eq!(r607bk_4522a0_flag(*flag), 1, "record {i}");
        }
        // record slot 59 ends at 0x67BE74 + 172*59 + 0x18 < 0x67BE74 + 172*60
        assert!(
            R607BK_4522A0_RECORD_BASE
                + R607BK_4522A0_RECORD_STRIDE * (R607BK_4522A0_RECORD_COUNT as u32 - 1)
                + R607BK_4522A0_FLAG_OFFSET
                == 0x67E630
        );
        assert_eq!(
            R607BK_4522A0_PROBE_ADDRS,
            [0x7C4B80, 0x726C98, 0x726C9C, 0x9EF3B8, 0x9EF3D4]
        );
        for d in 0..7 {
            for (j, addr) in R607BK_4522A0_PROBE_ADDRS.iter().enumerate() {
                let v = R607BK_4522A0_PROBE_VALUES[d][j];
                assert_eq!(
                    r607bk_4522a0_flag(v),
                    R607BK_4522A0_PROBE_RESULTS[d][j],
                    "dump {d} probe {addr:#x}"
                );
                assert_eq!(r607bk_4522a0_flag(v), v & 1);
            }
        }
        assert_eq!(r607bk_4522a0_flag(0x10), 0);
        assert_eq!(r607bk_4522a0_flag(0xFF), 1);
        assert_eq!(r607bk_4522a0_flag(0x05), 1);
        for (v, e) in R607BK_4522A0_SYNTH {
            assert_eq!(r607bk_4522a0_flag(v), e, "synth {v:#x}");
        }
    }
}
