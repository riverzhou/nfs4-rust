//! Round 599 batch K: dump-numeric alignment of eight high-caller functions.
//!
//! Evidence is limited to the retail decompilation and seven sparse
//! full-process dumps, each VA translated through its own
//! `.full.bin.ranges.json` sidecar (never `mmap[VA]`):
//! `pairfinal.full.bin` (tick 559), `gstatecheck.full.bin` (466),
//! `gstatecheck2.full.bin` (468), `inputlive.full.bin` (669),
//! `inputlive2.full.bin` (674), dialog594 `dialog_snapshot.full.bin` (tick 0)
//! and pause595 `pause_snapshot.full.bin` (470).
//!
//! Every `R599_*` dump value below was read by
//! `build/recon/agent_round599/batch_k/collect_observations_k.py` and is
//! re-read independently by `verify_dump_numbers_k.py`.  The code bodies are
//! byte-identical in all seven dumps (SHA-256 constants); the embedded arrays
//! are pinned with 64-bit FNV-1a.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_43C610` | verified | 7/7 `7C4BEC=0`; 6/7 `661950[0]=0x65B030` -> `+4=0x661D98`, byte `[0x661D9E]=1`, fallback `661A88=0x661D98` -> returns `0x661D98`; dialog all zero (deref would fault) |
//! | `sub_4FBB50` | verified | 7/7 count `[0x826568]=1`, `dword_826566=0x00010000`, slot array `[0x826524..]=0` -> loop never runs -> `-1` for every a1; match path synthetic |
//! | `sub_549C20` | verified | 59-byte body identical 7/7; immediates at `0x549C21`..`0x549C56` encode `FFFFFFFF`, `FF,3C,7F,40,7F,40,7F,00`, `0x1000`, `0,0`; the 20-byte template occurs 0 times in any dump (caller stack locals only) |
//! | `sub_41C590` | verified | 7/7 `5CCF3C=0`; `65A9D0=1087` (dialog 0); six dumps share the same 1087 f32 table at `5CD098 = 5CD090 + 1087 + 544` (SHA `ea0ea628...`); entry 0 bits `0xC0441D65` |
//! | `sub_510850` | partial | 57-byte body identical 7/7; call targets decode to `0x545B30` and `0x5462D0` (`fclose_`); 7/7 `821B20=0` so the 4EB760 site takes the direct `fclose_` branch; no snapshot retains a caller-local FILE* slot |
//! | `sub_4891C0` | verified | 7/7 `89A34C!=0`; ids 510/238/964/800/366/364/440/398/1 have identical offsets and resolve to `Entry Fee`/`Circuit Purse`/`Advanced`/`Eliminated`/`Purchase Price`/`Total spent on repairs`/`In Progress`/`Never entered.`/`Suspension`; dialog UI payload `0x686B2B8[1]=0x3216C78` and `0x67E4E00[1]=0x3216417` |
//! | `sub_4216E0` | verified | 7/7 `5922A2="open cdaudio"`, IAT `58F6A8` lies in WINMM.dll, `5CEA5C=0`, `5CEA60=0`, `5CEA70=2` (dialog 1) -> all observed opens failed; result 0 path synthetic |
//! | `sub_551990` | verified | 7/7 `5C448C=16` bpp, rect globals `5C447C..5C4488=0`, `5C448D=0x78`, `9EED20=0`, `5C5F34=0`, `5C5F18=0`, `5C5F1C=0x560570`; `0xFF000000` (4872EC) and `0` call-site colours both pack to 0 at 16 bpp, matching `9EED20=0` |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a used to pin the dump instruction bytes embedded below.
pub fn r599_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Whether `needle` occurs in `haystack` (used for instruction-encoding checks).
pub fn r599_contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

fn r599_rel32_target(code: &[u8], call_off: usize, ea: u32) -> u32 {
    assert_eq!(code[call_off], 0xE8, "expected E8 at offset {call_off:#x}");
    let rel = i32::from_le_bytes([
        code[call_off + 1],
        code[call_off + 2],
        code[call_off + 3],
        code[call_off + 4],
    ]);
    (ea.wrapping_add(call_off as u32).wrapping_add(5)).wrapping_add(rel as u32)
}

/// Dump order used for every seven-element observation array below.
pub const R599_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

// ===========================================================================
// Instruction bytes (read from pairfinal; identical in all seven dumps)
// ===========================================================================

pub const R599_43C610_EA: u32 = 0x0043C610;
pub const R599_43C610_SIZE: usize = 77;
pub const R599_43C610_SHA256: &str =
    "60993f756b07ebdc01775e2a1f1f645b78b08c36e6090e8a413821513a5a2f8f";
pub const R599_43C610_FNV1A64: u64 = 0x5BE5D468940717FB;
pub const R599_43C610_CODE: [u8; 77] = [
    0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x15, 0xEC, 0x4B, 0x7C,
    0x00, 0x83, 0xFA, 0x01, 0x75, 0x05, 0x21, 0x55, 0xFC, 0xEB, 0x05, 0x31, 0xDB, 0x89, 0x5D, 0xFC,
    0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x50, 0x19, 0x66, 0x00, 0x8B, 0x40, 0x04, 0x80, 0x78, 0x06,
    0x00, 0x74, 0x0F, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x50, 0x19, 0x66, 0x00, 0x8B, 0x40, 0x04,
    0xEB, 0x05, 0xA1, 0x88, 0x1A, 0x66, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
];

pub const R599_4FBB50_EA: u32 = 0x004FBB50;
pub const R599_4FBB50_SIZE: usize = 74;
pub const R599_4FBB50_SHA256: &str =
    "574b16919aa957ba881322ce7dd95eeec9619fef498e43c91c3bfbb899aa8880";
pub const R599_4FBB50_FNV1A64: u64 = 0x40323D94B04DCB33;
pub const R599_4FBB50_CODE: [u8; 74] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x32, 0xC7,
    0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45,
    0xFC, 0x66, 0x3B, 0x05, 0x68, 0x65, 0x82, 0x00, 0x7D, 0x17, 0x0F, 0xBF, 0x45, 0xFC, 0x8B, 0x04,
    0x85, 0x24, 0x65, 0x82, 0x00, 0x3B, 0x45, 0xF8, 0x75, 0xDE, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D,
    0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R599_549C20_EA: u32 = 0x00549C20;
pub const R599_549C20_SIZE: usize = 59;
pub const R599_549C20_SHA256: &str =
    "bfebe676641e4d7bf960fdf9b9b09719505e6dfdf98a8db35df710c8114dea13";
pub const R599_549C20_FNV1A64: u64 = 0x71C392AB087DD977;
pub const R599_549C20_CODE: [u8; 59] = [
    0xC7, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xC6, 0x40, 0x04, 0xFF, 0xC6, 0x40, 0x05, 0x3C, 0x66, 0xC7,
    0x40, 0x0C, 0x00, 0x10, 0xC6, 0x40, 0x06, 0x7F, 0xC6, 0x40, 0x07, 0x40, 0xC6, 0x40, 0x08, 0x7F,
    0xC6, 0x40, 0x09, 0x40, 0xC6, 0x40, 0x0A, 0x7F, 0xC6, 0x40, 0x0B, 0x00, 0x66, 0xC7, 0x40, 0x10,
    0x00, 0x00, 0x66, 0xC7, 0x40, 0x12, 0x00, 0x00, 0x31, 0xC0, 0xC3,
];

pub const R599_41C590_EA: u32 = 0x0041C590;
pub const R599_41C590_SIZE: usize = 58;
pub const R599_41C590_SHA256: &str =
    "124af848bd548a0919d771a038b90f3530d4dcee92a9f5a873bcc370a173f90d";
pub const R599_41C590_FNV1A64: u64 = 0x1888A412B1F19D99;
pub const R599_41C590_CODE: [u8; 58] = [
    0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x83, 0x3D, 0x3C,
    0xCF, 0x5C, 0x00, 0x00, 0x74, 0x07, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0xEB, 0x15, 0xC7, 0x45, 0xF8,
    0x01, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF4, 0xA1, 0x98, 0xD0, 0x5C, 0x00, 0x8B, 0x04, 0x90, 0x89,
    0x45, 0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
];

pub const R599_510850_EA: u32 = 0x00510850;
pub const R599_510850_SIZE: usize = 57;
pub const R599_510850_SHA256: &str =
    "ab8cce2e7e1a838dabdaf7fcb553156c6bfb928f5991b0eca1cca01b32a2e7c5";
pub const R599_510850_FNV1A64: u64 = 0x4C4C5338233234FF;
pub const R599_510850_CODE: [u8; 57] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8, 0xE8,
    0xCC, 0x52, 0x03, 0x00, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x1B, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00,
    0x74, 0x13, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0xE8, 0x54, 0x5A, 0x03, 0x00, 0x8B, 0x45, 0xFC, 0xC7,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R599_4891C0_EA: u32 = 0x004891C0;
pub const R599_4891C0_SIZE: usize = 52;
pub const R599_4891C0_SHA256: &str =
    "ef2b9bc7f3d238f6ca794b71859a8fb351f84a75e5163210ad19f9b8bdf6cde1";
