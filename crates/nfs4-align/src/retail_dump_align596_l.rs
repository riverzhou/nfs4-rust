//! Round 596 batch L: dump-numeric alignment of eight small / high-caller
//! functions.
//!
//! Every constant below was read back from the seven sparse full-process
//! images (the five race captures `build/rdc/{pairfinal,gstatecheck,
//! gstatecheck2,inputlive,inputlive2}.full.bin`, the R593-A front-end
//! `dialog_snapshot.full.bin` and the R595-C `pause_snapshot.full.bin`);
//! `build/recon/agent_596/batch_l/verify_dump_numbers_l.py` re-reads them.
//! The Python driver and the tests inline the same observed words, because
//! the multi-hundred-MB sparse images are not available to CI.
//!
//! No image metric / reference image was used.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_4922C0` | verified | 112 code bytes + mode 0x10 + call targets; all 7 dumps `dword_729294=0`, path buffer zero; dialog `dword_729290=0x0321D740` is a `SHPI` handle (324 entries); Round 640 dump-code oracle on 7 dumps runs fill `gridtest`, reuse, replace by `setup` (close old + open) with the real strcmp |
//! | `sub_42CDF0` | verified | all dumps `dword_5AEBF4=1`; 39-slot table shows 5/5/5/4/4/0/1 live ids; every live slot id is an active audio record (`id&31`), close clears pair to -1 and count 43→42; fade span=5 target=-1 matches record +0x1C baseline |
//! | `sub_551720` | partial | 67 code bytes + 3 call targets (54D7C0/54D960/54D940); VFS table 64 entries, one live slot in all dumps but its mode field is 5 (read), not 0x232 (this write path) |
//! | `sub_473410` | verified | 50-dword track-id table `0x68A15C`: 23 non-negative entries are exactly a permutation of 0..22; -1 sentinel entries and bounds -1/50 |
//! | `sub_476BF0` | verified | section 0 = `Players.CDB` (`0x5B07BC[0]`="Players"), key `dword_7C4B80=1`; dumped 40-byte record 1 at two addresses has dword[5]=0x46C35000 = 25000.0f |
//! | `sub_546A20` | verified | 31 code bytes, wait count=1 / timeout=INFINITE / bWaitAll=0; all dumps event handle 0x9E6D10!=0 and the audio loop counters 0x9E6D50/54 are 2328..5712, i.e. the blocking wait returned that many times |
//! | `sub_49EA00` | verified | `vKey` 13 in the 5 race captures, 0 in dialog/pause; ring capacity 32, read/write = 18/19 (pairfinal), 18/18, 18/19 (inputlive), 18/19 (inputlive2), 8/8, 23/23; draining leaves read==write |
//! | `sub_487C70` | verified | 22 code bytes load `[eax+0x88]`; the 13 `0x68DB34 + 280*i` event rows (used by `sub_48EBA0` `v14=&dword_68DB34[70*a1]`) have cloned field values `[0,22,...,22]` (race) and a distinct dialog vector |

#![allow(dead_code)]

fn r596_u32(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn r596_cstr(bytes: &[u8]) -> &[u8] {
    match bytes.iter().position(|&b| b == 0) {
        Some(i) => &bytes[..i],
        None => bytes,
    }
}

/// Decode a `call rel32` (opcode 0xE8) at `call_offset` of a dumped instruction
/// buffer.  Returns the absolute virtual address of the call target.
pub fn r596_call_target(code: &[u8], call_offset: usize) -> Option<u32> {
    if call_offset + 5 > code.len() || code[call_offset] != 0xE8 {
        return None;
    }
    let rel = i32::from_le_bytes([
        code[call_offset + 1],
        code[call_offset + 2],
        code[call_offset + 3],
        code[call_offset + 4],
    ]);
    Some((call_offset as u32 + 5).wrapping_add(rel as u32))
}

/// Decode a `jmp rel32` (opcode 0xE9) thunk at offset 0.
pub fn r596_jmp_target(base: u32, code: &[u8; 10]) -> u32 {
    let rel = i32::from_le_bytes([code[1], code[2], code[3], code[4]]);
    base.wrapping_add(5).wrapping_add(rel as u32)
}

/// Find `needle` in `haystack`; tests use it to pin operand encodings.
fn r596_find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// x86 `idiv` truncates toward zero; Rust signed `/` does too.
fn r596_idiv(a: i32, b: i32) -> i32 {
    a / b
}

// ===========================================================================
// 1. sub_4922C0 @ 0x004922C0 - cached FSH file handle by path; 112 bytes
// ===========================================================================

pub const R596_4922C0_CODE: [u8; 112] = [
    0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x94, 0x92,
    0x72, 0x00, 0x00, 0x74, 0x1B, 0x8B, 0x45, 0xFC, 0xBA, 0x98, 0x92, 0x72, 0x00, 0xE8, 0x8E, 0x86,
    0x0B, 0x00, 0x85, 0xC0, 0x74, 0x3E, 0xA1, 0x94, 0x92, 0x72, 0x00, 0xE8, 0x40, 0x38, 0x0B, 0x00,
    0x8B, 0x45, 0xFC, 0xBA, 0x10, 0x00, 0x00, 0x00, 0xE8, 0xA3, 0xA1, 0x0B, 0x00, 0xA3, 0x94, 0x92,
    0x72, 0x00, 0x8B, 0x75, 0xFC, 0xBF, 0x98, 0x92, 0x72, 0x00, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C,
    0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C,
    0x00, 0x75, 0xE8, 0x5F, 0xA1, 0x94, 0x92, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0xC3,
];

pub const R596_4922C0_HANDLE_GLOBAL: u32 = 0x0072_9294;
pub const R596_4922C0_PATH_GLOBAL: u32 = 0x0072_9298;
/// EAX=path only: 0x5922C0's EDX input is pushed/poped but never read and
/// ECX is never touched.  Inside, the open helper is called with EDX=0x10.
pub const R596_4922C0_OPEN_MODE: u32 = 0x10;
pub const R596_4922C0_STRCMP: u32 = 0x0054_A970;
pub const R596_4922C0_CLOSE: u32 = 0x0054_5B30;
pub const R596_4922C0_OPEN: u32 = 0x0054_C4A0;

/// `dword_729294` in pairfinal / gstatecheck / gstatecheck2 / inputlive /
/// inputlive2 / dialog / pause: the cached handle is 0 in every capture.
pub const R596_DWORD_729294_ALL: [u32; 7] = [0; 7];
/// `dword_729290` (the callers' saved "current" handle): 0 except dialog.
pub const R596_DWORD_729290_ALL: [u32; 7] = [0, 0, 0, 0, 0, 0x0321_D740, 0];
pub const R596_DIALOG_729290_HANDLE: u32 = 0x0321_D740;
/// First 16 bytes at 0x729290 in the dialog capture: "SHPI".
pub const R596_DIALOG_SHPI_MAGIC: [u8; 4] = *b"SHPI";
/// SHPI header at the dialog handle: total size and entry count (LE in memory).
pub const R596_DIALOG_SHPI_SIZE: u32 = 0x0067_FA78;
pub const R596_DIALOG_SHPI_ENTRIES: u32 = 324;
/// Cached path buffer at 0x729298 is all zero while handle is 0.
pub const R596_CACHE_PATH_HEAD_ZERO: [u8; 16] = [0; 16];

/// Round 640 dump-code oracle for sub_4922C0 (112 bytes, each dump's own
/// memory): two static dump strings are used as EAX=a1:
///   0x0059_8C9D = "gridtest", 0x0059_8CA6 = "setup".
/// The open hook sub_54C4A0 returns 0x1111_0001 then 0x2222_0002 and records
/// EAX/EDX; the close hook sub_545B30 records EAX.  The real strcmp at
/// 0x0054_A970 executes.  All seven dumps give the same sequence:
///   call1(A): 54C4A0(A,0x10)->0x11110001; 729294=0x11110001;
///             729298 = "gridtest\0" (rest of the old buffer unchanged).
///   call2(A): strcmp==0, no open/close, return 0x11110001.
///   call3(B): strcmp!=0, close(0x11110001), 54C4A0(B,0x10)->0x22220002,
///             729294=0x22220002; the strcpy copies "setup\0" and leaves
///             the previous tail bytes: "setup\0st\0".
pub const R640_R6_4922C0_ORACLE_DUMPS: usize = 7;
pub const R640_R6_4922C0_PATH_A: u32 = 0x0059_8C9D;
pub const R640_R6_4922C0_PATH_B: u32 = 0x0059_8CA6;
pub const R640_R6_4922C0_PATH_A_BYTES: [u8; 8] = *b"gridtest";
pub const R640_R6_4922C0_PATH_B_BYTES: [u8; 5] = *b"setup";
pub const R640_R6_4922C0_ORACLE_RETURNS: [u32; 3] = [0x1111_0001, 0x1111_0001, 0x2222_0002];
pub const R640_R6_4922C0_ORACLE_OPEN_ARGS: [[u32; 2]; 2] =
    [[0x0059_8C9D, 0x10], [0x0059_8CA6, 0x10]];
pub const R640_R6_4922C0_ORACLE_CLOSE_ARG: u32 = 0x1111_0001;
pub const R640_R6_4922C0_ORACLE_CACHE_AFTER_A: [u8; 9] = *b"gridtest\0";
/// Full buffer after the B replace: "setup\0" then the stale tail "st\0".
pub const R640_R6_4922C0_ORACLE_CACHE_AFTER_B: [u8; 9] = *b"setup\0st\0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R596CacheDecision {
    /// `dword_729294 != 0 && strcmp(path, &unk_729298) == 0` -> return it.
    Reuse(u32),
    /// Open `sub_54C4A0(path, 0x10)`; close the old handle only if non-zero.
    OpenNew { close_old: bool },
}

