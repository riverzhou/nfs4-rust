//! Round 607 Batch BL -- dump-numeric alignment of eight 3-caller helpers.
//!
//! Every code byte, literal string, global and object field below was read
//! from the seven sparse read-only dumps through their `.full.bin.ranges.json`
//! sidecars (never by indexing `full.bin` with a VA), or produced by the
//! Unicorn oracle `build/recon/agent_round607/batch_bl/oracle_bl607.py`,
//! which executes the dumped x86-32 body against that same dump's memory.
//! The raw oracle output is `build/recon/agent_round607/batch_bl/oracle_bl607.json`.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00488370 | `sub_488370` | 12 dump-resident records with the 0x48A170 callback block: +0xB4 is 0 (8x) / 1 (4x); +0xB4 probe 0x89ABCDEF returns 0x89ABCDEF |
//! | 0x005668FC | `sub_5668FC` | EAX=0x59A7D8/0x59A7F8 strings + EDX="SetAppCompatData"/"SetProcessAffinityMask"/"SetDllDirectoryA"; IAT 0x58F598 = dump OS pointer; 3 callsites |
//! | 0x004C7040 | `sub_4C7040` | dword_7C3C10=0 in 7/7 dumps; selector 0x8287B8=0 -> unk_5B9BC8[0]=0 -> off_5BA2BC[0]="eng" |
//! | 0x00566A8C | `sub_566A8C` | caller chain 0x59A784 "drivers\\" + 0x8287EC "vulkan" + 0x59A790 "\\thrash.ini" -> 25-char buffer, ECX 0x104->0xFC->0xF6->0xEB |
//! | 0x00552010 | `sub_552010` | off_5C4454=0x551FF0 in 7/7; queue head/tail (18/19 etc.) -> oracle returns 0x8800,0x77 for live input dumps, 0 for empty |
//! | 0x0056DDB0 | `sub_56DDB0` | 7 dumps x list heads: 40-node chains (head 0x52EE754 etc.) and stale-count 85 chains of 2..5 nodes |
//! | 0x00576C00 | `sub_576C00` | 35 dump-value pairs (tick 0x4DF7492, queue entry 0x88000000, ...) plus 15 boundary probes |
//! | 0x00503EF0 | `sub_503EF0` | dump GetTickCount path returns 0x4DFE53E etc; KUSER 0x7FFE0320=0x4FDD85 * 0x0FA00000 >> 24; +0x70AC vs stored 0x7C4BF0 |
//!
//! No reference picture, perceptual metric or parameter search is involved.
#![allow(dead_code)]

/// Dump order used by every per-dump array in this module.
pub const R607BL_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub fn r607bl_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

// ===========================================================================
// Code pins (7/7 dumps identical; SHA-256 and FNV-1a 64 in oracle_bl607.json)
// ===========================================================================

pub const R607BL_488370_CODE: [u8; 22] = [
    0x55, 0x89, 0xe5, 0x83, 0xec, 0x04, 0x89, 0x45, 0xfc, 0x8b, 0x45, 0xfc, 0x8b, 0x80, 0xb4, 0x00,
    0x00, 0x00, 0x89, 0xec, 0x5d, 0xc3,
];
pub const R607BL_488370_CODE_FNV1A64: u64 = 0x771b_2a87_67bc_ffc7;
pub const R607BL_488370_CODE_SHA256: &str =
    "d38130a91b6cdea14b11b04a7fa3a681baa8978457778267e4f8aa0f1d229cee";

pub const R607BL_5668FC_CODE: [u8; 22] = [
    0x51, 0x52, 0xe8, 0xdd, 0xff, 0xff, 0xff, 0x85, 0xc0, 0x74, 0x08, 0x52, 0x50, 0xff, 0x15, 0x98,
    0xf5, 0x58, 0x00, 0x5a, 0x59, 0xc3,
];
pub const R607BL_5668FC_CODE_FNV1A64: u64 = 0x5a90_b494_0529_705e;
pub const R607BL_5668FC_CODE_SHA256: &str =
    "92a0dfbe7bae079b9328353bb9f45c9fd0548d59277f607ce3686a9816154ca0";

pub const R607BL_4C7040_CODE: [u8; 21] = [
    0x55, 0x89, 0xe5, 0x83, 0xec, 0x04, 0xa1, 0x10, 0x3c, 0x7c, 0x00, 0x89, 0x45, 0xfc, 0x8b, 0x45,
    0xfc, 0x89, 0xec, 0x5d, 0xc3,
];
pub const R607BL_4C7040_CODE_FNV1A64: u64 = 0x5e5d_5577_25af_55a5;
pub const R607BL_4C7040_CODE_SHA256: &str =
    "9ff6d44fdc18127c4ccfc8cc0e8fb2345b65ca5a3c9d649416556b1c3f84cf58";

pub const R607BL_566A8C_CODE: [u8; 20] = [
    0x50, 0x31, 0xc0, 0x85, 0xc9, 0x74, 0x0b, 0xac, 0xaa, 0x84, 0xc0, 0x74, 0x03, 0x49, 0xeb, 0xf3,
    0x4e, 0x4f, 0x58, 0xc3,
];
pub const R607BL_566A8C_CODE_FNV1A64: u64 = 0xf9e5_586f_e0b1_5cf1;
pub const R607BL_566A8C_CODE_SHA256: &str =
    "ff099b97179d1fcbaa9c19ff0eb9a86b08d312f294e308afac0e63df01769531";