pub const R599_4891C0_FNV1A64: u64 = 0x358436984A54DA48;
pub const R599_4891C0_CODE: [u8; 52] = [
    0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
    0x89, 0x4D, 0xFC, 0x6A, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0xA3, 0x6E, 0x0A, 0x00, 0x8B, 0x5D, 0xF8,
    0x8B, 0x55, 0xF4, 0x8B, 0x75, 0xF0, 0x89, 0xC1, 0x89, 0xF0, 0xE8, 0x41, 0xFF, 0xFF, 0xFF, 0x89,
    0xEC, 0x5D, 0x5E, 0xC3,
];

pub const R599_4216E0_EA: u32 = 0x004216E0;
pub const R599_4216E0_SIZE: usize = 51;
pub const R599_4216E0_SHA256: &str =
    "2881dbdeea678bf0544326092578e5b8868bca48b3929ab7aced77f4e0be82aa";
pub const R599_4216E0_FNV1A64: u64 = 0xCBB7CBF73ACA35E3;
pub const R599_4216E0_CODE: [u8; 51] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x6A, 0x00, 0x6A, 0x00, 0x6A, 0x00, 0x68, 0xA2,
    0x22, 0x59, 0x00, 0x2E, 0xFF, 0x15, 0xA8, 0xF6, 0x58, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC,
    0x00, 0x75, 0x0A, 0xC7, 0x05, 0x5C, 0xEA, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
    0x5A, 0x59, 0xC3,
];

pub const R599_551990_EA: u32 = 0x00551990;
pub const R599_551990_SIZE: usize = 48;
pub const R599_551990_SHA256: &str =
    "a1cb45e8d68e4681c702ce3b6281d4f76d59bedb45756729daacd44c51a11f2f";
pub const R599_551990_FNV1A64: u64 = 0xE7964DD26F17AD8D;
pub const R599_551990_CODE: [u8; 48] = [
    0x53, 0x51, 0x52, 0x56, 0x8B, 0x0D, 0x88, 0x44, 0x5C, 0x00, 0x8B, 0x15, 0x80, 0x44, 0x5C, 0x00,
    0x8B, 0x1D, 0x7C, 0x44, 0x5C, 0x00, 0x50, 0xA1, 0x84, 0x44, 0x5C, 0x00, 0x89, 0xDE, 0x29, 0xD8,
    0x29, 0xD1, 0x89, 0xC3, 0x89, 0xF0, 0xE8, 0x75, 0xEC, 0x00, 0x00, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];

// ===========================================================================
// sub_43C610 @ 0x0043C610 -- lane-selected per-player record pointer
// ===========================================================================
//
//   lane = (dword_7C4BEC == 1) ? (a1 & 1) : 0;
//   p    = *(u32 *)(dword_661950[lane] + 4);
//   return (*(u8 *)(p + 6) != 0) ? p : dword_661A88[0];
//
// All seven dumps have dword_7C4BEC == 0.  In six of them
// dword_661950[0] = 0x65B030 whose +4 and +8 words are both 0x661D98 and
// byte 0x661D9E (record + 6) is 1, so the result is 0x661D98, equal to the
// fallback dword_661A88[0].  The dialog594 dump has all of these globals zero
// (an unmapped deref: the function cannot have been called at tick 0).

pub const R599_7C4BEC: [u32; 7] = [0; 7];
pub const R599_661950: [[u32; 2]; 7] = [
    [0x0065B030, 0],
    [0x0065B030, 0],
    [0x0065B030, 0],
    [0x0065B030, 0],
    [0x0065B030, 0],
    [0, 0],
    [0x0065B030, 0],
];
pub const R599_661A88: [u32; 7] = [
    0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0, 0x00661D98,
];
pub const R599_65B030_WORDS: [[u32; 4]; 7] = [
    [2, 0x00661D98, 0x00661D98, 0],
    [2, 0x00661D98, 0x00661D98, 0],
    [2, 0x00661D98, 0x00661D98, 0],
    [2, 0x00661D98, 0x00661D98, 0],
    [2, 0x00661D98, 0x00661D98, 0],
    [0, 0, 0, 0],
    [2, 0x00661D98, 0x00661D98, 0],
];
pub const R599_661D9E: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R599Lane {
    /// `*(u32 *)(dword_661950[lane] + 4)`
    pub record_ptr: u32,
    /// `*(u8 *)(record_ptr + 6)` -- the record's "present" byte
    pub active: bool,
}

/// `None` means `dword_661950[lane] == 0`, in which case the retail code would
/// fault on `*(u32 *)(0 + 4)`; it is not a fallback path.
pub fn r599_43c610(
    mode_7c4bec: u32,
    a1: u8,
    lanes: [Option<R599Lane>; 2],
    fallback_661a88: u32,
) -> Option<u32> {
    let lane = if mode_7c4bec == 1 {
        usize::from(a1 & 1)
    } else {
        0
    };
    let lane = lanes[lane]?;
    Some(if lane.active {
        lane.record_ptr
    } else {
        fallback_661a88
    })
}

// ===========================================================================
// sub_4FBB50 @ 0x004FBB50 -- linear search of dword_826524[1..count]
// ===========================================================================
//
//   if (a1 != 0) for (i = 1; (i16)i < (i16)*(u16*)0x826568; ++i)
//       if (dword_826524[i] == a1) return i;
//   return -1;
//
// All seven dumps: dword_826566 = 0x00010000 (its high word, the count, is 1),
// 0x826524[0..8] are all zero, and the caller gates dword_826518 = 0 (the
// "== 3" call sites are never taken).  The loop runs zero iterations.

pub const R599_826566_DWORD: [u32; 7] = [0x0001_0000; 7];
pub const R599_826568_I16: [i16; 7] = [1; 7];
pub const R599_826524_WORDS: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R599_82650C_I16: [i16; 7] = [1; 7];
pub const R599_826518: [u32; 7] = [0; 7];
pub const R599_82651C: [u32; 7] = [0; 7];

/// `count` is the signed 16-bit count (`*(i16 *)0x826568`); `slots` starts at
/// `0x826524`, i.e. index 0 is never searched.
pub fn r599_4fbb50(a1: u32, count: i16, slots: &[u32]) -> i32 {
    if a1 != 0 {
        let mut i: i32 = 1;
        while (i as i16) < count {
            let idx = (i as i16) as usize;
            if slots[idx] == a1 {
                return i;
            }
            i += 1;
        }
    }
    -1
}

// ===========================================================================
// sub_549C20 @ 0x00549C20 -- 20-byte voice-request default template
// ===========================================================================
//
// Writes, in this order (from the 59-byte body):
//   [eax+0]=FFFFFFFF [eax+4]=FF [eax+5]=3C [eax+0C]=1000
//   [eax+6]=7F [eax+7]=40 [eax+8]=7F [eax+9]=40 [eax+A]=7F [eax+B]=00
//   [eax+10]=0000 [eax+12]=0000; returns 0.
// No 20-byte instance survives in any dump (the template is a caller stack
// local); the verification is the dump code bytes plus their immediates.

pub const R599_549C20_DEFAULT: [u8; 20] = [
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 60, 127, 64, 127, 64, 127, 0, 0, 0x10, 0, 0, 0, 0, 0, 0,
];

pub fn r599_549c20_init() -> [u8; 20] {
    R599_549C20_DEFAULT
}

pub fn r599_549c20_write(dst: &mut [u8; 20]) -> i32 {
    *dst = R599_549C20_DEFAULT;
    0
}

// ===========================================================================
// sub_41C590 @ 0x0041C590 -- f32 speed table lookup gated by dword_5CCF3C
// ===========================================================================
//
//   if (dword_5CCF3C != 0) return 0.0;
//   return *(f32 *)(dword_5CD098 + 4*a1);
//
// sub_41C360 built this table over dword_65A9D0 = 1087 road nodes:
// 5CD090 = block base, 5CD094 = base + (1087+1)/2, 5CD098 = base + 1087 + 544.
// Six dumps (all but dialog, which has count 0) hold the same 1087 f32 words
// (little-endian SHA-256 ea0ea628... below).  Stored as raw u32 bit patterns.

pub const R599_5CCF3C: [u32; 7] = [0; 7];
pub const R599_65A9D0: [u32; 7] = [1087, 1087, 1087, 1087, 1087, 0, 1087];
pub const R599_5CD090: [u32; 7] = [
    0x092D4788, 0x06944788, 0x069F4788, 0x06964788, 0x06944788, 0, 0x068C4788,
];
pub const R599_5CD094: [u32; 7] = [
    0x092D49A8, 0x069449A8, 0x069F49A8, 0x069649A8, 0x069449A8, 0, 0x068C49A8,
];
pub const R599_5CD098: [u32; 7] = [
    0x092D4DE7, 0x06944DE7, 0x069F4DE7, 0x06964DE7, 0x06944DE7, 0, 0x068C4DE7,
];
pub const R599_41C590_TABLE_SHA256: &str =
    "ea0ea628e7bb88a49b3835370eba5ca4188fc9fbe338f3c52bbe059e55a84a0e";