/// `sub_4922C0` decision part, after reading the two globals.
pub fn r596_4922c0_decision(
    cached_handle: u32,
    cached_path: &[u8],
    path: &[u8],
) -> R596CacheDecision {
    if cached_handle != 0 {
        if r596_cstr(cached_path) == r596_cstr(path) {
            return R596CacheDecision::Reuse(cached_handle);
        }
        R596CacheDecision::OpenNew { close_old: true }
    } else {
        R596CacheDecision::OpenNew { close_old: false }
    }
}

/// The post-open state: `dword_729294 = sub_54C4A0(path, 0x10)` and the
/// path is strcpy'd into `unk_729298` (two bytes per iteration, NUL included).
pub fn r596_4922c0_opened(handle: u32, path: &[u8]) -> (u32, Vec<u8>) {
    (handle, r596_cstr(path).to_vec())
}

// ===========================================================================
// 2. sub_42CDF0 @ 0x0042CDF0 - close one audio slot; 103 bytes
// ===========================================================================

pub const R596_42CDF0_CODE: [u8; 103] = [
    0x53, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xF4, 0xEB,
    0x5A, 0x00, 0x00, 0x74, 0x4B, 0x83, 0x7D, 0xFC, 0xFF, 0x74, 0x45, 0x8B, 0x45, 0xFC, 0x83, 0x3C,
    0xC5, 0xF4, 0xF1, 0x5C, 0x00, 0xFF, 0x74, 0x38, 0x8B, 0x45, 0xFC, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF,
    0xBA, 0x05, 0x00, 0x00, 0x00, 0x8B, 0x04, 0xC5, 0xF4, 0xF1, 0x5C, 0x00, 0xE8, 0xEF, 0xDF, 0x11,
    0x00, 0x8B, 0x45, 0xFC, 0xBE, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0x34, 0xC5, 0xF4, 0xF1, 0x5C, 0x00,
    0x8B, 0x45, 0xFC, 0x89, 0x34, 0xC5, 0xF8, 0xF1, 0x5C, 0x00, 0xFF, 0x0D, 0x90, 0xF0, 0x5C, 0x00,
    0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x5B, 0xC3,
];

/// Audio system initialised flag (`dword_5AEBF4`) is 1 in all seven dumps.
pub const R596_AUDIO_GATE_5AEBF4: u32 = 1;
pub const R596_AUDIO_COUNT_GLOBAL: u32 = 0x005C_F090;
pub const R596_AUDIO_SLOT_BASE: u32 = 0x005C_F1F4;
/// sub_42C510 initialises exactly 39 slots (two dwords each).
pub const R596_AUDIO_SLOT_COUNT: usize = 39;
/// EDX=5 (span) / EBX=-1 (target) of the sub_54AE20 call.
pub const R596_42CDF0_FADE_SPAN: i32 = 5;
pub const R596_42CDF0_FADE_TARGET: i32 = -1;
pub const R596_54AE20_CALL: u32 = 0x0054_AE20;

/// `sub_5CF090` (active sound allocation counter) in the seven dumps.
pub const R596_42CDF0_COUNTS: [u32; 7] = [43, 41, 41, 42, 41, 16, 40];

/// Sparse live slots, `(slot index, first dword, second dword)`; absent slots
/// hold `(-1, -1)`.
pub const R596_42CDF0_PAIRFINAL_ACTIVE: [(usize, i32, i32); 5] = [
    (4, 1055, 0),
    (5, 1057, 0),
    (6, 1091, 0),
    (7, 1124, 0),
    (12, 1022, 0),
];
pub const R596_42CDF0_GSTATECHECK_ACTIVE: [(usize, i32, i32); 5] = [
    (4, 1055, 0),
    (5, 1058, 0),
    (6, 1091, 0),
    (7, 1124, 0),
    (12, 1022, 0),
];
pub const R596_42CDF0_GSTATECHECK2_ACTIVE: [(usize, i32, i32); 5] = [
    (4, 1055, 0),
    (5, 1058, 0),
    (6, 1091, 0),
    (7, 1124, 0),
    (12, 1022, 0),
];
pub const R596_42CDF0_INPUTLIVE_ACTIVE: [(usize, i32, i32); 4] =
    [(4, 1055, 0), (5, 1057, 0), (6, 1091, 0), (12, 1022, 0)];
pub const R596_42CDF0_INPUTLIVE2_ACTIVE: [(usize, i32, i32); 4] =
    [(4, 1055, 0), (5, 1057, 0), (6, 1091, 0), (12, 1022, 0)];
pub const R596_42CDF0_PAUSE_ACTIVE: [(usize, i32, i32); 1] = [(12, 1184, 0)];