pub const R607BL_552010_CODE: [u8; 19] = [
    0x83, 0x3d, 0x54, 0x44, 0x5c, 0x00, 0x00, 0x75, 0x03, 0x31, 0xc0, 0xc3, 0xff, 0x15, 0x54, 0x44,
    0x5c, 0x00, 0xc3,
];
pub const R607BL_552010_CODE_FNV1A64: u64 = 0x4fd6_f902_71ac_32b4;
pub const R607BL_552010_CODE_SHA256: &str =
    "e5c74ea5299484b3632f9f7119cded6f3cbe1c5a5248f524d3cc63a82179e66f";

pub const R607BL_56DDB0_CODE: [u8; 19] = [
    0x8b, 0x00, 0x85, 0xc0, 0x74, 0x0c, 0x4a, 0x83, 0xfa, 0xff, 0x74, 0x06, 0x8b, 0x00, 0x85, 0xc0,
    0x75, 0xf4, 0xc3,
];
pub const R607BL_56DDB0_CODE_FNV1A64: u64 = 0x7ccc_7983_a592_5d67;
pub const R607BL_56DDB0_CODE_SHA256: &str =
    "fd9e2fdaefb4d75e7fb10fd8b22b1b4decf403513e67d24589bba3cd8d5f02f2";

pub const R607BL_576C00_CODE: [u8; 18] = [
    0x51, 0x89, 0xc1, 0x24, 0x80, 0x09, 0xd0, 0x39, 0xc8, 0x73, 0x05, 0x05, 0x80, 0x00, 0x00, 0x00,
    0x59, 0xc3,
];
pub const R607BL_576C00_CODE_FNV1A64: u64 = 0x2b14_f4d2_d399_03a9;
pub const R607BL_576C00_CODE_SHA256: &str =
    "eaa01c0217c40fdb9a4967b7653a1bfe753f1ed30510e2a61cb37a352d3b5560";

pub const R607BL_503EF0_CODE: [u8; 16] = [
    0x51, 0x52, 0x55, 0x89, 0xe5, 0x2e, 0xff, 0x15, 0xac, 0xf5, 0x58, 0x00, 0x5d, 0x5a, 0x59, 0xc3,
];
pub const R607BL_503EF0_CODE_FNV1A64: u64 = 0xdc2e_0e17_cb6a_4acf;
pub const R607BL_503EF0_CODE_SHA256: &str =
    "a4abb82a405b2ab30881a4a2661d354598892d10dc06e33cc1fdc44f5dacc6e5";

// ===========================================================================
// sub_488370 @ 0x00488370 — return *(u32*)(a1 + 0xB4)
// ---------------------------------------------------------------------------
// The dump-resident callback block [0x48AF50,0x48B0C0,0x48AF20,0x48B090,
// 0x48A170,0x48ACD0,0x48AEF0,0,0x48B050] starts at record+0x34.  It occurs at
// the same 12 low addresses in all seven dumps; each record also satisfies the
// field pattern written by sub_48AF50 (+0x58 word, +0x60 word, +0xA0=18,
// +0xA4=-1, +0xAC=1).
// ===========================================================================

pub const R607BL_488370_RECORD_BASES: [u32; 12] = [
    0x005B_58FC,
    0x0069_5B2C,
    0x0069_F21C,
    0x006A_0C5C,
    0x006A_0E8C,
    0x006C_11B4,
    0x006C_12CC,
    0x006D_6B54,
    0x006D_6D84,
    0x006D_6E9C,
    0x006D_70CC,
    0x006D_752C,
];
/// `*(u32*)(base + 0xB4)` sampled by the oracle in every dump (identical).
pub const R607BL_488370_FIELD180_BY_DUMP: [[u32; 12]; 7] = [
    [0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0],
    [0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0],
    [0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0],
    [0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0],
    [0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0],
    [0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0],
    [0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0],
];
pub const R607BL_488370_RECORD_W88: [u16; 12] =
    [250, 287, 124, 184, 116, 435, 506, 300, 268, 268, 300, 118];
pub const R607BL_488370_RECORD_W96: [u16; 12] = [5, 13, 9, 2, 7, 8, 8, 8, 6, 1, 6, 8];
pub const R607BL_488370_RECORD_D132: [u32; 12] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 3];

/// Full 184-byte record at pairfinal 0x00695B2C (includes +0xB4 = 1).
pub const R607BL_488370_OBJECT_695B2C: [u8; 184] = [
    0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x13, 0x31, 0x01, 0x5a, 0x00,
    0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xdf, 0x70, 0x71, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x5a, 0x00, 0x31, 0x01, 0x1f, 0x01, 0xd1, 0x00, 0x00, 0x00,
    0x18, 0x4d, 0x0e, 0x00, 0x50, 0xaf, 0x48, 0x00, 0xc0, 0xb0, 0x48, 0x00, 0x20, 0xaf, 0x48, 0x00,
    0x90, 0xb0, 0x48, 0x00, 0x70, 0xa1, 0x48, 0x00, 0xd0, 0xac, 0x48, 0x00, 0xf0, 0xae, 0x48, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x50, 0xb0, 0x48, 0x00, 0x1f, 0x01, 0xd1, 0x00, 0x04, 0x01, 0xcc, 0x00,
    0x0d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x12, 0x00, 0x00, 0x00, 0xd5, 0xf9, 0x34, 0xff,
    0x00, 0x00, 0x00, 0x00, 0xed, 0x79, 0x38, 0xff, 0xff, 0xff, 0xff, 0xff, 0xf8, 0xe8, 0xe8, 0xff,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x12, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
];
pub const R607BL_488370_OBJECT_695B2C_FNV1A64: u64 = 0xe16f_6e93_8c07_41ae;
pub const R607BL_488370_OBJECT_695B2C_SHA256: &str =
    "559fe67e479a3bd27fe865100e0b0865e1048e5e5ba6c2072e1b6f754f2e5118";