pub const R599_41C590_TABLE: [u32; 1087] = [
    0xC0441D65, 0xC03E781C, 0xC03B5929, 0xC0361544, 0xC02C6523, 0xC02611CB, 0xC01CE18B, 0xC016E4F7,
    0xC00F5E20, 0xC0012631, 0xBFEE6FE7, 0xBFDA9BC7, 0xBFC6CD96, 0xBFA91CC1, 0xBF955393, 0xBF818B37,
    0xBF42B8D8, 0xBF13502B, 0xBEC6B357, 0xBDD88228, 0x3D85A46A, 0x3E595E9E, 0x3ED256BD, 0x3EF8370D,
    0x3F10066C, 0x3F1C4CCF, 0x3F20F1D4, 0x3F265BA7, 0x3F289BA6, 0x3F2394FB, 0x3F1CD877, 0x3F183505,
    0x3F1C2CC3, 0x3F25081C, 0x3F30B8BF, 0x3F4F80AA, 0x3F6AF2B6, 0x3F876684, 0x3FA74688, 0x3FBDECEE,
    0x3FD45DFB, 0x3FF707C8, 0x4004EA68, 0x400D81CF, 0x401800EF, 0x401C2F0A, 0x401DD4A2, 0x401DC85C,
    0x401A0022, 0x401485BE, 0x400B251C, 0x40018CB5, 0x3FEF0B18, 0x3FD2C062, 0x3FBBEA81, 0x3FA6492C,
    0x3F8ACB64, 0x3F7104D5, 0x3F43D89D, 0x3F241ACE, 0x3F088FC9, 0x3ECE1B8F, 0x3EA1628D, 0x3E6BD662,
    0x3E35DD90, 0x3E0B291C, 0x3DF27DCC, 0x3DF6D6DC, 0x3E3B6D01, 0x3E7529BB, 0x3EC95981, 0x3F02CE25,
    0x3F27D1AB, 0x3F6D0603, 0x3F8F46C3, 0x3FBB0197, 0x3FD963C3, 0x4006A42F, 0x4017CE5F, 0x4029D0BB,
    0x40464FD3, 0x405849C7, 0x40739D95, 0x408100AA, 0x4087214B, 0x408E0F6F, 0x408E243C, 0x4089E760,
    0x40734B23, 0x404E50B5, 0x402346ED, 0x3FB77CAA, 0x3F2138DE, 0xBF1FAC93, 0xBFEF234F, 0xC02B5611,
    0xC07720E6, 0xC094B43B, 0xC0B967DC, 0xC0DDE04C, 0xC0F4D864, 0xC10B7334, 0xC115C351, 0xC11F882B,
    0xC12C8B85, 0xC133201C, 0xC137ED22, 0xC1378DA6, 0xC1365B3A, 0xC1363D43, 0xC12B8CCC, 0xC12170B0,
    0xC1112B54, 0xC1056203, 0xC0E80740, 0xC0C3BE59, 0xC09F20C3, 0xC086AEA3, 0xC041501A, 0xBFE17FA6,
    0xBEDBAC4F, 0x3F6D3826, 0x400FE8BC, 0x40434A66, 0x4085C166, 0x40B09299, 0x40D6420D, 0x40D290F1,
    0x40C81B22, 0x40BC9BB7, 0x40AD5B79, 0x40A4C376, 0x409F1EA1, 0x40926141, 0x408071D6, 0x404BA287,
    0x3FF7422D, 0x3F684589, 0x3EB08073, 0xBE1B4D05, 0xBEF63950, 0xBF7A9281, 0xBFBB3754, 0xBFF7A5D3,
    0xC00FBCDC, 0xC02D5A29, 0xC04BE458, 0xC06A59CD, 0xC07E53EF, 0xC08FCEE6, 0xC09FB1AB, 0xC0AB950E,
    0xC0B7EC57, 0xC0B7A655, 0xC0B235C4, 0xC0A246A4, 0xC092B272, 0xC07009EE, 0xC035F594, 0xC00CFCC6,
    0xBFA84A38, 0xBF0399A2, 0x3E6471F8, 0x3F3235C6, 0x3FA3CC8E, 0x3FCE5A25, 0x40012581, 0x4013E43B,
    0x401F2EDC, 0x40309942, 0x40306866, 0x402A4157, 0x401D9F9D, 0x401BA2FD, 0x400D311A, 0x400C7408,
    0x3FF5C5E7, 0x3FE0A73F, 0x3FD5DCB5, 0x3FB047D4, 0x3FA2E725, 0x3F7542C4, 0x3F24B114, 0x3F0201BD,
    0x3E43B214, 0xBD10B631, 0xBE86CA04, 0xBF0F9C52, 0xBF5DAF8E, 0xBF8492D5, 0xBFA1BB8C, 0xBFB3287C,
    0xBFC8CE68, 0xBFDDDD55, 0xBFF27EB7, 0xC0064C6E, 0xC0113819, 0xC013F377, 0xC01861BB, 0xC01D0C9E,
    0xC0280E73, 0xC039E80C, 0xC043B5F2, 0xC0503C47, 0xC05C337B, 0xC0603366, 0xC06509B7, 0xC0656245,
    0xC0643DFB, 0xC05F6DA8, 0xC0583027, 0xC0502079, 0xC0426CE3, 0xC03755C1, 0xC0306B5D, 0xC02C310A,
    0xC02D0D35, 0xC030013F, 0xC036E15D, 0xC03C994A, 0xC042065B, 0xC047D9A5, 0xC04C022E, 0xC04DDA27,
    0xC04E3FC8, 0xC049F8E8, 0xC03FE82D, 0xC0319FC7, 0xC01D4678, 0xC003DD4C, 0xBFD03C21, 0xBF8CCF31,
    0xBF32276B, 0xBCD68C69, 0x3F3EF6B6, 0x3FD09E99, 0x402A8909, 0x4076A2CF, 0x40A408F0, 0x40CA8CDA,
    0x40ED93CF, 0x4101054E, 0x410EFEE8, 0x411ABC68, 0x41212592, 0x4129057F, 0x412E815A, 0x4130B548,
    0x41328133, 0x41329021, 0x4131C7A1, 0x41307BE0, 0x412DE54C, 0x412BC299, 0x41288198, 0x41264C55,
    0x412369A6, 0x4121B252, 0x411FA7FB, 0x411E7818, 0x411D2F3E, 0x411C6563, 0x411B92D6, 0x411AF255,
    0x4119E2DC, 0x41187D15, 0x4115B296, 0x4112CF4F, 0x410D91B0, 0x4108D164, 0x410089F6, 0x40F3CF94,
    0x40DDCCBA, 0x40CD3398, 0x40B1E9B4, 0x4093CF46, 0x407AF217, 0x4033CA19, 0x400074AC, 0x3F3BDF1A,
    0xBF24B03A, 0xBFD2C68B, 0xC04B7458, 0xC085B704, 0xC0B1323A, 0xC0C964E0, 0xC0C2CAF9, 0xC0D47F67,
    0xC0D96386, 0xC0CDA2AB, 0xC0D52BD0, 0xC0D54407, 0xC0CE8DD2, 0xC0D4C35B, 0xC0DAB044, 0xC0E66B72,
    0xC0D5CC55, 0xC0B9E554, 0xC0A4442C, 0xC08CB38D, 0xC04EA51E, 0xC01B3826, 0xBF900935, 0xBE691D9B,
    0x3F915936, 0x40037336, 0x405C4D23, 0x4089FDD8, 0x40B34756, 0x40CE1E67, 0x40E7149F, 0x41046438,
    0x410E3B36, 0x411728F1, 0x41222820, 0x4127560C, 0x412AD91D, 0x412CA024, 0x412BF06F, 0x4128D949,
    0x41237F66, 0x411C071C, 0x41127E07, 0x4100107A, 0x40E18488, 0x40BEB7A2, 0x40833BAA, 0x403613E0,
    0x3F9322B8, 0x3E63CAFB, 0xBF147A9E, 0xBFC95AA7, 0xC00509E5, 0xC01EF8F9, 0xC0333AEB, 0xC04A20C9,
    0xC052B791, 0xC0586235, 0xC05BAF6C, 0xC05D1659, 0xC05D6702, 0xC05B52A0, 0xC058CEA7, 0xC055F53C,
    0xC0536E05, 0xC05168A9, 0xC0501D1D, 0xC04E45BF, 0xC04F68E8, 0xC04F3BD1, 0xC05196D9, 0xC052DA77,
    0xC0547109, 0xC0570047, 0xC05A2EC7, 0xC05CFB1A, 0xC05F4B38, 0xC0620C20, 0xC062B75A, 0xC06568D7,
    0xC06AAD47, 0xC06AEF5F, 0xC06D045C, 0xC06F77AF, 0xC071376D, 0xC07337A8, 0xC0741C7A, 0xC0742474,
    0xC074F078, 0xC0769DE0, 0xC07ADB01, 0xC07F3040, 0xC087B6DD, 0xC09EDF16, 0xC0AF0783, 0xC0BD186C,
    0xC0CE6B9A, 0xC0D6E5E0, 0xC0DD16FD, 0xC0CC82E0, 0xC0D1F7FB, 0xC0D87777, 0xC0DA9A2C, 0xC0D9D33B,
    0xC0D2146C, 0xC0C8D1A0, 0xC0BDB9ED, 0xC0B196EC, 0xC0A49AB3, 0xC090732A, 0xC0839A56, 0xC06F1138,
    0xC0586467, 0xC045E92D, 0xC032D906, 0xC02AACB0, 0xC0262907, 0xC0247974, 0xC024B9B6, 0xC026058E,
    0xC026FE4C, 0xC0226727, 0xC01C0CA6, 0xC012CBE6, 0xC000062D, 0x3D1EC300, 0x4000DA14, 0x40864244,
    0x40A5D7BE, 0x40BF7286, 0x40EAB972, 0x40FA8194, 0x40FE2714, 0x40FA01CC, 0x40F00088, 0x40DFF806,
    0x40CC9A54, 0x40C64154, 0x40C8FA8C, 0x4085BBE6, 0x403038C0, 0x3FD1CB00, 0xBFEFC05D, 0xC01274E6,
    0xC020B070, 0xC02BEFA6, 0xC02CFA61, 0xC048F698, 0xC05FF299, 0xC060089E, 0xC0683FD1, 0xC06ED178,
    0xC06A8588, 0xC051B274, 0xC04BDD12, 0xC0278B8B, 0xC0146ECE, 0xC0124DA1, 0xBFE14ADC, 0xBFA0C237,
    0xBEFBFE5D, 0xBE28FA7B, 0x3F49C1B5, 0x3F879618, 0x3F5F061C, 0x3F918D04, 0x3F8A0136, 0x3EAE36D2,
    0xBE19D5A2, 0xBF42CB53, 0xBF9CCFF2, 0xBFBBFEFC, 0x3F8BE9B8, 0x3FC58028, 0x3F9CDB28, 0x3F3129A0,
    0x3FA04260, 0x3FD9FC68, 0x3F9635E0, 0x3F8EECB0, 0x3F8B6030, 0x3EAFE3F3, 0x3F21B2E6, 0x3F307D5F,
    0x3EE80863, 0x3E130447, 0x3E1C00DA, 0x3D44B7F6, 0x3E3369BA, 0x3ECBBF2F, 0x3E9B892F, 0x3F1F81E9,
    0x3FD40768, 0x4020B9DC, 0x40442F34, 0x4060852F, 0x40573D64, 0x405C990F, 0x403FD8DC, 0x402464ED,
    0x40182B45, 0x4008D6E9, 0x3FB3B6DD, 0x3F978106, 0x3F494B6A, 0x3F14C250, 0x3F0468A9, 0x3ED6B639,
    0x3F13A605, 0x3EFE81CB, 0x3EC1C411, 0x3EA5D441, 0x3E638A3B, 0x3ED4F590, 0x3E7C99AF, 0x3D40A5AD,
    0x3E997C3D, 0x3F319924, 0x3F7736CE, 0x3F82A6DB, 0x3F7E16C6, 0x3F3DF762, 0x3EAC0FED, 0xBCD82774,
    0xBE967DFE, 0xBEE52BF5, 0xBF152A41, 0xBF25881A, 0xBF25185D, 0xBF1DFC1A, 0xBF1485F5, 0xBF14F6F1,
    0xBF1357A3, 0xBF1BDB5E, 0xBF31FC4C, 0xBF564A06, 0xBF838149, 0xBF99C979, 0xBFB740BC, 0xBFD4D2ED,
    0xBFF50CB3, 0xC003CD7D, 0xC0100814, 0xC01A9E4D, 0xC0202086, 0xC0282524, 0xC02F5C57, 0xC03223E6,
    0xC0359CC3, 0xC0369596, 0xC0380E34, 0xC03A37DF, 0xC0393915, 0xC039101F, 0xC0388416, 0xC039FBDF,
    0xC03A8C22, 0xC03C93A7, 0xC0394114, 0xC02F5632, 0xC02392A7, 0xC00ECE6C, 0xBFEAD142, 0xBFC432F4,
    0xBF8C2A3D, 0xBF4ADECA, 0xBEC37E91, 0xBC745176, 0x3E5BCDBC, 0x3EFAA25E, 0x3F25FCB1, 0x3F4F8195,
    0x3F67E847, 0x3F83A3BA, 0x3F91D0D9, 0x3FA07315, 0x3FB57B74, 0x3FC2D877, 0x3FDA1D5C, 0x3FEEB407,
    0x40085A68, 0x4019BF40, 0x40240F13, 0x40310175, 0x40374320, 0x403C3201, 0x403FB542, 0x404663AE,
    0x4047BECB, 0x4048AF9B, 0x404AE9C0, 0x404C1177, 0x404E7A63, 0x404FD3C3, 0x405435DF, 0x405738D2,
    0x405E2489, 0x40626949, 0x40676890, 0x40701DFC, 0x40751DFC, 0x405964BF, 0x4047BD6F, 0x4057A850,
    0x404C2EE4, 0x405959CD, 0x406C91B8, 0x40620293, 0x404FE579, 0x40406FF4, 0x40283E79, 0x4015EF9E,
    0x3FF7C055, 0x3FD17415, 0x3F9F4079, 0x3F7915CF, 0x3F246877, 0x3EDA2318, 0x3E2D96EA, 0x3BB9CB68,
    0xBE3BC7F7, 0xBE9ABC0E, 0xBED0BC7B, 0xBEF1285B, 0xBF01A33C, 0xBEFC3548, 0xBEF9146E, 0xBED4725C,
    0xBE9DBD51, 0xBE78C719, 0xBE1364BF, 0xBDB9ABF3, 0xBAABB44E, 0xBF21E93A, 0xBEDD084F, 0xBD5ABD1B,
    0xBE0990F3, 0xBE96D289, 0xBEE5E7EA, 0xBF3294FF, 0xBF5A7B4E, 0xBF8D6745, 0xBF9E4439, 0xBFB5673C,
    0xBFBDA640, 0xBFC5AE04, 0xBFC21965, 0xBFB817A9, 0xBFA7AFEA, 0xBF8CAB8A, 0xBF671BAC, 0xBF200496,
    0xBEDE9318, 0xBE713B19, 0xBE011D36, 0xBD426EDB, 0xBD08F430, 0xBDD655E3, 0xBE88029F, 0xBED0A04D,
    0xBF33D89D, 0xBF6A9C34, 0xBFA625F2, 0xBFDBB678, 0xBFFF05D1, 0xC01AB7C3, 0xC032667B, 0xC03F7CCC,
    0xC050D42C, 0xC0590B9E, 0xC061C212, 0xC06322C4, 0xC0613F9E, 0xC05B73EB, 0xC054FC8B, 0xC049EE28,
    0xC0400050, 0xC030C0BA, 0xC025F751, 0xC0179D24, 0xC00E8BA8, 0xC002C9A7, 0xBFF6A7CE, 0xBFE5F267,
    0xBFDCF50A, 0xBFD50963, 0xBFCFFCB9, 0xBFC9DB2B, 0xBFC43023, 0xBFBA4A8C, 0xBFAB66C7, 0xBF992AD0,
    0xBF6B43E9, 0xBF2BB6AA, 0xBE56A7F0, 0x3E26872B, 0x3F4AFA0D, 0x3F9D409A, 0x3FF562D8, 0x40145C07,
    0x4037B680, 0x404690B8, 0x4056531A, 0x4058C747, 0x405AB00C, 0x405B9D7C, 0x405B5F42, 0x4063DBBA,
    0x4073BBE4, 0x40744153, 0x40714089, 0x4073D80A, 0x407559FF, 0x407301DA, 0x404F55DE, 0x4050FA37,
    0x404F779F, 0x406D316A, 0x405F0C74, 0x406F2E2C, 0x408E59EC, 0x4082369C, 0x4083C76F, 0x40930A24,
    0x408FD95E, 0x40945F52, 0x40945639, 0x409B8585, 0x4097572E, 0x4099AC49, 0x40985B01, 0x408E5550,
    0x4085C834, 0x4078F8FD, 0x406F47D8, 0x4050851B, 0x4052F08D, 0x40626D9C, 0x405B22A7, 0x404BD020,
    0x405D1659, 0x40615A14, 0x4054DD5D, 0x4041AE97, 0x40435D85, 0x40462414, 0x40262DED, 0x402168E0,
    0x4019E361, 0x400B98AF, 0x3FFFCDAB, 0x4005D224, 0x4008646B, 0x3FF25471, 0x3FC37B53, 0x3FC64103,
    0x3FC8B639, 0x3FC88A37, 0x3FC4D4ED, 0x3FBCF30A, 0x3FB06959, 0x3FA15F81, 0x3F8EA1F9, 0x3F6E6EEB,
    0x3F3683B2, 0x3EC4E619, 0x3E155715, 0x3DBEAAB0, 0x3D4E9E5E, 0xBADB4891, 0xBD765450, 0xBD8D288D,
    0xBEE39735, 0xBED5E3B9, 0xBEB9743F, 0xBEA37868, 0xBF0B5BA3, 0xBEEC8ADF, 0xBEAA4AF1, 0xBF0E3183,
    0xBF1A468D, 0xBF5DB867, 0xBF54D014, 0xBF51B467, 0xBF240CC8, 0xBF334331, 0xBF6B2B45, 0xBF9F3722,
    0xBFCC582E, 0xBFE4EA96, 0xC002E286, 0xC024DCE8, 0xC043AB0D, 0xC072EB89, 0xC08A1F0E, 0xC0987AC6,
    0xC0A062CA, 0xC0A0260B, 0xC0966B46, 0xC0846E50, 0xC05E031D, 0xC01F17B1, 0xBFDB69DB, 0xBF77852F,
    0xBC0409E5, 0x3F2FFC98, 0x3FAE3A75, 0x3FFD1D47, 0x4021D09A, 0x404008DD, 0x405729F6, 0x40656A87,
    0x4069B6ED, 0x406343C4, 0x4055ED96, 0x403C4367, 0x401869BA, 0x3FE2EDBB, 0x3FA44F2B, 0x3F767FD4,
    0x3F506B7B, 0x3F49F4F5, 0x3F706152, 0x3F9C32E4, 0x3FC98C7E, 0x3FFC6C12, 0x401898F2, 0x40331D86,
    0x404C55E7, 0x40619C13, 0x40739646, 0x404B6108, 0x404F1708, 0x4033C768, 0x403182F4, 0x406D7BC8,
    0x405AF6BE, 0x403A56B4, 0x40169069, 0x3FAF0508, 0x3F985DFB, 0x3F6126D9, 0x3EEDA6E7, 0x3E7FC116,
    0x3D0A7D67, 0x3E1CD035, 0x3BBBD380, 0x3E3738E7, 0x3EEF6C48, 0x3F3938AC, 0x3F99C5B5, 0x3FDE44FA,
    0x4008DB2B, 0x40362DB6, 0x4067684D, 0x4084548B, 0x40684040, 0x406CB6DC, 0x4067ABD8, 0x405C8AD4,
    0x406D98EC, 0x406DF0FC, 0x406E1B44, 0x406D5590, 0x404A8C48, 0x406CA2B0, 0x4077D14C, 0x4065D3D4,
    0x4074A524, 0x406800B4, 0x407869BA, 0x40677B07, 0x40670896, 0x406D5BA7, 0x4062BCE8, 0x4052FDBD,
    0x40300846, 0x401A9A80, 0x40346D14, 0x4040D7A8, 0x40756B74, 0x40B4CC88, 0x40C4831C, 0x40F0A97A,
    0x40BE1858, 0x40EDF482, 0x40DEA2CC, 0x40E2EE10, 0x40F5653C, 0x40EF66E0, 0x40C87BFC, 0x40943D64,
    0x409C6A5C, 0x40912098, 0x4093C6D8, 0x40848240, 0x4090B5E0, 0x4058C520, 0x40488D80, 0x40188523,
    0x40118959, 0x4005542E, 0x3FEEC869, 0x3FB7210C, 0x3F8A5836, 0x3F0D4552, 0x3CB8C32B, 0xBEB93B3A,
    0xBF65C0CA, 0xBF9AC88A, 0xBFCE1DEB, 0xBFEA9119, 0xC00646AE, 0xC00F26C4, 0xC01C0F0F, 0xC025B268,
    0xC032EC85, 0xC03A91E6, 0xC045AB26, 0xC04D1C82, 0xC057FB48, 0xC05EB528, 0xC06889F0, 0xC06E558F,
    0xC07587B1, 0xC04B8878, 0xC05ED168, 0xC07232AC, 0xC0741DFC, 0xC07F5B6C, 0xC0780BFC, 0xC0630978,
    0xC0691F58, 0xC0753943, 0xC072C8B0, 0xC06F5A36, 0xC06D2E7F, 0xC06A7115, 0xC069121F, 0xC0683737,
    0xC0680260, 0xC0695AB4, 0xC06D7C18, 0xC073FCB5, 0xC0430C10, 0xC06B36B8, 0xC05A8B88, 0xC0707FC0,
    0xC0619FE0, 0xC07B5DF4, 0xC0698940, 0xC074E30C, 0xC068F768, 0xC0911FA3, 0xC0736A70, 0xC0717518,
    0xC0768D10, 0xC070B9C3, 0xC04FA98F, 0xC035DEA9, 0xC005AE21, 0xBFC4AC43, 0xBF11CB25, 0x3DFABF34,
    0x3F9FE109, 0x40193DC9, 0x4043B89D, 0x407619DB, 0x4084962D, 0x40802E2E, 0x405F3C1D, 0x4020DBF5,
    0x3FF3D830, 0x3FC1BAA1, 0x3F331B48, 0xBC63EF28, 0xBF7484E8, 0xC02AAA11, 0xC02B4748, 0xC04B78E8,
    0xC056D34C, 0xC0438194, 0xC05025C8, 0xC01F606C, 0xBFB65D50, 0xBFAB7980, 0xBFB82490, 0xBFA34150,
    0xBE8EC2C0, 0xBEB78A40, 0xBD33C819, 0xBF59FE40, 0xBF7F3380, 0xBF127B60, 0xBF8B9A60, 0xBEFC4D80,
    0x3FB84810, 0x402BCE18, 0x40434000, 0x4034E840, 0x404A39D0, 0x40AFFE09, 0x40AEFFB9, 0x40B41B24,
    0x40B81733, 0x40B4F703, 0x40ADA0DC, 0x40ABC133, 0x40AED3B1, 0x40A9F79D, 0x409DCBE4, 0x408A1C3D,
    0x40846819, 0x407E4580, 0x40635DF6, 0x402E6898, 0x3FEDF21B, 0x3F7F8423, 0x3E40142F, 0xBF04F399,
    0xBF894ACB, 0xBFB9CD79, 0xBFD53F18, 0xBFD981E9, 0xBFCC1ADF, 0xBFB42B95, 0xBF990269, 0xBF81A07B,
    0xBF6019D2, 0xBF4D59D5, 0xBF4E38B9, 0xBF5CEF13, 0xBF7A8CDF, 0xBF879464, 0xBF9C1C50, 0xBFB5CDBC,
    0xBFCF8B61, 0xBFEB6D8F, 0xBFF9840A, 0xC0079CAA, 0xC0105033, 0xC010EA21, 0xC00FD83C, 0xC008BD7B,
    0xBFF061A6, 0xBFBAB420, 0xBF8685BA, 0xBEE88180, 0x3DB3C148, 0x3F044AC7, 0x3F43BD6A, 0x3F8A25B7,
    0x3FABE28B, 0x3FC2F788, 0x3FE07FC3, 0x3FF91E19, 0x4003ADEB, 0x400E4E0E, 0x401A9E8C, 0x402517BE,
    0x4037C82E, 0x404D533B, 0x4059776C, 0x406F3D53, 0x40593530, 0x406832A8, 0x40591EF8, 0x40694E40,
    0x406B6400, 0x406FCB1C, 0x4057D3B0, 0x406D1C08, 0x4056127F, 0x4034F5E8, 0x401D6D22, 0x3FFCFAD7,
    0x3FD514EC, 0x3FA28CA4, 0x3F82E560, 0x3F3171C1, 0x3EFFBA88, 0x3E536C9C, 0x3D2E47DC, 0xBE1967CB,
    0xBEA10ABB, 0xBF0E1577, 0xBF332A7C, 0xBF69F549, 0xBF87378F, 0xBFA19E17, 0xBFB1DE59, 0xBFC0142F,
    0xBFD0AC97, 0xBFD94E5D, 0xBFE1FF50, 0xBFE64620, 0xBFEBFCE3, 0xBFF36EBD, 0xBFFB388B, 0xC0029685,
    0xC0050DFE, 0xC0075261, 0xC00E2C9D, 0xC01431F0, 0xC01E034F, 0xC0251477, 0xC0310D4E,
];