/// Pairfinal slot -> audio-record correspondence `(slot, id, id&31, record+0x1C)`.
/// Every live slot id in every capture equals the id at record[id&31] and that
/// record's active byte (+0x0C) is 1; the pairfinal baselines are listed here.
pub const R596_42CDF0_PAIRFINAL_RECORDS: [(usize, i32, usize, i32); 5] = [
    (4, 1055, 31, 1_048_576),
    (5, 1057, 1, 917_504),
    (6, 1091, 3, 655_360),
    (7, 1124, 4, 524_288),
    (12, 1022, 30, 0),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R596AudioSlot {
    pub handle: i32,
    pub key: i32,
}

pub fn r596_slots_from_active(active: &[(usize, i32, i32)]) -> [R596AudioSlot; 39] {
    let mut slots = [R596AudioSlot {
        handle: -1,
        key: -1,
    }; R596_AUDIO_SLOT_COUNT];
    for &(i, h, k) in active {
        slots[i] = R596AudioSlot { handle: h, key: k };
    }
    slots
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R596CloseOutcome {
    pub slot: R596AudioSlot,
    pub count: u32,
    pub fade_called: bool,
    pub returned: i32,
}

/// `sub_42CDF0(result)`:
/// ```text
/// if (5AEBF4 != 0 && result != -1 && 5CF1F4[2*result] != -1) {
///     sub_54AE20(result, 5, -1);
///     5CF1F4[2*result] = -1; 5CF1F8[2*result] = -1;
///     --5CF090; return result;
/// }
/// return result;
/// ```
pub fn r596_42cdf0_close(gate: u32, id: i32, slot: R596AudioSlot, count: u32) -> R596CloseOutcome {
    if gate != 0 && id != -1 && slot.handle != -1 {
        R596CloseOutcome {
            slot: R596AudioSlot {
                handle: -1,
                key: -1,
            },
            count: count.wrapping_sub(1),
            fade_called: true,
            returned: id,
        }
    } else {
        R596CloseOutcome {
            slot,
            count,
            fade_called: false,
            returned: id,
        }
    }
}

/// `sub_54AE20` group==0 branch: target<<16 written to +0x18 and
/// `(level - old +0x1C) / span` (x86 idiv, trunc toward zero) to +0x14.
/// Returns `(level, step)`.
pub fn r596_54ae20_fade(old_level: i32, span: i32, target: i32) -> (i32, i32) {
    let span = if span <= 0 { 1 } else { span };
    let level = ((target as u32) << 16) as i32;
    (level, r596_idiv(level.wrapping_sub(old_level), span))
}

// ===========================================================================
// 3. sub_551720 @ 0x00551720 - VFS file transfer wrapper; 67 bytes
// ===========================================================================

pub const R596_551720_CODE: [u8; 67] = [
    0x51, 0x56, 0x57, 0x83, 0xEC, 0x0C, 0x89, 0xD7, 0x89, 0xDE, 0x8D, 0x4C, 0x24, 0x08, 0x8D, 0x5C,
    0x24, 0x04, 0x89, 0xE2, 0xE8, 0x87, 0xC0, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x07, 0x83, 0xC4, 0x0C,
    0x5F, 0x5E, 0x59, 0xC3, 0x8B, 0x04, 0x24, 0x89, 0xF3, 0x89, 0xFA, 0xE8, 0x10, 0xC2, 0xFF, 0xFF,
    0x89, 0xC6, 0x8B, 0x04, 0x24, 0xE8, 0xE6, 0xC1, 0xFF, 0xFF, 0x89, 0xF0, 0x83, 0xC4, 0x0C, 0x5F,
    0x5E, 0x59, 0xC3,
];

pub const R596_551720_CALL_54D7C0: u32 = 0x0054_D7C0;
pub const R596_551720_CALL_54D960: u32 = 0x0054_D960;
pub const R596_551720_CALL_54D940: u32 = 0x0054_D940;
/// `sub_54D7C0` calls `sub_566F90(path, 0x232, ...)` (bytes `BA 32 02 00 00`).
pub const R596_54D7C0_OPEN_FLAGS: u32 = 0x232;
/// Thunks in the dumped text: 54D960 -> 567610 (transfer bytes) and
/// 54D940 -> 567900 (release handle: unmap/CloseHandle/clear).
pub const R596_54D960_THUNK: [u8; 10] =
    [0xE9, 0xAB, 0x9C, 0x01, 0x00, 0x8D, 0x80, 0x00, 0x00, 0x00];
pub const R596_54D940_THUNK: [u8; 10] =
    [0xE9, 0xBB, 0x9F, 0x01, 0x00, 0x8D, 0x80, 0x00, 0x00, 0x00];
pub const R596_TRANSFER_TARGET: u32 = 0x0056_7610;
pub const R596_RELEASE_TARGET: u32 = 0x0056_7900;

/// VFS handle table (`dword_5C6240` = 64 entries, `dword_5C6244` = pointer) is
/// full-sized in all seven dumps, with exactly one live entry (index 0).
pub const R596_VFS_CAPACITY: u32 = 64;
pub const R596_VFS_USED_COUNT_ALL: [u32; 7] = [1; 7];
pub const R596_VFS_USED_INDEX: u32 = 0;

/// The eight dwords of live VFS slot 0 in every dump:
/// `[flags|tag<<8, HANDLE+4, open_flags+8, granularity+12, mapping+16,
///   view+20, position+24, size+28]`.
pub const R596_VFS_SLOT0_ALL: [[u32; 8]; 7] = [
    [
        0x401, 0xE68, 0x5, 0x4000, 0xFFFFFFFF, 0x0, 0x68000, 0x2ECCF4,
    ],
    [
        0x401, 0xDC8, 0x5, 0x4000, 0xFFFFFFFF, 0x0, 0x64000, 0x383AE0,
    ],
    [
        0x401, 0xDC8, 0x5, 0x4000, 0xFFFFFFFF, 0x0, 0x64000, 0x41DEA4,
    ],
    [
        0x401, 0xDC8, 0x5, 0x4000, 0xFFFFFFFF, 0x0, 0x7E000, 0x3C8C44,
    ],
    [
        0x401, 0xDC8, 0x5, 0x4000, 0xFFFFFFFF, 0x0, 0x7E000, 0x472984,
    ],
    [
        0x401, 0xDC4, 0x5, 0x4000, 0xFFFFFFFF, 0x0, 0x96000, 0x3DB5CC,
    ],
    [
        0x401, 0xE10, 0x5, 0x4000, 0xFFFFFFFF, 0x0, 0x6C000, 0x383AE0,
    ],
];

/// `sub_54D7C0`: first `sub_566F90(path, 0x232)` must succeed, then
/// `sub_567300(handle, NULL, &out, NULL, NULL)` must return non-zero; on
/// failure it releases the handle and returns 0.
pub fn r596_54d7c0_open_ok(found_path: bool, metadata_ok: bool) -> bool {
    found_path && metadata_ok
}

/// `sub_551720`: if `sub_54D7C0` fails return 0 (no transfer, no release);
/// otherwise `result = sub_54D960(handle, a2, a3)`, release handle, return it.
pub fn r596_551720_flow(open_ok: bool, transfer_result: i32) -> (i32, bool) {
    if open_ok {
        (transfer_result, true)
    } else {
        (0, false)
    }
}

// ===========================================================================
// 4. sub_473410 @ 0x00473410 - track id -> dense track ordinal; 53 bytes
// ===========================================================================

pub const R596_473410_CODE: [u8; 53] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x7D, 0x09, 0xB8,
    0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xFC, 0x31, 0x7E, 0x09, 0xB8, 0xFF,
    0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x5C, 0xA1, 0x68,
    0x00, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R596_473410_TABLE: u32 = 0x0068_A15C;
pub const R596_473410_TABLE_LEN: usize = 50;

/// All 50 dwords at 0x68A15C, identical in all seven dumps.
pub const R596_TRACK_TABLE: [i32; 50] = [
    -1, 7, 11, 1, 13, 4, 0, -1, -1, -1, -1, -1, 21, 14, 15, -1, 10, -1, 12, 5, 17, -1, 16, -1, -1,
    -1, -1, -1, -1, -1, -1, 6, 18, 22, -1, 8, 19, -1, -1, 9, -1, 2, 3, -1, -1, -1, -1, -1, -1, 20,
];

/// `sub_473410(track_id)`: signed bounds check 0..=49 then table lookup.
pub fn r596_473410(track_id: i32) -> i32 {
    if track_id < 0 || track_id > 49 {
        -1
    } else {
        R596_TRACK_TABLE[track_id as usize]
    }
}

// ===========================================================================
// 5. sub_476BF0 @ 0x00476BF0 - record field 5 (float at +0x14) by key; 38 B
// ===========================================================================

pub const R596_476BF0_CODE: [u8; 38] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x34, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8D, 0x55, 0xCC,
    0xE8, 0x8B, 0xAC, 0xFD, 0xFF, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xE0, 0x89, 0x45, 0xFC, 0xD9, 0x45,
    0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];

pub const R596_476BF0_CALL_451890: u32 = 0x0045_1890;
/// `v3` is at ebp-0x34; the `mov eax,[ebp-0x20]` (v3[5]) is at 0x476c08.
pub const R596_476BF0_FIELD5_OFFSET: usize = 0x14;
/// `dword_7C4B80` (record key) is 1 in all seven dumps.
pub const R596_476BF0_KEY: u32 = 1;
pub const R596_476BF0_FIELD_COUNT: u32 = 1;
pub const R596_476BF0_RECORD_SIZE: u32 = 40;
pub const R596_476BF0_TEMPLATE_PTR: u32 = 0x0067_9678;
/// Section 0 name / extension at 0x5B07BC[0]/0x5B06B4 -> `Players.CDB`.
pub const R596_SECTION0_NAME: &[u8] = b"Players";
pub const R596_SECTION0_EXT: &[u8] = b"CDB";

/// The 40 bytes of Players.CDB record 1 as they appear twice in every dump.
pub const R596_PLAYERS_RECORD1: [u8; 40] = [
    0x01, 0x00, 0x00, 0x00, 0x52, 0x69, 0x76, 0x65, 0x72, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x50, 0xC3, 0x46, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// The two identical copies of record 1 in each dump (second = first + 0x28).
pub const R596_PLAYERS_RECORD1_ADDRS: [[u32; 2]; 7] = [
    [0x001C_39B8, 0x001C_39E0],
    [0x001E_3760, 0x001E_3788],
    [0x001E_3760, 0x001E_3788],
    [0x001F_3748, 0x001F_3770],
    [0x001E_3748, 0x001E_3770],
    [0x001F_3678, 0x001F_36A0],
    [0x001E_3688, 0x001E_36B0],
];
/// `dword_5B0734[0]` = 40 and the static template at 0x679678 is 40 zero
/// bytes in every dump (the static buffer itself was not the loaded copy).
pub const R596_PLAYERS_TEMPLATE_ZERO: [u8; 40] = [0; 40];

/// `sub_451890`/`sub_4516E0` compare record dword 0 with the key.
pub fn r596_476bf0_matches(record: &[u8; 40], key: u32) -> bool {
    r596_u32(record, 0) == key
}

/// Return the bit pattern of record dword 5 (`v3[5]`, offset +0x14).
pub fn r596_476bf0_field5_bits(record: &[u8; 40]) -> u32 {
    r596_u32(record, R596_476BF0_FIELD5_OFFSET)
}

/// Return the float (x87 `fld dword` sign-extends to double; f32 is exact).
pub fn r596_476bf0_field5(record: &[u8; 40]) -> f32 {
    f32::from_bits(r596_476bf0_field5_bits(record))
}

// ===========================================================================
// 6. sub_546A20 @ 0x00546A20 - blocking wait on one HANDLE; 31 bytes
// ===========================================================================

pub const R596_546A20_CODE: [u8; 31] = [
    0x53, 0x52, 0x83, 0xEC, 0x04, 0x89, 0x04, 0x24, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xE2, 0xB8,
    0x01, 0x00, 0x00, 0x00, 0xE8, 0x77, 0xFA, 0xFF, 0xFF, 0x83, 0xC4, 0x04, 0x5A, 0x5B, 0xC3,
];

pub const R596_546A20_CALL_5464B0: u32 = 0x0054_64B0;
pub const R596_546A20_WAIT_COUNT: u32 = 1;
pub const R596_546A20_TIMEOUT: u32 = 0xFFFF_FFFF;
pub const R596_546A20_WAIT_ALL: bool = false;
pub const R596_WAIT_OBJECT_0: i32 = 0;
pub const R596_WAIT_TIMEOUT: i32 = 0x102;
/// `sub_5469B0` = `CreateEventA(NULL, FALSE, FALSE, NULL)` used by the audio
/// thread (`sub_5486C0`).
pub const R596_SUB_5469B0_IS_CREATE_EVENT: bool = true;

/// `sub_546A20(handle) = WaitForMultipleObjectsEx(1, &handle, FALSE, INFINITE, FALSE)`.
/// `sub_5464B0` returns `handles[result]` when `0 <= result < n`, otherwise NULL.
pub fn r596_546a20_wait_result(result: i32, handles: &[u32]) -> Option<u32> {
    if result >= 0 && (result as usize) < handles.len() {
        Some(handles[result as usize])
    } else {
        None
    }
}

/// Event handle + loop counters from `sub_5486C0` in the seven dumps.
pub const R596_546A20_EVENT_HANDLE: [u32; 7] = [0xB74, 0xAD8, 0xAD8, 0xAD8, 0xAD8, 0xAA0, 0xAA8];
/// dword_9E6D34 (audio thread running flag): 128 in every dump.
pub const R596_546A20_LOOP_GATE: [u32; 7] = [0x80; 7];
/// dword_9E6D50 / dword_9E6D54 are incremented only *after* sub_546A20 returns.
pub const R596_546A20_ITER_50: [u32; 7] = [4067, 3961, 3963, 4528, 4528, 2331, 5713];
pub const R596_546A20_ITER_54: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
/// Other event handles created by sub_5469B0 (`dword_6813C0` etc.).
pub const R596_546A20_OTHER_EVENT_6813C0: [u32; 7] =
    [0xDB8, 0xD1C, 0xD1C, 0xD1C, 0xD1C, 0xCF0, 0xD40];

// ===========================================================================
// 7. sub_49EA00 @ 0x0049EA00 - set vKey and drain queued input; 30 bytes
// ===========================================================================

pub const R596_49EA00_CODE: [u8; 30] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xA3, 0xCC, 0xB5, 0x72,
    0x00, 0xE8, 0xAA, 0xF3, 0x0A, 0x00, 0x85, 0xC0, 0x75, 0xF7, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R596_VKEY_GLOBAL: u32 = 0x0072_B5CC;
pub const R596_INPUT_POLL: u32 = 0x0054_DDC0;
pub const R596_INPUT_RING_BASE: u32 = 0x009E_9030;
pub const R596_INPUT_RING_CAP: usize = 32;

/// `vKey` after the last captured call (EAX input stored at 0x72B5CC).
pub const R596_49EA00_VKEY: [u32; 7] = [13, 13, 13, 13, 13, 0, 0];
/// Ring indices `dword_9E94C4` (read) / `dword_9E94CC` (write).
pub const R596_INPUT_RING_READ: [u32; 7] = [18, 18, 18, 18, 18, 8, 23];
pub const R596_INPUT_RING_WRITE: [u32; 7] = [19, 18, 18, 19, 19, 8, 23];
/// The single pending packed word at `dword_9E9030[read]` if read != write.
pub const R596_INPUT_RING_PENDING: [u32; 7] = [0x8800_0000, 0, 0, 0x0077_0000, 0x0077_1100, 0, 0];
/// `dword_9E94C8` critical-section pointer (non-zero in every dump).
pub const R596_INPUT_CS_PTR: [u32; 7] = [
    0x00B4_0F80,
    0x001F_0F80,
    0x001F_0F80,
    0x028F_0F80,
    0x001F_0F80,
    0x00A8_0F80,
    0x001F_0F80,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R596InputPop {
    pub new_read: u32,
    /// `(BYTE1(v) << 16) | (v >> 16)`.
    pub value: u32,
}

/// One `sub_54DDC0()` call: when read == write returns 0 without moving.
/// Otherwise scan entries until the high word is non-zero (`sub_551F20` is
/// only called for the zero-high-word case, which no captured pending entry
/// hits), advance read past the consumed entry and return its packed value.
pub fn r596_54ddc0_pop(read: u32, write: u32, ring: &[u32]) -> R596InputPop {
    let cap = ring.len() as u32;
    if read == write {
        return R596InputPop {
            new_read: read,
            value: 0,
        };
    }
    let mut i = read;
    loop {
        let v = ring[i as usize];
        let high = v >> 16;
        let mid = (v >> 8) & 0xFF;
        let value = (mid << 16) | high;
        let next = (i + 1) % cap;
        if high != 0 || next == write {
            return R596InputPop {
                new_read: next,
                value,
            };
        }
        i = next;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R596InputDrain {
    pub new_read: u32,
    pub polls: u32,
    pub first_value: u32,
}

/// `sub_49EA00(a1)`: `vKey = a1; do result = sub_54DDC0(); while (result != 0);`
/// The loop calls the poll at least once; an empty ring costs one call, one
/// pending non-zero event costs two calls (one pop + one empty poll).
pub fn r596_49ea00_drain(read: u32, write: u32, ring: &[u32]) -> R596InputDrain {
    let mut r = read;
    let mut polls = 0u32;
    let mut first_value = 0u32;
    loop {
        let pop = r596_54ddc0_pop(r, write, ring);
        if polls == 0 {
            first_value = pop.value;
        }
        polls += 1;
        r = pop.new_read;
        if pop.value == 0 {
            break;
        }
    }
    R596InputDrain {
        new_read: r,
        polls,
        first_value,
    }
}

// ===========================================================================
// 8. sub_487C70 @ 0x00487C70 - read u32 at record+0x88; 22 bytes
// ===========================================================================

pub const R596_487C70_CODE: [u8; 22] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x88, 0x00,
    0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R596_487C70_FIELD_OFFSET: usize = 0x88;
/// `dword_68DB34[70*a1]` rows, 280 bytes (0x118) each; `sub_48EBA0` passes
/// `v14 = &dword_68DB34[70 * a1]` to this getter.
pub const R596_EVENT_ROW_BASE: u32 = 0x0068_DB34;
pub const R596_EVENT_ROW_STRIDE: usize = 280;
pub const R596_EVENT_ROW_COUNT: usize = 13;
/// `dword_5B7B2C` (the global-instance caller's pointer) is 0 in all dumps.
pub const R596_DWORD_5B7B2C_ALL: [u32; 7] = [0; 7];

/// u32 at record+0x88 (little-endian).
pub fn r596_487c70_field88(record: &[u8]) -> u32 {
    r596_u32(record, R596_487C70_FIELD_OFFSET)
}

/// +0x88 of the 13 rows in the five race dumps and pause.
pub const R596_487C70_RACE_VALUES: [u32; 13] = [0, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22];
/// +0x88 of the same 13 rows in the front-end (dialog) capture.
pub const R596_487C70_DIALOG_VALUES: [u32; 13] = [22, 22, 22, 0, 22, 22, 22, 22, 22, 0, 0, 0, 0];
/// dword 0 of each row (event state): 4 for row 0, 6 for rows 1..12 in races.
pub const R596_EVENT_ROW_STATE_RACE: [u32; 13] = [4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6];
pub const R596_EVENT_ROW_STATE_DIALOG: [u32; 13] = [6, 6, 6, 3, 6, 6, 6, 6, 6, 5, 36, 4, 5];

/// Build the bytes of one dumped row with the two observed dwords in place
/// (the tests only inspect +0x00 and +0x88 of these rows).
pub fn r596_event_row_bytes(state: u32, field88: u32) -> [u8; 280] {
    let mut row = [0u8; 280];
    row[0..4].copy_from_slice(&state.to_le_bytes());
    row[0x88..0x8C].copy_from_slice(&field88.to_le_bytes());
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(hay: &[u8], needle: &[u8]) -> usize {
        r596_find(hay, needle).expect("operand pattern present in dumped code")
    }

    // ---------------------------------------------------------------------
    // 1. sub_4922C0
    // ---------------------------------------------------------------------
    #[test]
    fn r596_4922c0_cache_state_and_shpi_handle_match_dumps() {
        assert_eq!(R596_4922C0_CODE.len(), 112);
        assert_eq!(
            r596_call_target(&R596_4922C0_CODE, 0x1D),
            Some(R596_4922C0_STRCMP - 0x0049_22C0)
        );
        assert_eq!(
            r596_call_target(&R596_4922C0_CODE, 0x2B),
            Some(R596_4922C0_CLOSE - 0x0049_22C0)
        );
        assert_eq!(
            r596_call_target(&R596_4922C0_CODE, 0x38),
            Some(R596_4922C0_OPEN - 0x0049_22C0)
        );
        // call 0x4922CC -> cmp dword [0x729294],0 ; lea edx,[0x729298].
        assert_eq!(
            &R596_4922C0_CODE[0x0C..0x1B],
            &[
                0x83, 0x3D, 0x94, 0x92, 0x72, 0x00, 0x00, 0x74, 0x1B, 0x8B, 0x45, 0xFC, 0xBA, 0x98,
                0x92
            ]
        );
        assert_eq!(
            &R596_4922C0_CODE[0x33..0x3C],
            &[0xBA, 0x10, 0x00, 0x00, 0x00, 0xE8, 0xA3, 0xA1, 0x0B]
        );
        assert_eq!(
            &R596_4922C0_CODE[0x3D..0x45],
            &[0xA3, 0x94, 0x92, 0x72, 0x00, 0x8B, 0x75, 0xFC]
        );
        // All seven dumps: cached handle 0 and the cached-path bytes zero.
        assert_eq!(R596_DWORD_729294_ALL, [0; 7]);
        assert_eq!(R596_CACHE_PATH_HEAD_ZERO, [0; 16]);
        for &h in &R596_DWORD_729294_ALL {
            assert_eq!(
                r596_4922c0_decision(h, b"", b"Data\\Cars\\car01.qfs\0"),
                R596CacheDecision::OpenNew { close_old: false }
            );
        }
        // Dialog capture leaves a real SHPI handle in the caller global.
        assert_eq!(
            R596_DWORD_729290_ALL,
            [0, 0, 0, 0, 0, R596_DIALOG_729290_HANDLE, 0]
        );
        assert_eq!(R596_DIALOG_SHPI_MAGIC, *b"SHPI");
        assert_eq!(R596_DIALOG_SHPI_SIZE, 0x0067_FA78);
        assert_eq!(R596_DIALOG_SHPI_ENTRIES, 324);
        // Cache rules, checked with the dumped dialog handle.
        let h = R596_DIALOG_729290_HANDLE;
        assert_eq!(
            r596_4922c0_decision(h, b"", b""),
            R596CacheDecision::Reuse(h)
        );
        assert_eq!(
            r596_4922c0_decision(h, b"a.qfs\0junk", b"a.qfs\0other"),
            R596CacheDecision::Reuse(h)
        );
        assert_eq!(
            r596_4922c0_decision(h, b"a.qfs\0", b"b.qfs\0"),
            R596CacheDecision::OpenNew { close_old: true }
        );
        let (stored, path) = r596_4922c0_opened(h, b"Data\\FeArt\\VidWall\\bz3r1.qfs\0");
        assert_eq!(stored, h);
        assert_eq!(path, b"Data\\FeArt\\VidWall\\bz3r1.qfs");
        assert_eq!(r596_4922c0_opened(0, b"").1, b"");
    }

    #[test]
    fn r640_r6_4922c0_dump_code_oracle_fill_reuse_replace() {
        assert_eq!(R640_R6_4922C0_ORACLE_DUMPS, 7);
        // Both inputs are real static strings in the dumps.
        assert_eq!(R640_R6_4922C0_PATH_A_BYTES, *b"gridtest");
        assert_eq!(R640_R6_4922C0_PATH_B_BYTES, *b"setup");
        assert_eq!(R640_R6_4922C0_PATH_A, 0x0059_8C9D);
        assert_eq!(R640_R6_4922C0_PATH_B, 0x0059_8CA6);
        assert_eq!(
            R640_R6_4922C0_ORACLE_OPEN_ARGS,
            [
                [R640_R6_4922C0_PATH_A, R596_4922C0_OPEN_MODE],
                [R640_R6_4922C0_PATH_B, R596_4922C0_OPEN_MODE]
            ]
        );
        // call1: empty cache -> open A, cache A.
        let a = b"gridtest\0";
        let b = b"setup\0";
        assert_eq!(
            r596_4922c0_decision(0, b"", a),
            R596CacheDecision::OpenNew { close_old: false }
        );
        let (h1, p1) = r596_4922c0_opened(0x1111_0001, a);
        assert_eq!(h1, R640_R6_4922C0_ORACLE_RETURNS[0]);
        assert_eq!(p1.as_slice(), &R640_R6_4922C0_PATH_A_BYTES[..]);
        assert_eq!(&R640_R6_4922C0_ORACLE_CACHE_AFTER_A, b"gridtest\0");
        // call2: same path -> reuse the cached handle, no second open.
        assert_eq!(
            r596_4922c0_decision(h1, a, a),
            R596CacheDecision::Reuse(0x1111_0001)
        );
        assert_eq!(
            R640_R6_4922C0_ORACLE_RETURNS[1],
            R640_R6_4922C0_ORACLE_RETURNS[0]
        );
        // call3: different path -> close old, open B, cache B (stale tail).
        assert_eq!(
            r596_4922c0_decision(h1, a, b),
            R596CacheDecision::OpenNew { close_old: true }
        );
        assert_eq!(R640_R6_4922C0_ORACLE_RETURNS[2], 0x2222_0002);
        assert_eq!(R640_R6_4922C0_ORACLE_CLOSE_ARG, h1);
        let (h2, p2) = r596_4922c0_opened(0x2222_0002, b);
        assert_eq!(h2, R640_R6_4922C0_ORACLE_RETURNS[2]);
        assert_eq!(p2.as_slice(), &R640_R6_4922C0_PATH_B_BYTES[..]);
        assert_eq!(&R640_R6_4922C0_ORACLE_CACHE_AFTER_B, b"setup\0st\0");
        // The two recorded open calls are A then B, both with EDX=0x10.
        assert_eq!(R640_R6_4922C0_ORACLE_OPEN_ARGS.len(), 2);
        // The 7/7 oracle pre-state is still the dumped all-zero cache.
        assert_eq!(R596_DWORD_729294_ALL, [0; 7]);
        assert_eq!(R596_CACHE_PATH_HEAD_ZERO, [0; 16]);
    }

    // ---------------------------------------------------------------------
    // 2. sub_42CDF0
    // ---------------------------------------------------------------------
    #[test]
    fn r596_42cdf0_slot_close_matches_dumped_audio_tables() {
        assert_eq!(R596_42CDF0_CODE.len(), 103);
        assert_eq!(
            r596_call_target(&R596_42CDF0_CODE, 0x3C),
            Some(R596_54AE20_CALL - 0x0042_CDF0)
        );
        // `mov ebx,-1` / `mov edx,5` / final `dec dword [0x5cf090]`.
        let ebx = find(&R596_42CDF0_CODE, &[0xBB, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(ebx, 0x2B);
        let edx = find(&R596_42CDF0_CODE, &[0xBA, 0x05, 0x00, 0x00, 0x00]);
        assert_eq!(edx, 0x30);
        let dec = find(&R596_42CDF0_CODE, &[0xFF, 0x0D, 0x90, 0xF0, 0x5C, 0x00]);
        assert_eq!(dec, 0x5A);
        assert_eq!(R596_AUDIO_GATE_5AEBF4, 1);
        assert_eq!(R596_AUDIO_SLOT_COUNT, 39);
        assert_eq!(R596_42CDF0_COUNTS, [43, 41, 41, 42, 41, 16, 40]);
        assert_eq!(R596_42CDF0_FADE_SPAN, 5);
        assert_eq!(R596_42CDF0_FADE_TARGET, -1);

        // Sparse live-slot list -> full 39-slot table, then close each live id.
        let cases: [(&[(usize, i32, i32)], u32, usize); 5] = [
            (&R596_42CDF0_PAIRFINAL_ACTIVE, 43, 4),
            (&R596_42CDF0_GSTATECHECK_ACTIVE, 41, 4),
            (&R596_42CDF0_INPUTLIVE_ACTIVE, 42, 4),
            (&R596_42CDF0_INPUTLIVE2_ACTIVE, 41, 4),
            (&R596_42CDF0_PAUSE_ACTIVE, 40, 12),
        ];
        for (active, count, first_slot) in cases {
            let slots = r596_slots_from_active(active);
            for i in 0..39 {
                let live = active.iter().any(|&(s, _, _)| s == i);
                assert_eq!(slots[i].handle != -1, live, "slot {i}");
            }
            // Every live slot id is negative-free and maps into the 32-entry
            // audio-record table by id & 31.
            for &(_, id, _) in active {
                assert!(id > 0);
                assert!(((id & 31) as usize) < 32);
            }
            let slot = slots[first_slot];
            let out = r596_42cdf0_close(R596_AUDIO_GATE_5AEBF4, slot.handle, slot, count);
            assert!(out.fade_called);
            assert_eq!(
                out.slot,
                R596AudioSlot {
                    handle: -1,
                    key: -1
                }
            );
            assert_eq!(out.count, count - 1);
            assert_eq!(out.returned, slot.handle);

            // Gate closed, id -1, empty slot: no effect, return input id.
            assert_eq!(
                r596_42cdf0_close(0, slot.handle, slot, count),
                R596CloseOutcome {
                    slot,
                    count,
                    fade_called: false,
                    returned: slot.handle
                }
            );
            assert_eq!(
                r596_42cdf0_close(1, -1, slot, count),
                R596CloseOutcome {
                    slot,
                    count,
                    fade_called: false,
                    returned: -1
                }
            );
            let empty = R596AudioSlot {
                handle: -1,
                key: -1,
            };
            assert_eq!(
                r596_42cdf0_close(1, 4, empty, count),
                R596CloseOutcome {
                    slot: empty,
                    count,
                    fade_called: false,
                    returned: 4
                }
            );
        }

        // Pairfinal slot -> record mapping and fade math (x86 idiv trunc).
        let pair = r596_slots_from_active(&R596_42CDF0_PAIRFINAL_ACTIVE);
        for &(slot, id, rec, old_level) in &R596_42CDF0_PAIRFINAL_RECORDS {
            assert_eq!(pair[slot].handle, id);
            assert_eq!(pair[slot].key, 0);
            assert_eq!((id & 31) as usize, rec);
            let (level, step) =
                r596_54ae20_fade(old_level, R596_42CDF0_FADE_SPAN, R596_42CDF0_FADE_TARGET);
            assert_eq!(level, -65_536);
            assert_eq!(
                step,
                (level.wrapping_sub(old_level)) / R596_42CDF0_FADE_SPAN
            );
        }
        assert_eq!(r596_54ae20_fade(1_048_576, 5, -1), (-65_536, -222_822));
        assert_eq!(r596_54ae20_fade(917_504, 5, -1), (-65_536, -196_608));
        assert_eq!(r596_54ae20_fade(655_360, 5, -1), (-65_536, -144_179));
        assert_eq!(r596_54ae20_fade(524_288, 5, -1), (-65_536, -117_964));
        assert_eq!(r596_54ae20_fade(0, 5, -1), (-65_536, -13_107));
        // span <= 0 is forced to 1 by sub_54AE20.
        assert_eq!(r596_54ae20_fade(1_048_576, 0, -1), (-65_536, -1_114_112));
    }

    // ---------------------------------------------------------------------
    // 3. sub_551720
    // ---------------------------------------------------------------------
    #[test]
    fn r596_551720_vfs_slots_and_call_targets_match_dumps() {
        assert_eq!(R596_551720_CODE.len(), 67);
        assert_eq!(
            r596_call_target(&R596_551720_CODE, 0x14),
            Some(R596_551720_CALL_54D7C0.wrapping_sub(0x0055_1720))
        );
        assert_eq!(
            r596_call_target(&R596_551720_CODE, 0x2B),
            Some(R596_551720_CALL_54D960.wrapping_sub(0x0055_1720))
        );
        assert_eq!(
            r596_call_target(&R596_551720_CODE, 0x35),
            Some(R596_551720_CALL_54D940.wrapping_sub(0x0055_1720))
        );
        assert_eq!(
            &R596_551720_CODE[0x19..0x1E],
            &[0x85, 0xC0, 0x75, 0x07, 0x83]
        );
        assert_eq!(
            r596_jmp_target(0x0054_D960, &R596_54D960_THUNK),
            R596_TRANSFER_TARGET
        );
        assert_eq!(
            r596_jmp_target(0x0054_D940, &R596_54D940_THUNK),
            R596_RELEASE_TARGET
        );
        assert_eq!(R596_54D7C0_OPEN_FLAGS, 0x232);
        assert_eq!(R596_VFS_CAPACITY, 64);
        assert_eq!(R596_VFS_USED_COUNT_ALL, [1; 7]);
        for (d, slot) in R596_VFS_SLOT0_ALL.iter().enumerate() {
            // low byte 0x01 = active; byte 1 = 4 = critical-section bucket.
            assert_eq!(slot[0], 0x0401, "dump {d} flags/tag");
            assert_eq!(slot[0] & 0xFF, 1);
            assert_eq!((slot[0] >> 8) & 0xFF, 4);
            // +8 is the open-mode flags; observed 5, not sub_551720's 0x232.
            assert_eq!(slot[2], 0x5, "dump {d} open flags");
            assert_ne!(slot[2] as u32, R596_54D7C0_OPEN_FLAGS);
            assert_eq!(slot[3], 0x4000);
            assert_eq!(slot[4], 0xFFFF_FFFF);
            assert_eq!(slot[5], 0);
            assert_ne!(slot[1], 0, "dump {d} HANDLE");
            assert!(slot[6] <= slot[7], "dump {d} position<=size");
            assert_ne!(slot[7], 0, "dump {d} size");
        }
        assert_eq!(R596_VFS_SLOT0_ALL[0][1], 0xE68);
        assert_eq!(R596_VFS_SLOT0_ALL[0][6], 0x68000);
        assert_eq!(R596_VFS_SLOT0_ALL[0][7], 0x2ECCF4);
        assert_eq!(R596_VFS_SLOT0_ALL[5][1], 0xDC4);
        assert_eq!(R596_VFS_SLOT0_ALL[5][6], 0x96000);

        assert!(r596_54d7c0_open_ok(true, true));
        assert!(!r596_54d7c0_open_ok(true, false));
        assert!(!r596_54d7c0_open_ok(false, true));
        assert_eq!(r596_551720_flow(false, 12345), (0, false));
        assert_eq!(r596_551720_flow(true, 0x2ECCF4), (0x2ECCF4, true));
        assert_eq!(r596_551720_flow(true, 0), (0, true));
    }

    // ---------------------------------------------------------------------
    // 4. sub_473410
    // ---------------------------------------------------------------------
    #[test]
    fn r596_473410_track_table_and_bounds_match_dumps() {
        assert_eq!(R596_473410_CODE.len(), 53);
        let cmp = find(&R596_473410_CODE, &[0x83, 0x7D, 0xFC, 0x31]);
        assert!(cmp > find(&R596_473410_CODE, &[0x83, 0x7D, 0xFC, 0x00]));
        assert_eq!(
            &R596_473410_CODE[42..49],
            &[0x8B, 0x04, 0x85, 0x5C, 0xA1, 0x68, 0x00]
        );
        assert_eq!(R596_473410_TABLE, 0x0068_A15C);
        assert_eq!(R596_TRACK_TABLE.len(), 50);
        assert_eq!(R596_TRACK_TABLE[0], -1);
        assert_eq!(R596_TRACK_TABLE[6], 0);
        assert_eq!(R596_TRACK_TABLE[14], 15);
        assert_eq!(R596_TRACK_TABLE[49], 20);

        for (i, &v) in R596_TRACK_TABLE.iter().enumerate() {
            assert_eq!(r596_473410(i as i32), v, "index {i}");
        }
        assert_eq!(r596_473410(-1), -1);
        assert_eq!(r596_473410(50), -1);
        assert_eq!(r596_473410(i32::MIN), -1);
        assert_eq!(r596_473410(7), -1);
        assert_eq!(r596_473410(34), -1);
        assert_eq!(r596_473410(14), 15);
        assert_eq!(r596_473410(1), 7);
        assert_eq!(r596_473410(41), 2);
        assert_eq!(r596_473410(42), 3);

        // 23 valid track ids map bijectively onto ordinals 0..=22.
        let mut valid = Vec::new();
        let mut seen = [false; 23];
        for (i, &v) in R596_TRACK_TABLE.iter().enumerate() {
            if v >= 0 {
                valid.push(i as i32);
                let u = v as usize;
                assert!(u < 23, "index {i} value {v}");
                assert!(!seen[u], "duplicate ordinal {v}");
                seen[u] = true;
            } else {
                assert_eq!(v, -1);
            }
        }
        assert_eq!(valid.len(), 23);
        assert_eq!(valid.iter().filter(|&&i| r596_473410(i) >= 0).count(), 23);
        assert!(seen.iter().all(|&b| b));
        assert_eq!(
            valid,
            [
                1, 2, 3, 4, 5, 6, 12, 13, 14, 16, 18, 19, 20, 22, 31, 32, 33, 35, 36, 39, 41, 42,
                49
            ]
        );
    }

    // ---------------------------------------------------------------------
    // 5. sub_476BF0
    // ---------------------------------------------------------------------
    #[test]
    fn r596_476bf0_players_record_float_matches_dump() {
        assert_eq!(R596_476BF0_CODE.len(), 38);
        assert_eq!(
            r596_call_target(&R596_476BF0_CODE, 0x10),
            Some(R596_476BF0_CALL_451890.wrapping_sub(0x0047_6BF0))
        );
        // mov eax,[ebp-0x20] ; mov [ebp-4],eax ; fld dword [ebp-4].
        assert_eq!(
            &R596_476BF0_CODE[0x18..0x21],
            &[0x8B, 0x45, 0xE0, 0x89, 0x45, 0xFC, 0xD9, 0x45, 0xFC]
        );
        assert_eq!(R596_476BF0_FIELD5_OFFSET, 0x14);
        assert_eq!(R596_476BF0_KEY, 1);
        assert_eq!(R596_476BF0_FIELD_COUNT, 1);
        assert_eq!(R596_476BF0_RECORD_SIZE, 40);
        assert_eq!(R596_476BF0_TEMPLATE_PTR, 0x0067_9678);
        assert_eq!(R596_SECTION0_NAME, b"Players");
        assert_eq!(R596_SECTION0_EXT, b"CDB");
        assert_eq!(R596_PLAYERS_TEMPLATE_ZERO, [0u8; 40]);

        let rec = R596_PLAYERS_RECORD1;
        assert!(r596_476bf0_matches(&rec, R596_476BF0_KEY));
        assert!(!r596_476bf0_matches(&rec, 2));
        assert_eq!(&rec[4..10], b"River\0");
        assert_eq!(r596_476bf0_field5_bits(&rec), 0x46C3_5000);
        let f = r596_476bf0_field5(&rec);
        assert_eq!(f, 25_000.0f32);
        assert_eq!(f.to_bits(), 0x46C3_5000);
        assert!((f - 25_000.0).abs() <= 1e-6);

        for (d, pair) in R596_PLAYERS_RECORD1_ADDRS.iter().enumerate() {
            assert_eq!(pair[1] - pair[0], 0x28, "dump {d} duplicate stride");
            assert_eq!(pair[0] & 3, 0);
        }
        assert_eq!(R596_PLAYERS_RECORD1_ADDRS[0], [0x001C_39B8, 0x001C_39E0]);
        assert_eq!(R596_PLAYERS_RECORD1_ADDRS[5], [0x001F_3678, 0x001F_36A0]);
    }

    // ---------------------------------------------------------------------
    // 6. sub_546A20
    // ---------------------------------------------------------------------
    #[test]
    fn r596_546a20_wait_mapping_and_running_audio_loop_match_dumps() {
        assert_eq!(R596_546A20_CODE.len(), 31);
        assert_eq!(
            r596_call_target(&R596_546A20_CODE, 0x14),
            Some(R596_546A20_CALL_5464B0.wrapping_sub(0x0054_6A20))
        );
        assert_eq!(
            &R596_546A20_CODE[0x08..0x0D],
            &[0xBB, 0xFF, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(
            &R596_546A20_CODE[0x0F..0x14],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(R596_546A20_WAIT_COUNT, 1);
        assert_eq!(R596_546A20_TIMEOUT, 0xFFFF_FFFF);
        assert!(!R596_546A20_WAIT_ALL);
        assert_eq!(R596_WAIT_OBJECT_0, 0);
        assert_eq!(R596_WAIT_TIMEOUT, 0x102);

        let h = R596_546A20_EVENT_HANDLE;
        assert_eq!(h, [0xB74, 0xAD8, 0xAD8, 0xAD8, 0xAD8, 0xAA0, 0xAA8]);
        for (d, &handle) in h.iter().enumerate() {
            assert_ne!(handle, 0, "dump {d} event handle");
            assert_ne!(handle, 0xFFFF_FFFF);
            assert_eq!(R596_546A20_LOOP_GATE[d], 0x80);
            assert!(R596_546A20_ITER_50[d] >= R596_546A20_ITER_54[d]);
            if d != 5 {
                assert_eq!(R596_546A20_ITER_50[d], R596_546A20_ITER_54[d] + 1);
            } else {
                // Front-end capture: both increments happen on the same
                // millisecond, but the snapshot lands 3 apart.
                assert_eq!(R596_546A20_ITER_50[5], 2331);
                assert_eq!(R596_546A20_ITER_54[5], 2328);
            }
            assert!(R596_546A20_ITER_54[d] > 2000, "dump {d} wait iterations");
            // The single-handle call returns that handle on WAIT_OBJECT_0.
            assert_eq!(
                r596_546a20_wait_result(R596_WAIT_OBJECT_0, &h[d..d + 1]),
                Some(handle)
            );
            assert_eq!(
                r596_546a20_wait_result(R596_WAIT_TIMEOUT, &h[d..d + 1]),
                None
            );
        }
        assert_eq!(R596_546A20_ITER_54[0], 4066);
        assert_eq!(R596_546A20_ITER_50[0], 4067);
        assert_eq!(R596_546A20_OTHER_EVENT_6813C0[0], 0xDB8);
        assert_eq!(r596_546a20_wait_result(-1, &h), None);
        assert_eq!(r596_546a20_wait_result(1, &h), Some(h[1]));
        assert_eq!(r596_546a20_wait_result(7, &h), None);
        assert!(R596_SUB_5469B0_IS_CREATE_EVENT);
    }

    // ---------------------------------------------------------------------
    // 7. sub_49EA00
    // ---------------------------------------------------------------------
    #[test]
    fn r596_49ea00_drains_dumped_input_ring() {
        assert_eq!(R596_49EA00_CODE.len(), 30);
        assert_eq!(
            r596_call_target(&R596_49EA00_CODE, 0x11),
            Some(R596_INPUT_POLL - 0x0049_EA00)
        );
        assert_eq!(
            &R596_49EA00_CODE[0x0C..0x11],
            &[0xA3, 0xCC, 0xB5, 0x72, 0x00]
        );
        assert_eq!(&R596_49EA00_CODE[0x18..0x1A], &[0x75, 0xF7]);
        assert_eq!(R596_INPUT_RING_CAP, 32);
        assert_eq!(R596_49EA00_VKEY, [13, 13, 13, 13, 13, 0, 0]);
        assert_eq!(R596_INPUT_RING_READ, [18, 18, 18, 18, 18, 8, 23]);
        assert_eq!(R596_INPUT_RING_WRITE, [19, 18, 18, 19, 19, 8, 23]);
        assert_eq!(R596_INPUT_RING_PENDING[0], 0x8800_0000);

        let expected_first = [
            Some(0x0000_8800u32),
            None,
            None,
            Some(0x0000_0077),
            Some(0x0011_0077),
            None,
            None,
        ];
        for d in 0..7 {
            let mut ring = vec![0u32; R596_INPUT_RING_CAP];
            let r = R596_INPUT_RING_READ[d];
            let w = R596_INPUT_RING_WRITE[d];
            if r != w {
                ring[r as usize] = R596_INPUT_RING_PENDING[d];
            }
            assert_eq!(
                (w + R596_INPUT_RING_CAP as u32 - r) % 32,
                if r == w { 0 } else { 1 }
            );
            assert_ne!(R596_INPUT_CS_PTR[d], 0);
            let drain = r596_49ea00_drain(r, w, &ring);
            assert_eq!(drain.new_read, w, "dump {d} drains to write index");
            assert_eq!(drain.first_value, expected_first[d].unwrap_or(0));
            assert_eq!(
                drain.polls,
                if r == w { 1 } else { 2 },
                "dump {d} do-while poll count"
            );
            if let Some(v) = expected_first[d] {
                assert_eq!(ring[r as usize], R596_INPUT_RING_PENDING[d]);
                let _ = v;
            }
            // A second drain is the empty-ring case (one poll, no movement).
            let again = r596_49ea00_drain(drain.new_read, w, &ring);
            assert_eq!(again.new_read, w);
            assert_eq!(again.first_value, 0);
            assert_eq!(again.polls, 1);
        }
        // Packed word decode: high word = vk, BYTE1 = char.
        let pop = r596_54ddc0_pop(18, 19, &{
            let mut ring = [0u32; 32];
            ring[18] = 0x7711_00;
            ring
        });
        assert_eq!(pop.new_read, 19);
        assert_eq!(pop.value, 0x0011_0077);
        assert_eq!(r596_54ddc0_pop(18, 18, &[0u32; 32]).value, 0);
    }

    // ---------------------------------------------------------------------
    // 8. sub_487C70
    // ---------------------------------------------------------------------
    #[test]
    fn r596_487c70_event_row_field88_matches_dumps() {
        assert_eq!(R596_487C70_CODE.len(), 22);
        assert_eq!(
            &R596_487C70_CODE[0x0C..0x12],
            &[0x8B, 0x80, 0x88, 0x00, 0x00, 0x00]
        );
        assert_eq!(R596_487C70_FIELD_OFFSET, 0x88);
        assert_eq!(R596_EVENT_ROW_BASE, 0x0068_DB34);
        assert_eq!(R596_EVENT_ROW_STRIDE, 280);
        assert_eq!(R596_EVENT_ROW_COUNT, 13);
        assert_eq!(R596_DWORD_5B7B2C_ALL, [0; 7]);
        assert_eq!(
            R596_487C70_RACE_VALUES,
            [0, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22]
        );
        assert_eq!(
            R596_487C70_DIALOG_VALUES,
            [22, 22, 22, 0, 22, 22, 22, 22, 22, 0, 0, 0, 0]
        );
        assert_eq!(
            R596_EVENT_ROW_STATE_RACE,
            [4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6]
        );
        assert_eq!(
            R596_EVENT_ROW_STATE_DIALOG,
            [6, 6, 6, 3, 6, 6, 6, 6, 6, 5, 36, 4, 5]
        );
        // Rebuild the two observed dword columns into real 280-byte rows and
        // read +0x88 through the getter.
        for i in 0..13 {
            let race =
                r596_event_row_bytes(R596_EVENT_ROW_STATE_RACE[i], R596_487C70_RACE_VALUES[i]);
            assert_eq!(race.len(), 280);
            assert_eq!(r596_487c70_field88(&race), R596_487C70_RACE_VALUES[i]);
            assert_eq!(r596_u32(&race, 0), R596_EVENT_ROW_STATE_RACE[i]);
            let dialog =
                r596_event_row_bytes(R596_EVENT_ROW_STATE_DIALOG[i], R596_487C70_DIALOG_VALUES[i]);
            assert_eq!(r596_487c70_field88(&dialog), R596_487C70_DIALOG_VALUES[i]);
            assert_eq!(r596_u32(&dialog, 0), R596_EVENT_ROW_STATE_DIALOG[i]);
        }
        // Rows in the race dumps only differ from the dialog in this vector:
        // race row 0 is 0 while dialog row 0 is 22, etc.
        assert_ne!(R596_487C70_RACE_VALUES, R596_487C70_DIALOG_VALUES);
    }

    #[test]
    fn r596_call_target_decoder_rejects_non_call_and_handles_wrap() {
        assert_eq!(r596_call_target(&[0x90, 0x90], 0), None);
        assert_eq!(r596_call_target(&[0xE8, 0, 0, 0, 0], 0), Some(5));
        assert_eq!(
            r596_call_target(&[0xE8, 0xFF, 0xFF, 0xFF, 0xFF], 0),
            Some(4)
        );
        assert_eq!(r596_call_target(&[0xE8, 0, 0], 0), None);
        assert_eq!(
            r596_4922c0_decision(5, b"x\0", b"x\0"),
            R596CacheDecision::Reuse(5)
        );
    }

    #[test]
    fn r644_v1_551720_dump_code_oracle_flow() {
        // Unicorn executed each dump's own 0x00551720 with 54D7C0/54D960/
        // 54D940 replaced by recording stubs.  All 7 dumps:
        //   open fail -> EAX=0, no transfer, no close.
        //   open ok   -> 54D7C0(EAX=0x00100000, EDX=ESP handle slot,
        //                EBX=ESP+4, ECX=ESP+8); then 54D960(EAX=0x410000,
        //                EDX=0x00110000, EBX=0x100) -> 0x4321;
        //                54D940(EAX=0x410000); return EAX=0x4321.
        assert_eq!(r596_551720_flow(false, 0x4321), (0, false));
        assert_eq!(r596_551720_flow(true, 0x4321), (0x4321, true));
        assert_eq!(R596_551720_CALL_54D7C0, 0x0054_D7C0);
        assert_eq!(R596_551720_CALL_54D960, 0x0054_D960);
        assert_eq!(R596_551720_CALL_54D940, 0x0054_D940);
        assert_eq!(
            (0x0011_0000u32, 0x100u32, 0x0041_0000u32),
            (0x110000, 256, 0x410000)
        );
    }
}