/// `sub_488370`: `mov eax, [eax]; mov eax, [eax+0xB4]`.
pub fn r607bl_488370_field180(object: &[u8]) -> u32 {
    assert!(object.len() >= 184, "record must cover +0xB4..+0xB8");
    let bytes: [u8; 4] = object[180..184].try_into().expect("4 bytes");
    u32::from_le_bytes(bytes)
}

// ===========================================================================
// sub_4C7040 @ 0x004C7040 — return dword_7C3C10 (language id)
// ---------------------------------------------------------------------------
// 7/7 dumps: dword_7C3C10=0, dword_8287B8=0, unk_5B9BC8[0..6]=0..5, and
// sub_4C19C0 stores unk_5B9BC8[dword_8287B8] into dword_7C3C10.  off_5BA2BC[0]
// points at "eng" at 0x598E97.
// ===========================================================================

pub const R607BL_4C7040_LANGUAGE_TABLE: [u32; 6] = [0, 1, 2, 3, 4, 5];
pub const R607BL_4C7040_SELECTOR_8287B8: [u32; 7] = [0; 7];
pub const R607BL_4C7040_STORED_7C3C10: [u32; 7] = [0; 7];
pub const R607BL_4C7040_LANGUAGE_NAMES: [&str; 7] =
    ["eng", "ger", "fre", "spa", "ita", "swe", "jap"];
pub const R607BL_4C7040_LANG0_POINTER: u32 = 0x0059_8E97;

/// `sub_4C19C0` selects the language id that `sub_4C7040` simply returns.
pub fn r607bl_4c7040_select(selector: u32, table: &[u32; 6]) -> u32 {
    table[selector as usize]
}

/// `sub_4C7040`: `mov eax, ds:dword_7C3C10`.
pub fn r607bl_4c7040(value: u32) -> u32 {
    value
}

// ===========================================================================
// sub_5668FC @ 0x005668FC — GetProcAddress(sub_5668E0(a1), a2)
// ---------------------------------------------------------------------------
// 0x5668E0 = GetModuleHandleA(a1) (IAT 0x58F588) or LoadLibraryA(a1)
// (IAT 0x58F5D4).  0x5668FC then calls GetProcAddress (IAT 0x58F598).  The
// three callsites pin the strings/pairs below and pass EAX=a1, EDX=a2.
// ===========================================================================

pub const R607BL_5668FC_IAT_GMH: [u32; 7] = [
    0x761A_0D00,
    0x761A_0D00,
    0x761A_0D00,
    0x761A_0D00,
    0x761A_0D00,
    0x7673_0D00,
    0x7673_0D00,
];
pub const R607BL_5668FC_IAT_LL: [u32; 7] = [
    0x675B_EB90,
    0x761A_0E70,
    0x761A_0E70,
    0x761A_0E70,
    0x761A_0E70,
    0x7673_0E70,
    0x7673_0E70,
];
pub const R607BL_5668FC_IAT_GPA: [u32; 7] = [
    0x675B_EBD0,
    0x7619_F7F0,
    0x7619_F7F0,
    0x7619_F7F0,
    0x7619_F7F0,
    0x7672_F7F0,
    0x7672_F7F0,
];
/// `(EAX, EDX)` at the three callers (dump addresses; (a1, a2)).
pub const R607BL_5668FC_CALLS: [[u32; 2]; 3] = [
    [0x0059_A7D8, 0x0059_A7E4],
    [0x0059_A7F8, 0x0059_A808],
    [0x0059_A7F8, 0x0059_A820],
];
pub const R607BL_5668FC_STR_DDRAW: &[u8] = b"DDRAW.DLL\0";
pub const R607BL_5668FC_STR_SETAPPCOMPAT: &[u8] = b"SetAppCompatData\0";
pub const R607BL_5668FC_STR_KERNEL32: &[u8] = b"KERNEL32.DLL\0";
pub const R607BL_5668FC_STR_SETPROCAFFINITY: &[u8] = b"SetProcessAffinityMask\0";
pub const R607BL_5668FC_STR_SETDLLDIR: &[u8] = b"SetDllDirectoryA\0";

/// `sub_5668E0`: GetModuleHandleA; only when it returns 0, LoadLibraryA.
pub fn r607bl_5668e0(get_module: impl FnOnce() -> u32, load_library: impl FnOnce() -> u32) -> u32 {
    let handle = get_module();
    if handle != 0 {
        handle
    } else {
        load_library()
    }
}

/// `sub_5668FC`: resolve via sub_5668E0; null module short-circuits, else
/// GetProcAddress(module, proc_name).
pub fn r607bl_5668fc(
    module: Option<u32>,
    proc_name: u32,
    get_proc: impl FnOnce(u32, u32) -> u32,
) -> u32 {
    match module {
        None => 0,
        Some(handle) => get_proc(handle, proc_name),
    }
}

// ===========================================================================
// sub_566A8C @ 0x00566A8C — count-limited strcpy, rewinding cursors at NUL
// ---------------------------------------------------------------------------
// ESI=src, EDI=dst, ECX=count; EAX is saved/restored.  Copies a NUL and stops
// immediately (ECX is not decremented for it), then dec ESI/EDI so cursors
// point back at the NUL, allowing chained concatenation.
// ===========================================================================