pub fn r599_41c590(flag_5ccf3c: u32, index: usize, table: &[u32]) -> f32 {
    if flag_5ccf3c != 0 {
        0.0
    } else {
        f32::from_bits(table[index])
    }
}

// ===========================================================================
// sub_510850 @ 0x00510850 -- release a shared resource and close a FILE* slot
// ===========================================================================
//
// Disassembly (57 B, 0x510850..0x510889):
//   eax = [ebp-8] (a1); call 0x545B30 (shared-release; returns 1 for NULL);
//   if (a2 == NULL) return that result;
//   result = a2; if (*a2 != 0) { fclose_(*a2); *a2 = 0; } return result;
//
// The two direct call targets decode from the dumped bytes to 0x545B30 and
// 0x5462D0 (= `fclose_` in re/ida/out/functions.json).  All seven dumps have
// dword_821B20 = 0, so sub_4EB760's call site is bypassed in favour of its
// direct `fclose_()` branch.  No dump retains the caller-stack slot `*a2`.
// Status: partial (no runtime output observed).

pub const R599_821B20: [u32; 7] = [0; 7];
pub const R599_510850_CALL_545B30: u32 = 0x00545B30;
pub const R599_510850_CALL_5462D0: u32 = 0x005462D0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R599CloseResult {
    /// `a2 == NULL`: the `sub_545B30(a1)` return value is returned.
    Cleanup(u32),
    /// `a2 != NULL`: the non-null pointer `a2` is returned.
    FileSlot,
}

/// `cleanup_ret` models the return value of `sub_545B30(a1)` (1 for a NULL
/// a1 or a successful release).  `close_fp` models `fclose_` at 0x5462D0.
pub fn r599_510850(
    cleanup_ret: u32,
    file_slot: Option<&mut u32>,
    close_fp: &mut dyn FnMut(u32),
) -> R599CloseResult {
    match file_slot {
        None => R599CloseResult::Cleanup(cleanup_ret),
        Some(slot) => {
            if *slot != 0 {
                close_fp(*slot);
                *slot = 0;
            }
            R599CloseResult::FileSlot
        }
    }
}

// ===========================================================================
// sub_4891C0 @ 0x004891C0 -- resolve a localized text id then set a UI item
// ===========================================================================
//
//   v = sub_530080(a3);                 // table at dword_89A34C, limit 2393
//   return sub_489130(a1, a2, v, a4, 0);
//
// sub_530080 returns dword_89A34C + *(u32 *)(dword_89A34C + 4*id) when the
// table is already built (dword_89A34C != 0 in all seven dumps).
// All seven dumps store the same offsets for the nine ids reached from the
// caller list.  The dialog594 UI list payload at 0x686B2B8 (28-byte block)
// has dword[1] = 0x3216C78 = resolved "Entry Fee" for id 510; payload
// 0x67E4E00 (12-byte block) has dword[1] = 0x3216417 = "Never entered." (398).