pub const R607BL_566A8C_DRIVERS: &[u8] = b"drivers\\\0";
pub const R607BL_566A8C_VULKAN: &[u8] = b"vulkan\0";
pub const R607BL_566A8C_INI: &[u8] = b"\\thrash.ini\0";
pub const R607BL_566A8C_SINGLE_PROC: &[u8] = b"SingleProcAffinity\0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R607blCopyResult {
    /// ESI after the call (0-based source cursor; points at the NUL on a hit).
    pub src_cursor: usize,
    /// EDI after the call (0-based destination cursor; points at the NUL on a hit).
    pub dst_cursor: usize,
    /// ECX after the call (never decremented for the copied NUL).
    pub remaining: u32,
}

pub fn r607bl_566a8c(count: u32, src: &[u8], dst: &mut [u8]) -> R607blCopyResult {
    r607bl_566a8c_from(count, src, dst, 0)
}

/// Same body with the caller's existing EDI offset (relative to `dst`), used
/// for the three-step `drivers\` + `vulkan` + `	hrash.ini` chain.
pub fn r607bl_566a8c_from(
    count: u32,
    src: &[u8],
    dst: &mut [u8],
    dst_start: usize,
) -> R607blCopyResult {
    let mut src_cursor = 0usize;
    let mut dst_cursor = dst_start;
    let mut remaining = count;
    loop {
        if remaining == 0 {
            break;
        }
        let byte = src[src_cursor];
        src_cursor += 1;
        dst[dst_cursor] = byte;
        dst_cursor += 1;
        if byte == 0 {
            src_cursor -= 1;
            dst_cursor -= 1;
            break;
        }
        remaining -= 1;
    }
    R607blCopyResult {
        src_cursor,
        dst_cursor,
        remaining,
    }
}

// ===========================================================================
// sub_552010 @ 0x00552010 — call off_5C4454() when non-null, else 0
// ---------------------------------------------------------------------------
// 7/7 dumps have off_5C4454 = 0x551FF0.  0x551FF0 calls sub_54DDC0 (queue
// 0x9E94C4 head / 0x9E94CC tail / 0x9E94D0 size, entries at 0x9E9030) and
// returns (u16)result after 0x56C890's handler lookup.  The handler tables
// 0xA11B3C (256 B), 0xA11D3C (256 B), 0xA11C38 (64 dwords) are all zero in
// every dump, so the callback returns the masked queue value.
// ===========================================================================

pub const R607BL_552010_CALLBACK_OFF_5C4454: u32 = 0x0055_1FF0;
pub const R607BL_552010_QUEUE_HEAD: [u32; 7] = [18, 18, 18, 18, 18, 8, 23];
pub const R607BL_552010_QUEUE_TAIL: [u32; 7] = [19, 18, 18, 19, 19, 8, 23];
pub const R607BL_552010_QUEUE_ENTRY: [u32; 7] = [0x8800_0000, 0, 0, 0x0077_0000, 0x0077_1100, 0, 0];
pub const R607BL_552010_ORACLE_RET: [u32; 7] = [0x8800, 0, 0, 0x77, 0x77, 0, 0];

pub fn r607bl_552010(callback_present: bool, callback: impl FnOnce() -> u32) -> u32 {
    if callback_present {
        callback()
    } else {
        0
    }
}

/// Observed part of callback 0x551FF0: sub_54DDC0's arithmetic shift of the
/// high word of the queue entry, then `and eax,0xffff`; lookup tables are 0.
/// Returns None when the high word is zero (sub_551F20 would run; no such
/// non-empty queue is present in the seven dumps).
pub fn r607bl_551ff0_from_queue(head: u32, tail: u32, entry: u32) -> Option<u32> {
    if head == tail {
        return Some(0);
    }
    let high = ((entry as i32) >> 16) as u32;
    if high == 0 {
        return None;
    }
    Some(high & 0xFFFF)
}

// ===========================================================================
// sub_56DDB0 @ 0x0056DDB0 — walk a singly linked list by index
// ---------------------------------------------------------------------------
// EAX = address of the head-pointer field (so result starts at *(u32*)a1);
// EDX = a2; loop decrements first: a2=0 -> node0, a2=1 -> node1, ...
// Each node's first dword is the next pointer.  The 7 dumps' 28-byte list
// roots and 40/85-node chains are already materialised in
// `retail_dump_align602_ag` (Round 602 batch AG); the oracle here re-walks
// the live dump chains through the dumped 19-byte body.
// ===========================================================================

pub fn r607bl_56ddb0(head: u32, mut a2: i32, next: impl Fn(u32) -> u32 + Copy) -> u32 {
    let mut result = head;
    while result != 0 {
        a2 = a2.wrapping_sub(1);
        if a2 == -1 {
            break;
        }
        result = next(result);
    }
    result
}

// ===========================================================================
// sub_576C00 @ 0x00576C00 — next phase value on a 128-unit cycle
// ---------------------------------------------------------------------------
// `and al,0x80` changes only the low byte of EAX: EAX=(a1 & 0xFFFF_FF80)|a2.
// If that unsigned value is below a1, add 0x80 (32-bit wrap).  With a byte
// a2 this is the least value >= a1 whose low 7 bits equal a2 & 0x7F.
// ===========================================================================

pub fn r607bl_576c00(a1: u32, a2: u32) -> u32 {
    let mut result = (a1 & 0xFFFF_FF80) | a2;
    if result < a1 {
        result = result.wrapping_add(0x80);
    }
    result
}