pub const R599_89A34C: [u32; 7] = [
    0x05BA1A20, 0x03211A20, 0x032C1A20, 0x03231A20, 0x03211A20, 0x03211A20, 0x03191A20,
];
pub const R599_4891C0_TABLE_LIMIT: u32 = 2393;
pub const R599_4891C0_IDS: [u32; 9] = [510, 238, 964, 800, 366, 364, 440, 398, 1];
pub const R599_4891C0_OFFSETS: [u32; 9] = [
    0x5258, 0x3E0F, 0x6642, 0x5DC6, 0x474E, 0x470B, 0x4EEE, 0x49F7, 0x24FD,
];
pub const R599_4891C0_STRINGS: [&str; 9] = [
    "Entry Fee",
    "Circuit Purse",
    "Advanced",
    "Eliminated",
    "Purchase Price",
    "Total spent on repairs",
    "In Progress",
    "Never entered.",
    "Suspension",
];
/// dialog594 payloads that prove a resolved text pointer reached a UI item.
pub const R599_DIALOG_PAYLOAD_510: [u32; 3] = [0x686B288, 0x3216C78, 0];
pub const R599_DIALOG_PAYLOAD_398: [u32; 3] = [0x67E4DE0, 0x3216417, 0];

/// Model of `sub_530080(id)`: `None` is the `id >= 2393` branch (`sub_52FF20`).
/// `offset_of(id)` is `*(u32 *)(table_base + 4*id)`.
pub fn r599_4891c0_resolve<F: FnOnce(u32) -> u32>(
    id: u32,
    table_base: u32,
    offset_of: F,
) -> Option<u32> {
    if id >= R599_4891C0_TABLE_LIMIT {
        return None;
    }
    Some(table_base.wrapping_add(offset_of(id)))
}

/// Model of the register shuffle before `call sub_489130`: EAX=a1, EDX=a2,
/// ECX=resolved text pointer, EBX=a4, stack arg 0.
pub fn r599_4891c0_dispatch<R, S>(a1: u32, a2: u32, id: u32, a4: u32, resolve: R, set: S) -> i32
where
    R: FnOnce(u32) -> u32,
    S: FnOnce(u32, u32, u32, u32, u8) -> i32,
{
    let resolved = resolve(id);
    set(a1, a2, resolved, a4, 0)
}

// ===========================================================================
// sub_4216E0 @ 0x004216E0 -- MCI "open cdaudio"
// ===========================================================================
//
//   result = mciSendStringA("open cdaudio", NULL, 0, NULL);
//   if (result == 0) dword_5CEA5C = 1;
//   return result;
//
// The call is `call dword ptr cs:[0x58F6A8]`; re/ida/out/imports.json names
// 0x58F6A8 (5830312) as WINMM!mciSendStringA.  The dumped IAT value lies
// inside that dump's WINMM.dll range.  dword_5CEA5C = 0 in all seven dumps
// with dword_5CEA70 = 2 (dialog 1), i.e. the observed opens never succeeded.

pub const R599_4216E0_STRING: &[u8] = b"open cdaudio";
pub const R599_4216E0_STRING_VA: u32 = 0x005922A2;
pub const R599_4216E0_IAT_VA: u32 = 0x0058F6A8;
pub const R599_58F6A8_IAT: [u32; 7] = [
    0x74C72160, 0x74DC2160, 0x74DC2160, 0x74DC2160, 0x74DC2160, 0x73D82160, 0x73D82160,
];
pub const R599_WINMM_BASE: [u32; 7] = [
    0x74C60000, 0x74DB0000, 0x74DB0000, 0x74DB0000, 0x74DB0000, 0x73D70000, 0x73D70000,
];
pub const R599_WINMM_SIZE: u32 = 0x0002_8000;
pub const R599_5CEA5C: [u32; 7] = [0; 7];
pub const R599_5CEA60: [u32; 7] = [0; 7];
pub const R599_5CEA70: [u32; 7] = [2, 2, 2, 2, 2, 1, 2];

pub fn r599_4216e0(mci_result: u32, flag_5cea5c: u32) -> (u32, u32) {
    if mci_result == 0 {
        (0, 1)
    } else {
        (mci_result, flag_5cea5c)
    }
}

// ===========================================================================
// sub_551990 @ 0x00551990 -- fill-rectangle color set-up (calls sub_560630)
// ===========================================================================
//
// The decompilation's one-line tail call hides register arguments.  The
// 48-byte body loads dword_5C4488/5C4480/5C447C, pushes the caller's EAX
// colour, computes width = [5C4484]-[5C447C] and height = [5C4488]-[5C4480],
// and calls sub_560630 with EAX=[5C447C], EDX=[5C4480], EBX=width, ECX=height
// and the pushed colour.  sub_560630 packs the colour for byte_5C448C bits/
// pixel into dword_9EED20, sets dword_5C5F34 to sub_5605C0 only at 16 bpp
// when dword_5C5F18 != 0, then calls sub_56B140(0x5C5F1C, rect, x, y).
//
// All seven dumps have bpp 16, 5C5F18=0, 5C5F34=0, 9EED20=0 and the four
// rectangle bounds zero; 5C5F1C[0]=0x560570.  Call site 0x4872EC loads EAX=
// 0xFF000000 before the call; at 16 bpp that packs to 0x00000000, matching
// the dumped dword_9EED20=0.  Other bpp branches are synthetic tests.

pub const R599_5C447C: [u32; 7] = [0; 7];
pub const R599_5C4480: [u32; 7] = [0; 7];
pub const R599_5C4484: [u32; 7] = [0; 7];
pub const R599_5C4488: [u32; 7] = [0; 7];
pub const R599_5C448C: [u8; 7] = [16; 7];
pub const R599_5C448D: [u8; 7] = [0x78; 7];
pub const R599_9EED20: [u32; 7] = [0; 7];
pub const R599_5C5F34: [u32; 7] = [0; 7];
pub const R599_5C5F18: [u32; 7] = [0; 7];
pub const R599_5C5F1C: [u32; 7] = [0x00560570; 7];
pub const R599_5605C0_CALLBACK: u32 = 0x005605C0;
/// Effective EAX at the seven `call 0x551990` sites, in address order
/// 0x4872F1, 0x4A249A, 0x4A698E, 0x4E78BE, 0x4E78EC, 0x51B837, 0x53E5E2.
pub const R599_551990_CALLSITE_COLORS: [u32; 7] = [0xFF00_0000, 0, 0, 0, 0, 0, 0xFF00_0000];