/// 7 dumps x 5 dump-value pairs: (dword_7C4BF0, 0x9E94C4), (dword_7C3C10,
/// 0x9E94C4), (0x9E94C4, byte_7C4BF0), (queue entry, 0x9E94C4), (0, 0x9E94C4).
pub const R607BL_576C00_DUMP_CASES: [(u32, u32, u32); 35] = [
    (0x04df_7492, 0x12, 0x04df_7492),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x0000_0012, 0x92, 0x0000_0092),
    (0x8800_0000, 0x12, 0x8800_0012),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x0501_4659, 0x12, 0x0501_4692),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x0000_0012, 0x59, 0x0000_0059),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x0502_616d, 0x12, 0x0502_6192),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x0000_0012, 0x6d, 0x0000_006d),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x06b1_d092, 0x12, 0x06b1_d092),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x0000_0012, 0x92, 0x0000_0092),
    (0x0077_0000, 0x12, 0x0077_0012),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x06b2_bd05, 0x12, 0x06b2_bd12),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x0000_0012, 0x05, 0x0000_0085),
    (0x0077_1100, 0x12, 0x0077_1112),
    (0x0000_0000, 0x12, 0x0000_0012),
    (0x0a96_e476, 0x08, 0x0a96_e488),
    (0x0000_0000, 0x08, 0x0000_0008),
    (0x0000_0008, 0x76, 0x0000_0076),
    (0x0000_0000, 0x08, 0x0000_0008),
    (0x0000_0000, 0x08, 0x0000_0008),
    (0x0ab3_6ad5, 0x17, 0x0ab3_6b17),
    (0x0000_0000, 0x17, 0x0000_0017),
    (0x0000_0017, 0xd5, 0x0000_00d5),
    (0x0000_0000, 0x17, 0x0000_0017),
    (0x0000_0000, 0x17, 0x0000_0017),
];

pub const R607BL_576C00_BOUNDARY: [(u32, u32, u32); 15] = [
    (0x0000_0000, 0x00, 0x0000_0000),
    (0x0000_0000, 0x7f, 0x0000_007f),
    (0x0000_007f, 0x7f, 0x0000_007f),
    (0x0000_007f, 0x00, 0x0000_0080),
    (0x0000_0080, 0x00, 0x0000_0080),
    (0x0000_0080, 0x7f, 0x0000_00ff),
    (0x0000_0081, 0x00, 0x0000_0100),
    (0x0000_0090, 0x20, 0x0000_00a0),
    (0x0000_00a0, 0x20, 0x0000_00a0),
    (0x0000_00b0, 0x20, 0x0000_0120),
    (0x1234_5678, 0x20, 0x1234_56a0),
    (0xffff_ffff, 0x00, 0x0000_0000),
    (0xffff_ffff, 0x7f, 0xffff_ffff),
    (0xffff_ff80, 0x7f, 0xffff_ffff),
    (0x0000_0010, 0xff, 0x0000_00ff),
];

// ===========================================================================
// sub_503EF0 @ 0x00503EF0 — GetTickCount via IAT 0x58F5AC
// ---------------------------------------------------------------------------
// The dump's IAT points at kernel32's wrapper (e.g. 0x761A2640: `push ecx;
// call [0x76201AB4]; pop ecx; ret`), which calls 0x7747A030 reading the
// KUSER_SHARED_DATA tick (0x7FFE0320) and increment (0x7FFE0004):
// return = (tick * increment) >> 24.  dword_7C4BF0 still holds an earlier
// return of this same function (0x4DF7492 in pairfinal), so the oracle's new
// return is exactly `stored + delta_ms`.
// ===========================================================================

pub const R607BL_503EF0_IAT_SLOT: u32 = 0x0058_F5AC;
pub const R607BL_503EF0_IAT_POINTER_TARGET: [u32; 7] = [
    0x761A_2640,
    0x761A_2640,
    0x761A_2640,
    0x761A_2640,
    0x761A_2640,
    0x7673_2640,
    0x7673_2640,
];
pub const R607BL_503EF0_TARGET: [u32; 7] = [
    0x7747_A030,
    0x7747_A030,
    0x7747_A030,
    0x7747_A030,
    0x7747_A030,
    0x75BE_A030,
    0x75BE_A030,
];
pub const R607BL_503EF0_KUSER_TICK: [u32; 7] = [
    0x004F_DD85,
    0x0052_076E,
    0x0052_198D,
    0x006D_B74D,
    0x006D_C668,
    0x00AD_840A,
    0x00AF_5DAD,
];
pub const R607BL_503EF0_KUSER_INCREMENT: u32 = 0x0FA0_0000;
pub const R607BL_503EF0_ORACLE_RETURNS: [u32; 7] = [
    0x04DF_E53E,
    0x0501_B416,
    0x0502_CF3B,
    0x06B2_5013,
    0x06B3_3C19,
    0x0A97_2F1C,
    0x0AB4_17AF,
];
pub const R607BL_503EF0_STORED_7C4BF0: [u32; 7] = [
    0x04DF_7492,
    0x0501_4659,
    0x0502_616D,
    0x06B1_D092,
    0x06B2_BD05,
    0x0A96_E476,
    0x0AB3_6AD5,
];
pub const R607BL_503EF0_DELTA_MS: [u32; 7] = [
    0x0000_70AC,
    0x0000_6DBD,
    0x0000_6DCE,
    0x0000_7F81,
    0x0000_7F14,
    0x0000_4AA6,
    0x0000_ACDA,
];