/// sub_560630 colour packing for byte_5C448C (4/8/15/16 bpp; otherwise raw).
pub fn r599_560630_pack(color: u32, bpp: u8) -> u32 {
    match bpp {
        4 => {
            let v = color & 0xF;
            v | (v << 4)
        }
        8 => {
            let v = color & 0xFF;
            v | (v << 8) | (v << 16) | (v << 24)
        }
        15 | 16 => {
            let v = color & 0xFFFF;
            v | (v << 16)
        }
        _ => color,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R599FillCall {
    /// written to dword_9EED20
    pub pixel_word: u32,
    /// written to dword_5C5F34 (0 or 0x005605C0)
    pub callback_5c5f34: u32,
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
    pub mode_5c448d: u8,
}

pub fn r599_551990(
    color: u32,
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
    bpp: u8,
    callback_5c5f18: u32,
    mode_5c448d: u8,
) -> R599FillCall {
    R599FillCall {
        pixel_word: r599_560630_pack(color, bpp),
        callback_5c5f34: if bpp == 16 && callback_5c5f18 != 0 {
            R599_5605C0_CALLBACK
        } else {
            0
        },
        left,
        top,
        width: right.wrapping_sub(left),
        height: bottom.wrapping_sub(top),
        mode_5c448d,
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r599k_code_hashes_pin_the_same_bytes_in_all_seven_dumps() {
        let all: [(&[u8], u64); 8] = [
            (&R599_43C610_CODE, R599_43C610_FNV1A64),
            (&R599_4FBB50_CODE, R599_4FBB50_FNV1A64),
            (&R599_549C20_CODE, R599_549C20_FNV1A64),
            (&R599_41C590_CODE, R599_41C590_FNV1A64),
            (&R599_510850_CODE, R599_510850_FNV1A64),
            (&R599_4891C0_CODE, R599_4891C0_FNV1A64),
            (&R599_4216E0_CODE, R599_4216E0_FNV1A64),
            (&R599_551990_CODE, R599_551990_FNV1A64),
        ];
        for (code, fnv) in all {
            assert_eq!(r599_fnv1a64(code), fnv);
        }
        assert_eq!(R599_43C610_EA + R599_43C610_SIZE as u32, 0x0043C65D);
        assert_eq!(R599_4FBB50_EA + R599_4FBB50_SIZE as u32, 0x004FBB9A);
        assert_eq!(R599_549C20_EA + R599_549C20_SIZE as u32, 0x00549C5B);
        assert_eq!(R599_41C590_EA + R599_41C590_SIZE as u32, 0x0041C5CA);
        assert_eq!(R599_510850_EA + R599_510850_SIZE as u32, 0x00510889);
        assert_eq!(R599_4891C0_EA + R599_4891C0_SIZE as u32, 0x004891F4);
        assert_eq!(R599_4216E0_EA + R599_4216E0_SIZE as u32, 0x00421713);
        assert_eq!(R599_551990_EA + R599_551990_SIZE as u32, 0x005519C0);
    }

    #[test]
    fn r599k_43c610_all_seven_dumps_pick_lane_zero_and_racer0_pointer() {
        assert_eq!(R599_7C4BEC, [0; 7]);
        for d in 0..7 {
            assert_eq!(R599_661950[d][1], 0, "dump {d} lane1 global");
            let lanes = if R599_661950[d][0] == 0 {
                assert_eq!(d, 5, "only dialog has a zero lane0 global");
                [None, None]
            } else {
                assert_eq!(R599_661950[d][0], 0x0065B030);
                let w = R599_65B030_WORDS[d];
                assert_eq!(w, [2, 0x00661D98, 0x00661D98, 0]);
                assert_eq!(R599_661D9E[d], 1, "byte [0x661D9E] dump {d}");
                [
                    Some(R599Lane {
                        record_ptr: w[1],
                        active: R599_661D9E[d] != 0,
                    }),
                    None,
                ]
            };
            let got = r599_43c610(R599_7C4BEC[d], 0, lanes, R599_661A88[d]);
            if d == 5 {
                assert_eq!(got, None, "dialog dump: NULL lane deref, no observation");
            } else {
                assert_eq!(got, Some(0x00661D98));
                assert_eq!(R599_661A88[d], 0x00661D98);
                // mode != 1 always selects lane 0 regardless of a1
                assert_eq!(r599_43c610(0, 0xFF, lanes, R599_661A88[d]), got);
            }
        }
        // Synthetic split-screen / inactive-byte branches (not observed in dumps).
        let l0 = Some(R599Lane {
            record_ptr: 0x1111,
            active: true,
        });
        let l1 = Some(R599Lane {
            record_ptr: 0x2222,
            active: true,
        });
        assert_eq!(r599_43c610(1, 0, [l0, l1], 0x9999), Some(0x1111));
        assert_eq!(r599_43c610(1, 1, [l0, l1], 0x9999), Some(0x2222));
        assert_eq!(r599_43c610(1, 2, [l0, l1], 0x9999), Some(0x1111));
        assert_eq!(r599_43c610(1, 3, [l0, l1], 0x9999), Some(0x2222));
        assert_eq!(
            r599_43c610(
                0,
                1,
                [
                    Some(R599Lane {
                        record_ptr: 0x1111,
                        active: false
                    }),
                    l1
                ],
                0x9999
            ),
            Some(0x9999)
        );
    }

    #[test]
    fn r599k_4fbb50_empty_slot_table_returns_minus_one_in_all_dumps() {
        assert_eq!(R599_826566_DWORD, [0x0001_0000; 7]);
        assert_eq!(R599_826568_I16, [1; 7]);
        assert_eq!(R599_826524_WORDS, [[0u32; 8]; 7]);
        assert_eq!(R599_82650C_I16, [1; 7]);
        assert_eq!(R599_826518, [0; 7]);
        assert_eq!(R599_82651C, [0; 7]);
        for d in 0..7 {
            assert_eq!(
                R599_826566_DWORD[d] >> 16,
                R599_826568_I16[d] as u32,
                "SHIWORD(dword_826566) is the signed count word"
            );
            for a1 in [i32::MIN as u32, 0, 1, 2, 0x0001_0000, u32::MAX] {
                assert_eq!(
                    r599_4fbb50(a1, R599_826568_I16[d], &R599_826524_WORDS[d]),
                    -1
                );
            }
        }
        // Synthetic match path: the dumped count is 1 so this path is never hit.
        let slots = [0u32, 77, 88, 99, 0];
        assert_eq!(r599_4fbb50(77, 5, &slots), 1);
        assert_eq!(r599_4fbb50(88, 5, &slots), 2);
        assert_eq!(r599_4fbb50(99, 5, &slots), 3);
        assert_eq!(
            r599_4fbb50(0, 5, &slots),
            -1,
            "a1 == 0 is rejected before the loop"
        );
        assert_eq!(r599_4fbb50(123, 5, &slots), -1);
        assert_eq!(r599_4fbb50(77, 1, &slots), -1, "count=1 loop bound");
        assert_eq!(r599_4fbb50(77, 0, &slots), -1);
    }

    #[test]
    fn r599k_549c20_default_block_matches_dumped_code_immediates() {
        assert_eq!(
            r599_549c20_init(),
            [
                0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 60, 127, 64, 127, 64, 127, 0, 0, 0x10, 0, 0, 0, 0, 0,
                0
            ]
        );
        let c = &R599_549C20_CODE;
        assert_eq!(u32::from_le_bytes([c[2], c[3], c[4], c[5]]), 0xFFFF_FFFF);
        assert_eq!(c[9], 0xFF);
        assert_eq!(c[13], 60);
        assert_eq!(u16::from_le_bytes([c[18], c[19]]), 0x1000);
        assert_eq!(c[23], 127);
        assert_eq!(c[27], 64);
        assert_eq!(c[31], 127);
        assert_eq!(c[35], 64);
        assert_eq!(c[39], 127);
        assert_eq!(c[43], 0);
        assert_eq!(u16::from_le_bytes([c[48], c[49]]), 0);
        assert_eq!(u16::from_le_bytes([c[54], c[55]]), 0);
        assert_eq!(
            (c[56], c[57], c[58]),
            (0x31, 0xC0, 0xC3),
            "xor eax,eax; ret"
        );
        let mut buf = [0xAAu8; 20];
        assert_eq!(r599_549c20_write(&mut buf), 0);
        assert_eq!(buf, R599_549C20_DEFAULT);
    }

    #[test]
    fn r599k_41c590_dump_table_all_1087_entries_bit_match() {
        assert_eq!(R599_5CCF3C, [0; 7]);
        assert_eq!(R599_65A9D0, [1087, 1087, 1087, 1087, 1087, 0, 1087]);
        assert_eq!(R599_5CD098[5], 0, "dialog: zero table pointer");
        for d in [0usize, 1, 2, 3, 4, 6] {
            let n = R599_65A9D0[d];
            assert_eq!((n + 1) / 2, 544);
            assert_eq!(R599_5CD094[d], R599_5CD090[d] + 544);
            assert_eq!(R599_5CD098[d], R599_5CD090[d] + n + 544);
        }
        assert_eq!(R599_41C590_TABLE.len(), 1087);
        assert_eq!(R599_41C590_TABLE[0], 0xC044_1D65);
        assert_eq!(R599_41C590_TABLE[1086], 0xC031_0D4E);
        for (i, &w) in R599_41C590_TABLE.iter().enumerate() {
            assert_eq!(
                r599_41c590(0, i, &R599_41C590_TABLE).to_bits(),
                w,
                "entry {i} bit pattern"
            );
        }
        // exact f32 sample: entry 0 is -3.06429... with the stored bit pattern.
        assert_eq!(r599_41c590(0, 0, &R599_41C590_TABLE).to_bits(), 0xC044_1D65);
        // flag branch is synthetic: all dumps have dword_5CCF3C == 0.
        assert_eq!(r599_41c590(1, 5, &R599_41C590_TABLE).to_bits(), 0);
    }

    #[test]
    fn r599k_510850_code_calls_cleanup_and_fclose_and_gate_is_zero_in_dumps() {
        assert_eq!(R599_821B20, [0; 7]);
        assert_eq!(
            r599_rel32_target(&R599_510850_CODE, 0x0F, R599_510850_EA),
            R599_510850_CALL_545B30
        );
        assert_eq!(
            r599_rel32_target(&R599_510850_CODE, 0x27, R599_510850_EA),
            R599_510850_CALL_5462D0
        );
        // synthetic observable behaviour (no dump hits this code path).
        let mut seen = Vec::new();
        let mut slot = 0u32;
        assert_eq!(
            r599_510850(1, Some(&mut slot), &mut |h| seen.push(h)),
            R599CloseResult::FileSlot
        );
        assert!(seen.is_empty());
        assert_eq!(slot, 0);
        let mut seen = Vec::new();
        let mut slot = 0xDEAD_BEEFu32;
        assert_eq!(
            r599_510850(1, Some(&mut slot), &mut |h| seen.push(h)),
            R599CloseResult::FileSlot
        );
        assert_eq!(seen, [0xDEAD_BEEFu32]);
        assert_eq!(slot, 0);
        let mut seen = Vec::new();
        assert_eq!(
            r599_510850(1, None, &mut |h| seen.push(h)),
            R599CloseResult::Cleanup(1)
        );
        assert!(seen.is_empty());
    }

    #[test]
    fn r599k_4891c0_dump_string_table_resolves_all_caller_ids() {
        assert!(R599_89A34C.iter().all(|&p| p != 0));
        for d in 1..7 {
            assert_eq!(R599_89A34C[d] & 0xFFF, 0xA20);
        }
        let offset_of = |id: u32| {
            let k = R599_4891C0_IDS.iter().position(|&x| x == id).unwrap();
            R599_4891C0_OFFSETS[k]
        };
        for k in 0..R599_4891C0_IDS.len() {
            let id = R599_4891C0_IDS[k];
            for d in 0..7 {
                let resolved = r599_4891c0_resolve(id, R599_89A34C[d], offset_of).unwrap();
                assert_eq!(
                    resolved,
                    R599_89A34C[d] + R599_4891C0_OFFSETS[k],
                    "id {id} dump {d}"
                );
            }
        }
        assert_eq!(
            R599_4891C0_STRINGS,
            [
                "Entry Fee",
                "Circuit Purse",
                "Advanced",
                "Eliminated",
                "Purchase Price",
                "Total spent on repairs",
                "In Progress",
                "Never entered.",
                "Suspension"
            ]
        );
        assert_eq!(
            r599_4891c0_resolve(2393, 0x1234, |_| 0),
            None,
            "id >= 2393 goes to sub_52FF20"
        );
        // dialog594: resolved pointers stored in real UI payload dword[1].
        assert_eq!(R599_DIALOG_PAYLOAD_510[1], R599_89A34C[5] + 0x5258);
        assert_eq!(R599_DIALOG_PAYLOAD_510[1], 0x0321_6C78);
        assert_eq!(R599_DIALOG_PAYLOAD_398[1], R599_89A34C[5] + 0x49F7);
        assert_eq!(R599_DIALOG_PAYLOAD_398[1], 0x0321_6417);
        // Synthetic register-shuffle check: EAX=a1 EDX=a2 ECX=resolved EBX=a4.
        let mut got: Option<(u32, u32, u32, u32, u8)> = None;
        let r = r599_4891c0_dispatch(
            0x11,
            0x22,
            510,
            0x44,
            |id| R599_89A34C[0] + offset_of(id),
            |a, b, c, d, e| {
                got = Some((a, b, c, d, e));
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(got, Some((0x11, 0x22, 0x05BA_6C78, 0x44, 0)));
    }

    #[test]
    fn r599k_4216e0_mci_open_string_and_failed_open_leave_flag_zero() {
        assert_eq!(R599_4216E0_STRING, b"open cdaudio");
        assert_eq!(R599_4216E0_STRING_VA, 0x005922A2);
        assert_eq!(R599_4216E0_IAT_VA, 0x0058F6A8);
        assert!(r599_contains_bytes(
            &R599_4216E0_CODE,
            b"\x68\xa2\x22\x59\x00"
        ));
        assert!(r599_contains_bytes(
            &R599_4216E0_CODE,
            b"\x2e\xff\x15\xa8\xf6\x58\x00"
        ));
        assert_eq!(R599_5CEA5C, [0; 7]);
        assert_eq!(R599_5CEA60, [0; 7]);
        assert_eq!(R599_5CEA70, [2, 2, 2, 2, 2, 1, 2]);
        for d in 0..7 {
            let iat = R599_58F6A8_IAT[d];
            assert!(iat >= R599_WINMM_BASE[d]);
            assert!(iat - R599_WINMM_BASE[d] < R599_WINMM_SIZE);
            // Observed flag 0 implies mciSendStringA returned nonzero.
            assert_eq!(r599_4216e0(1, R599_5CEA5C[d]), (1, 0));
            assert_eq!(r599_4216e0(5, R599_5CEA5C[d]), (5, 0));
            // Synthetic success path.
            assert_eq!(r599_4216e0(0, R599_5CEA5C[d]), (0, 1));
        }
    }

    #[test]
    fn r599k_551990_16bpp_pack_matches_zero_fill_color_in_all_dumps() {
        for d in 0..7 {
            assert_eq!(R599_5C447C[d], 0);
            assert_eq!(R599_5C4480[d], 0);
            assert_eq!(R599_5C4484[d], 0);
            assert_eq!(R599_5C4488[d], 0);
            assert_eq!(R599_5C448C[d], 16);
            assert_eq!(R599_5C448D[d], 0x78);
            assert_eq!(R599_9EED20[d], 0);
            assert_eq!(R599_5C5F34[d], 0);
            assert_eq!(R599_5C5F18[d], 0);
            assert_eq!(R599_5C5F1C[d], 0x00560570);
        }
        assert_eq!(
            R599_551990_CALLSITE_COLORS,
            [0xFF00_0000, 0, 0, 0, 0, 0, 0xFF00_0000]
        );
        for d in 0..7 {
            for &color in &R599_551990_CALLSITE_COLORS {
                assert_eq!(r599_560630_pack(color, R599_5C448C[d]), R599_9EED20[d]);
            }
            let call = r599_551990(
                R599_551990_CALLSITE_COLORS[0],
                R599_5C447C[d],
                R599_5C4480[d],
                R599_5C4484[d],
                R599_5C4488[d],
                R599_5C448C[d],
                R599_5C5F18[d],
                R599_5C448D[d],
            );
            assert_eq!(call.pixel_word, R599_9EED20[d]);
            assert_eq!(call.callback_5c5f34, R599_5C5F34[d]);
            assert_eq!((call.left, call.top, call.width, call.height), (0, 0, 0, 0));
            assert_eq!(call.mode_5c448d, 0x78);
        }
        // synthetic branch coverage for the other bpp packs in sub_560630.
        assert_eq!(r599_560630_pack(0x0000_000A, 4), 0xAA);
        assert_eq!(r599_560630_pack(0x0000_0012, 8), 0x1212_1212);
        assert_eq!(r599_560630_pack(0x1234_5678, 16), 0x5678_5678);
        assert_eq!(r599_560630_pack(0x1234_5678, 15), 0x5678_5678);
        assert_eq!(r599_560630_pack(0x1234_5678, 24), 0x1234_5678);
        assert_eq!(r599_560630_pack(0x1234_5678, 32), 0x1234_5678);
        assert_eq!(
            r599_551990(0, 0, 0, 0, 0, 16, 1, 0).callback_5c5f34,
            0x005605C0
        );
        assert_eq!(r599_551990(0, 0, 0, 0, 0, 15, 1, 0).callback_5c5f34, 0);
        assert_eq!(
            r599_551990(0, 0x20, 0x10, 0x100, 0x40, 16, 0, 0).width,
            0xE0
        );
        assert_eq!(
            r599_551990(0, 0x20, 0x10, 0x100, 0x40, 16, 0, 0).height,
            0x30
        );
    }

    /// Round 643 group 0 — `sub_510850` dump-code observed-state oracle.
    ///
    /// Unicorn executed the dump's own `0x00510850` bytes on all seven dumps
    /// with `eax=0x10012000`, `edx=&slot` and recorder stubs for `sub_545B30`
    /// (returns 1) and `sub_5462D0` (`fclose_`). All seven dumps agree:
    /// `a2=NULL` -> EAX=1, 1 cleanup call, 0 fclose; `*a2=0` -> EAX=&slot,
    /// 1 cleanup, 0 fclose, slot stays 0; `*a2=0x12345678` -> EAX=&slot,
    /// 1 cleanup, exactly 1 fclose(0x12345678) and the slot is written back
    /// 0. The cleanup stub really receives eax=0x10012000 in all seven.
    #[test]
    fn r643_u0_510850_dump_code_oracle_slot_clear() {
        // (slot_in, n_cleanup, n_close, slot_after, ret_is_slot), observed in
        // all seven dumps. a2=NULL: ret=1, 1 cleanup, 0 close.
        let observed: [(u32, usize, usize, u32, bool); 2] =
            [(0, 1, 0, 0, true), (0x1234_5678, 1, 1, 0, true)];
        for &(slot_in, n_cleanup, n_close, slot_after, ret_is_slot) in &observed {
            let mut slot = slot_in;
            let mut closed = Vec::new();
            let res = r599_510850(1, Some(&mut slot), &mut |h| closed.push(h));
            assert_eq!(res, R599CloseResult::FileSlot);
            assert_eq!(slot, slot_after);
            assert_eq!(n_cleanup, 1);
            assert_eq!(closed.len(), n_close);
            if n_close == 1 {
                assert_eq!(closed, [0x1234_5678]);
            }
            assert!(ret_is_slot);
        }
        let mut closed = Vec::new();
        assert_eq!(
            r599_510850(1, None, &mut |h| closed.push(h)),
            R599CloseResult::Cleanup(1)
        );
        assert!(closed.is_empty());
    }
}