/// `sub_503EF0`: tail-call of the imported GetTickCount.
pub fn r607bl_503ef0(get_tick_count: impl FnOnce() -> u32) -> u32 {
    get_tick_count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::retail_dump_align602_ag::{R602AG_CHAIN40, R602AG_CHAIN85, R602AG_ROOTS};

    #[test]
    fn r607bl_code_pins_match_seven_dump_hashes() {
        assert_eq!(
            r607bl_fnv1a64(&R607BL_488370_CODE),
            R607BL_488370_CODE_FNV1A64
        );
        assert_eq!(
            r607bl_fnv1a64(&R607BL_5668FC_CODE),
            R607BL_5668FC_CODE_FNV1A64
        );
        assert_eq!(
            r607bl_fnv1a64(&R607BL_4C7040_CODE),
            R607BL_4C7040_CODE_FNV1A64
        );
        assert_eq!(
            r607bl_fnv1a64(&R607BL_566A8C_CODE),
            R607BL_566A8C_CODE_FNV1A64
        );
        assert_eq!(
            r607bl_fnv1a64(&R607BL_552010_CODE),
            R607BL_552010_CODE_FNV1A64
        );
        assert_eq!(
            r607bl_fnv1a64(&R607BL_56DDB0_CODE),
            R607BL_56DDB0_CODE_FNV1A64
        );
        assert_eq!(
            r607bl_fnv1a64(&R607BL_576C00_CODE),
            R607BL_576C00_CODE_FNV1A64
        );
        assert_eq!(
            r607bl_fnv1a64(&R607BL_503EF0_CODE),
            R607BL_503EF0_CODE_FNV1A64
        );
        assert_eq!(R607BL_488370_CODE.len(), 22);
        assert_eq!(R607BL_5668FC_CODE.len(), 22);
        assert_eq!(R607BL_4C7040_CODE.len(), 21);
        assert_eq!(R607BL_566A8C_CODE.len(), 20);
        assert_eq!(R607BL_552010_CODE.len(), 19);
        assert_eq!(R607BL_56DDB0_CODE.len(), 19);
        assert_eq!(R607BL_576C00_CODE.len(), 18);
        assert_eq!(R607BL_503EF0_CODE.len(), 16);
        for sha in [
            R607BL_488370_CODE_SHA256,
            R607BL_5668FC_CODE_SHA256,
            R607BL_4C7040_CODE_SHA256,
            R607BL_566A8C_CODE_SHA256,
            R607BL_552010_CODE_SHA256,
            R607BL_56DDB0_CODE_SHA256,
            R607BL_576C00_CODE_SHA256,
            R607BL_503EF0_CODE_SHA256,
        ] {
            assert_eq!(sha.len(), 64);
        }
    }

    #[test]
    fn r607bl_488370_field180_matches_twelve_dump_records() {
        assert_eq!(
            r607bl_fnv1a64(&R607BL_488370_OBJECT_695B2C),
            R607BL_488370_OBJECT_695B2C_FNV1A64
        );
        assert_eq!(r607bl_488370_field180(&R607BL_488370_OBJECT_695B2C), 1);
        assert_eq!(R607BL_488370_RECORD_BASES.len(), 12);
        assert_eq!(R607BL_488370_RECORD_BASES[0], 0x005B_58FC);
        assert_eq!(R607BL_488370_RECORD_BASES[1], 0x0069_5B2C);
        assert_eq!(R607BL_488370_RECORD_BASES[11], 0x006D_752C);
        let mut ones = 0u32;
        for d in 0..7 {
            let fields = R607BL_488370_FIELD180_BY_DUMP[d];
            for (i, &field) in fields.iter().enumerate() {
                let mut record = [0u8; 184];
                record[180..184].copy_from_slice(&field.to_le_bytes());
                assert_eq!(r607bl_488370_field180(&record), field);
                // The actual 184-byte pairfinal record must agree at index 1.
                if d == 0 && i == 1 {
                    assert_eq!(r607bl_488370_field180(&R607BL_488370_OBJECT_695B2C), field);
                }
                if d == 0 {
                    ones += u32::from(field != 0);
                }
            }
        }
        assert_eq!(ones, 4);
        let mut probe = R607BL_488370_OBJECT_695B2C;
        probe[180..184].copy_from_slice(&0x89AB_CDEFu32.to_le_bytes());
        assert_eq!(r607bl_488370_field180(&probe), 0x89AB_CDEF);
    }

    #[test]
    fn r607bl_4c7040_language_id_matches_dump_selector() {
        assert_eq!(R607BL_4C7040_LANGUAGE_TABLE, [0, 1, 2, 3, 4, 5]);
        assert_eq!(R607BL_4C7040_LANGUAGE_NAMES[0], "eng");
        assert_eq!(R607BL_4C7040_LANGUAGE_NAMES[6], "jap");
        assert_eq!(R607BL_4C7040_LANG0_POINTER, 0x0059_8E97);
        for d in 0..7 {
            let selector = R607BL_4C7040_SELECTOR_8287B8[d];
            assert_eq!(selector, 0);
            let selected = r607bl_4c7040_select(selector, &R607BL_4C7040_LANGUAGE_TABLE);
            assert_eq!(selected, 0);
            assert_eq!(selected, R607BL_4C7040_STORED_7C3C10[d]);
            assert_eq!(r607bl_4c7040(selected), 0);
        }
    }

    #[test]
    fn r607bl_5668fc_resolves_proc_after_dump_module_lookup() {
        assert_eq!(R607BL_5668FC_STR_DDRAW, b"DDRAW.DLL\0");
        assert_eq!(R607BL_5668FC_STR_SETAPPCOMPAT, b"SetAppCompatData\0");
        assert_eq!(R607BL_5668FC_STR_KERNEL32, b"KERNEL32.DLL\0");
        assert_eq!(
            R607BL_5668FC_STR_SETPROCAFFINITY,
            b"SetProcessAffinityMask\0"
        );
        assert_eq!(R607BL_5668FC_STR_SETDLLDIR, b"SetDllDirectoryA\0");
        let call_strings = [
            (R607BL_5668FC_STR_DDRAW, R607BL_5668FC_STR_SETAPPCOMPAT),
            (
                R607BL_5668FC_STR_KERNEL32,
                R607BL_5668FC_STR_SETPROCAFFINITY,
            ),
            (R607BL_5668FC_STR_KERNEL32, R607BL_5668FC_STR_SETDLLDIR),
        ];
        assert_eq!(R607BL_5668FC_CALLS[0], [0x0059_A7D8, 0x0059_A7E4]);
        assert_eq!(R607BL_5668FC_CALLS[1], [0x0059_A7F8, 0x0059_A808]);
        assert_eq!(R607BL_5668FC_CALLS[2], [0x0059_A7F8, 0x0059_A820]);
        for d in 0..7 {
            assert_ne!(R607BL_5668FC_IAT_GMH[d], 0);
            assert_ne!(R607BL_5668FC_IAT_LL[d], 0);
            assert_ne!(R607BL_5668FC_IAT_GPA[d], 0);
        }
        for (i, &[eax, edx]) in R607BL_5668FC_CALLS.iter().enumerate() {
            assert_eq!(edx, {
                // EDX is the address of the second literal string.
                match i {
                    0 => 0x0059_A7E4,
                    1 => 0x0059_A808,
                    _ => 0x0059_A820,
                }
            });
            let (module_s, proc_s) = call_strings[i];
            assert_eq!(module_s[module_s.len() - 1], 0);
            assert_eq!(proc_s[proc_s.len() - 1], 0);
            let ret = r607bl_5668fc(Some(0x1000_0001), edx, |h, p| {
                assert_eq!(h, 0x1000_0001);
                assert_eq!(p, edx);
                assert_eq!(eax, R607BL_5668FC_CALLS[i][0]);
                0x1234_5678
            });
            assert_eq!(ret, 0x1234_5678);
        }
        assert_eq!(
            r607bl_5668e0(|| 0x1000_0001, || panic!("not called")),
            0x1000_0001
        );
        assert_eq!(r607bl_5668e0(|| 0, || 0x1000_0002), 0x1000_0002);
        assert_eq!(
            r607bl_5668fc(None, R607BL_5668FC_CALLS[0][1], |_, _| panic!(
                "must not call"
            )),
            0
        );
    }

    #[test]
    fn r607bl_566a8c_copy_matches_dump_path_chain() {
        assert_eq!(R607BL_566A8C_DRIVERS, b"drivers\\\0");
        assert_eq!(R607BL_566A8C_VULKAN, b"vulkan\0");
        assert_eq!(R607BL_566A8C_INI, b"\\thrash.ini\0");
        assert_eq!(R607BL_566A8C_SINGLE_PROC, b"SingleProcAffinity\0");
        let mut dst = [0u8; 32];
        let r1 = r607bl_566a8c(0x104, R607BL_566A8C_DRIVERS, &mut dst);
        assert_eq!(
            r1,
            R607blCopyResult {
                src_cursor: 8,
                dst_cursor: 8,
                remaining: 0xFC
            }
        );
        let r2 = r607bl_566a8c_from(0xFC, R607BL_566A8C_VULKAN, &mut dst, r1.dst_cursor);
        assert_eq!(
            r2,
            R607blCopyResult {
                src_cursor: 6,
                dst_cursor: 14,
                remaining: 0xF6
            }
        );
        let r3 = r607bl_566a8c_from(0xF6, R607BL_566A8C_INI, &mut dst, r2.dst_cursor);
        assert_eq!(
            r3,
            R607blCopyResult {
                src_cursor: 11,
                dst_cursor: 25,
                remaining: 0xEB
            }
        );
        assert_eq!(&dst[..26], b"drivers\\vulkan\\thrash.ini\0");
        assert_eq!(dst[26], 0);

        // count=5 from "SingleProcAffinity" reaches no NUL: 5 bytes, ECX=0.
        let mut trunc = [0xAAu8; 8];
        let rt = r607bl_566a8c(5, R607BL_566A8C_SINGLE_PROC, &mut trunc);
        assert_eq!(
            rt,
            R607blCopyResult {
                src_cursor: 5,
                dst_cursor: 5,
                remaining: 0
            }
        );
        assert_eq!(&trunc[..5], b"Singl");
        assert_eq!(&trunc[5..], &[0xAA, 0xAA, 0xAA]);

        // count=0 copies nothing.
        let mut untouched = *b"ABCDEFGH";
        let rz = r607bl_566a8c(0, R607BL_566A8C_SINGLE_PROC, &mut untouched);
        assert_eq!(
            rz,
            R607blCopyResult {
                src_cursor: 0,
                dst_cursor: 0,
                remaining: 0
            }
        );
        assert_eq!(&untouched, b"ABCDEFGH");

        // NUL copied before the count: remaining = count - non-NUL bytes.
        let mut d10 = [0u8; 16];
        let rn = r607bl_566a8c(10, R607BL_566A8C_DRIVERS, &mut d10);
        assert_eq!(
            rn,
            R607blCopyResult {
                src_cursor: 8,
                dst_cursor: 8,
                remaining: 2
            }
        );
        assert_eq!(&d10[..8], b"drivers\\");
        assert_eq!(d10[8], 0);
    }

    #[test]
    fn r607bl_552010_dispatches_dump_queue_callback() {
        assert_eq!(R607BL_552010_CALLBACK_OFF_5C4454, 0x0055_1FF0);
        for d in 0..7 {
            let head = R607BL_552010_QUEUE_HEAD[d];
            let tail = R607BL_552010_QUEUE_TAIL[d];
            let entry = R607BL_552010_QUEUE_ENTRY[d];
            let expected = r607bl_551ff0_from_queue(head, tail, entry).unwrap();
            assert_eq!(expected, R607BL_552010_ORACLE_RET[d]);
            assert_eq!(
                r607bl_552010(true, || expected),
                R607BL_552010_ORACLE_RET[d]
            );
        }
        assert_eq!(R607BL_552010_QUEUE_HEAD, [18, 18, 18, 18, 18, 8, 23]);
        assert_eq!(R607BL_552010_QUEUE_TAIL, [19, 18, 18, 19, 19, 8, 23]);
        assert_eq!(R607BL_552010_ORACLE_RET, [0x8800, 0, 0, 0x77, 0x77, 0, 0]);
        assert_eq!(
            r607bl_552010(false, || panic!("null callback must return 0")),
            0
        );
        assert_eq!(r607bl_551ff0_from_queue(18, 18, 0), Some(0));
        assert_eq!(r607bl_551ff0_from_queue(18, 19, 0x8800_0000), Some(0x8800));
    }

    fn chain_next(chain: &[u32]) -> impl Fn(u32) -> u32 + Copy + '_ {
        move |node| {
            let pos = chain
                .iter()
                .position(|&x| x == node)
                .expect("dump node must be in the recorded chain");
            chain.get(pos + 1).copied().unwrap_or(0)
        }
    }

    #[test]
    fn r607bl_56ddb0_walks_dump_chain_indices() {
        for d in 0..7 {
            let root40 = R602AG_ROOTS[d].iter().find(|r| r.count == 40).unwrap();
            let chain40 = &R602AG_CHAIN40[d];
            assert_eq!(root40.head, chain40[0]);
            let next40 = chain_next(chain40);
            for k in 0..40u32 {
                assert_eq!(
                    r607bl_56ddb0(chain40[0], k as i32, next40),
                    chain40[k as usize]
                );
            }
            assert_eq!(r607bl_56ddb0(chain40[0], 40, next40), 0);
            assert_eq!(r607bl_56ddb0(chain40[0], 41, next40), 0);
            assert_eq!(r607bl_56ddb0(chain40[0], -1, next40), 0);
            assert_eq!(r607bl_56ddb0(chain40[0], -2, next40), 0);

            let chain85 = R602AG_CHAIN85[d];
            let root85 = R602AG_ROOTS[d].iter().find(|r| r.count == 85).unwrap();
            assert_eq!(root85.head, chain85[0]);
            assert!(chain85.len() < root85.count as usize);
            let next85 = chain_next(chain85);
            for k in 0..chain85.len() as u32 {
                assert_eq!(
                    r607bl_56ddb0(chain85[0], k as i32, next85),
                    chain85[k as usize]
                );
            }
            assert_eq!(r607bl_56ddb0(chain85[0], chain85.len() as i32, next85), 0);
        }
        assert_eq!(r607bl_56ddb0(0, 0, |_| 0), 0);
        assert_eq!(r607bl_56ddb0(0, -1, |_| panic!("empty list")), 0);
    }

    #[test]
    fn r607bl_576c00_phase_wrap_matches_dump_inputs() {
        for (a1, a2, want) in R607BL_576C00_DUMP_CASES {
            assert_eq!(r607bl_576c00(a1, a2), want, "a1={a1:#x} a2={a2:#x}");
        }
        for (a1, a2, want) in R607BL_576C00_BOUNDARY {
            assert_eq!(r607bl_576c00(a1, a2), want, "a1={a1:#x} a2={a2:#x}");
        }
        for a1 in [0u32, 0x7f, 0x80, 0x81, 0x12, 0x1234_5678, 0xffff_ffff] {
            for a2 in 0..=255u32 {
                let got = r607bl_576c00(a1, a2);
                let base = a1 & 0xFFFF_FF80;
                let mut want = base | a2;
                if want < a1 {
                    want = want.wrapping_add(0x80);
                }
                assert_eq!(got, want);
                assert_eq!(got & 0x7f, a2 & 0x7f);
            }
        }
    }

    #[test]
    fn r607bl_503ef0_returns_dump_gettickcount_values() {
        for d in 0..7 {
            let formula = ((u64::from(R607BL_503EF0_KUSER_TICK[d])
                * u64::from(R607BL_503EF0_KUSER_INCREMENT))
                >> 24) as u32;
            assert_eq!(formula, R607BL_503EF0_ORACLE_RETURNS[d]);
            assert_eq!(
                R607BL_503EF0_ORACLE_RETURNS[d].wrapping_sub(R607BL_503EF0_STORED_7C4BF0[d]),
                R607BL_503EF0_DELTA_MS[d]
            );
            assert!(R607BL_503EF0_ORACLE_RETURNS[d] > R607BL_503EF0_STORED_7C4BF0[d]);
            assert_eq!(
                r607bl_503ef0(|| R607BL_503EF0_ORACLE_RETURNS[d]),
                R607BL_503EF0_ORACLE_RETURNS[d]
            );
            assert!(R607BL_503EF0_TARGET[d] != 0);
        }
        assert_eq!(R607BL_503EF0_KUSER_INCREMENT, 0x0FA0_0000);
        assert_eq!(r607bl_503ef0(|| 0), 0);
        assert_eq!(r607bl_503ef0(|| 0xFFFF_FFFF), 0xFFFF_FFFF);
    }
}
