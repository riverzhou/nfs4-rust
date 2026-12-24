//! Round 599 batch J: eight small retail functions aligned against seven
//! sparse full-process dumps (read through each `*.full.bin.ranges.json`).
//!
//! Dump order used by every array in this module:
//! `pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog_snapshot`, `pause_snapshot`.
//!
//! The module only contains pure models and constant observations; it is not
//! wired into the default engine.  The extraction and independent Python
//! verification live in `build/recon/agent_round599/batch_j/`.

// ===========================================================================
// sub_49AA50 @ 0x0049AA50 -- record-slot index -> 804-byte records.dat record
// ===========================================================================

pub const R599_49AA50_STRIDE: u32 = 804;
pub const R599_49AA50_LAST_INDEX: i32 = 10;
/// `dword_72B3E4` (nonzero in all seven dumps; it is the records buffer base).
pub const R599_49AA50_FLAG_72B3E4: [u32; 7] = [
    0x052F_C0C0,
    0x0296_C0C0,
    0x02A1_C0C0,
    0x0298_C0C0,
    0x0296_C0C0,
    0x0296_C0C0,
    0x028E_C0C0,
];
/// `dword_72B3E8`: heap base whose first dword is the record count.
pub const R599_49AA50_BASE_72B3E8: [u32; 7] = [
    0x052F_E840,
    0x0296_E840,
    0x02A1_E840,
    0x0298_E840,
    0x0296_E840,
    0x0296_E840,
    0x028E_E840,
];
/// `*(u32 *)dword_72B3E8`.
pub const R599_49AA50_COUNT: [u32; 7] = [10, 10, 10, 10, 10, 10, 10];
/// `word_72B3F4[0..11]` (stored at 0x72B3F4 + 2*i, read by an unaligned
/// dword at 0x72B3F2 + 2*i and arithmetic-shifted right by 16).
pub const R599_49AA50_WORDS_72B3F4: [[i16; 11]; 7] = [[0; 11]; 7];
/// First dword of the ten 804-byte records; these are the saved sort ranks.
pub const R599_49AA50_FIRST_DWORDS: [[u32; 10]; 7] = [
    [4, 8, 1, 0, 9, 5, 6, 7, 3, 2],
    [4, 8, 1, 0, 9, 5, 6, 7, 3, 2],
    [4, 8, 1, 0, 9, 5, 6, 7, 3, 2],
    [4, 8, 1, 0, 9, 5, 6, 7, 3, 2],
    [4, 8, 1, 0, 9, 5, 6, 7, 3, 2],
    [3, 8, 1, 0, 9, 5, 6, 7, 2, 4],
    [3, 8, 1, 0, 9, 5, 6, 7, 2, 4],
];
/// `*(u16 *)(record + 0x320)` for the ten records.
pub const R599_49AA50_WORD_320: [[u16; 10]; 7] = [
    [0; 10],
    [0; 10],
    [0; 10],
    [0; 10],
    [0; 10],
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 1],
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 1],
];

/// Pure model of `sub_49AA50`.
///
/// `flag` is `dword_72B3E4` (only its zero/nonzero state matters),
/// `words[i]` is the signed high 16 bits at `0x72B3F2 + 2*i`, `limit` is
/// `*(i32 *)dword_72B3E8` (the observed count, 10), and `base` is
/// `dword_72B3E8`.  The result is the 804-byte record address or zero.
pub fn r599_49aa50(a1: i32, flag: u32, words: &[i16; 11], limit: i32, base: u32) -> Option<u32> {
    if flag == 0 || a1 > R599_49AA50_LAST_INDEX {
        return None;
    }
    // The asm uses a signed `jle` for the upper bound and would read before
    // the word table for negative indices.  Callers only pass 0..=10; keep
    // the helper memory-safe and return None for the unused negative range.
    if a1 < 0 {
        return None;
    }
    let value = i32::from(words[a1 as usize]);
    if value < 0 || value > limit {
        return None;
    }
    Some(
        base.wrapping_add(4)
            .wrapping_add((value as u32).wrapping_mul(R599_49AA50_STRIDE)),
    )
}

// ===========================================================================
// sub_492490 @ 0x00492490 -- case-insensitive screen-name lookup
// ===========================================================================

pub const R599_492490_BASE: u32 = 0x0068_C870;
pub const R599_492490_NAME_PTR_OFFSET: u32 = 0x14;
pub const R599_492490_STRIDE: u32 = 48;
/// `dword_68DB30` in the seven dumps.
pub const R599_492490_COUNT: [u32; 7] = [9, 9, 9, 9, 9, 47, 9];
/// Names reached through `*(0x68C884 + 48*i)` in the six race/pause dumps.
pub const R599_492490_RACE_NAMES: [&str; 9] = [
    "pause", "psaudio", "pscntl1", "pscamera", "psgraph", "pshud1p", "pshud2p", "psdeadz",
    "psforce",
];
/// Names reached through `*(0x68C884 + 48*i)` in `dialog_snapshot`.
pub const R599_492490_DIALOG_NAMES: [&str; 47] = [
    "setup", "mainCR", "main", "mainsplt", "connect", "loadsave", "credits", "options", "Cr_garag",
    "CR_Troph", "Cr_show", "cr_circ", "car1", "location", "opponent", "level", "car2", "rnetlog",
    "ipx", "mainmult", "audio", "control1", "camera", "graphics", "hud", "repair1", "Cr_upgrd",
    "showcase", "compare", "Cr_Stand", "cedbasic", "compare2", "records", "rnetname", "deadzone",
    "force", "audfeed", "funkeys", "hardkeys", "advgrph", "interior", "slides", "rnetmain",
    "rnetloby", "rnetpit", "PlayPan", "CommPan",
];
/// First 12 dwords of entry 0 in the `dialog_snapshot` dump; name ptr is at +5.
pub const R599_492490_ENTRY0_DWORDS: [u32; 12] = [
    0x004A_1460,
    0,
    0x004A_1480,
    0,
    0x004A_14D0,
    0x0059_8CA6,
    0x0001_0000,
    0x0006_0002,
    0x0000_0020,
    0,
    0,
    0x005B_866C,
];

/// The retail `stricmp_` (0x547580) lowers only ASCII A..=Z.
pub fn r599_stricmp_eq(a: &str, b: &str) -> bool {
    let mut x = a.as_bytes().iter().copied();
    let mut y = b.as_bytes().iter().copied();
    loop {
        let ca = x.next().unwrap_or(0);
        let cb = y.next().unwrap_or(0);
        let la = if ca.is_ascii_uppercase() { ca + 32 } else { ca };
        let lb = if cb.is_ascii_uppercase() { cb + 32 } else { cb };
        if la != lb || lb == 0 {
            return la == lb;
        }
    }
}

/// Pure model of `sub_492490`: loop `i < count`, compare the needle against
/// the name pointer at entry `0x68C870 + 48*i` (+0x14), return the entry base
/// byte offset `48*i` on the first case-insensitive match, else `None`.
pub fn r599_492490(needle: &str, names: &[&str], count: u32) -> Option<u32> {
    for (i, name) in names.iter().take(count as usize).enumerate() {
        if r599_stricmp_eq(needle, name) {
            return Some(R599_492490_STRIDE * i as u32);
        }
    }
    None
}

// ===========================================================================
// sub_40A140 @ 0x0040A140 -- driver profile id -> clamped 3-state table value
// ===========================================================================

pub const R599_40A140_LO_7C4D1C: [i32; 7] = [0; 7];
pub const R599_40A140_HI_7C4D20: [i32; 7] = [2; 7];
pub const R599_40A140_TABLE_5ABC88: u32 = 0x005A_BC88;
pub const R599_40A140_TABLE_STRIDE: u32 = 32;
/// First dword of each of the eight 32-byte rows at 0x5ABC88.
pub const R599_40A140_TABLE0: [i32; 8] = [2, 2, 2, 1, 1, 0, 0, 1];
pub const R599_40A140_PROFILE_BASE: u32 = 0x007C_4D64;
pub const R599_40A140_PROFILE_STRIDE: u32 = 0x70;
pub const R599_40A140_PROFILE_ID_OFFSET: u32 = 0x6C;
/// Driver names in the `pairfinal` slot order; the same eight records are
/// permuted between dumps, while each slot's +0x68 field stays 0..=7.
pub const R599_40A140_PROFILE_NAMES: [&str; 8] = [
    "River", "Ace", "Bogey", "Scream", "Bully", "Gotcha", "Sleepy", "Wild 1",
];
/// `*(u32 *)(profile_record + 0x68)`: the slot index of the eight records.
/// (The function itself reads +0x6C, the table index, below.)
pub const R599_40A140_PROFILE_SLOT_INDICES_0X68: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
pub const R599_40A140_RACER_BASE: u32 = 0x0066_1D98;
pub const R599_40A140_RACER_STRIDE: u32 = 0xAD4;
pub const R599_40A140_RACER_PROFILE_PTR_OFFSET: u32 = 0x218;
/// `*(u32 *)(racer + 0x218)` for all 56 dumped racer slots.  The dialog
/// snapshot has all eight pointers zero (no race loaded).
pub const R599_40A140_RACER_PROFILE_PTRS: [[u32; 8]; 7] = [
    [
        0x007C_4D64,
        0x007C_4DD4,
        0x007C_4E44,
        0x007C_4EB4,
        0x007C_4F24,
        0x007C_4F94,
        0x007C_5004,
        0x007C_5074,
    ],
    [
        0x007C_4D64,
        0x007C_4DD4,
        0x007C_4E44,
        0x007C_4EB4,
        0x007C_4F24,
        0x007C_4F94,
        0x007C_5004,
        0x007C_5074,
    ],
    [
        0x007C_4D64,
        0x007C_4DD4,
        0x007C_4E44,
        0x007C_4EB4,
        0x007C_4F24,
        0x007C_4F94,
        0x007C_5004,
        0x007C_5074,
    ],
    [
        0x007C_4D64,
        0x007C_4DD4,
        0x007C_4E44,
        0x007C_4EB4,
        0x007C_4F24,
        0x007C_4F94,
        0x007C_5004,
        0x007C_5074,
    ],
    [
        0x007C_4D64,
        0x007C_4DD4,
        0x007C_4E44,
        0x007C_4EB4,
        0x007C_4F24,
        0x007C_4F94,
        0x007C_5004,
        0x007C_5074,
    ],
    [0; 8],
    [
        0x007C_4D64,
        0x007C_4DD4,
        0x007C_4E44,
        0x007C_4EB4,
        0x007C_4F24,
        0x007C_4F94,
        0x007C_5004,
        0x007C_5074,
    ],
];
/// `*(u32 *)(profile_ptr + 0x6C)` -- each racer's AI driver profile id.  -1
/// marks the zero pointer slots in the dialog snapshot.
pub const R599_40A140_RACER_PROFILE_ID: [[i8; 8]; 7] = [
    [0, 0, 5, 1, 3, 2, 4, 6],
    [0, 6, 4, 5, 0, 3, 1, 2],
    [0, 1, 0, 6, 2, 3, 4, 5],
    [0, 0, 5, 1, 3, 2, 4, 6],
    [0, 5, 3, 4, 6, 0, 1, 2],
    [-1, -1, -1, -1, -1, -1, -1, -1],
    [0, 6, 3, 1, 4, 2, 5, 0],
];

/// Pure clamp of `sub_40A140` (signed compares, inclusive upper bound).
pub fn r599_40a140(raw: i32, lo: i32, hi: i32) -> i32 {
    if raw < lo {
        lo
    } else if raw <= hi {
        raw
    } else {
        hi
    }
}

// ===========================================================================
// sub_4ECA00 @ 0x004ECA00 -- strict mouse-inside-rectangle predicate
// ===========================================================================

/// Mouse coordinates read from `dword_821B30` / `dword_821B34`.
pub const R599_4ECA00_MOUSE_X_821B30: [i32; 7] = [365, 365, 365, 365, 365, 359, 56];
pub const R599_4ECA00_MOUSE_Y_821B34: [i32; 7] = [460, 460, 460, 460, 460, 202, 103];
/// Output flag maintained by caller `sub_460800` (0 in all dumps).
pub const R599_4ECA00_FLAG_6817EC: [u32; 7] = [0; 7];
/// Caller `sub_460800`'s mode dword at 0x729284.
pub const R599_4ECA00_MODE_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
/// Caller `sub_460800`'s rectangle globals `0x6817F0..0x6817FC`.
pub const R599_4ECA00_RECT_6817F0: [[u32; 4]; 7] = [[0; 4]; 7];
/// Fallback rect in `sub_460800` when 0x729284 == 0: (x, y, w, h).
pub const R599_4ECA00_STATIC_RECT_460800: [i32; 4] = [266, 261, 183, 373];

/// Pure model of `sub_4ECA00`.
///
/// Register/stack order in the callee is a1 (left, EAX), a2 (top, EDX),
/// a3 (height, ECX), a4 (width, EBX).  Assembly uses signed `jle` and 32-bit
/// wrapping adds; the returned bool is exactly the strict containment test.
pub fn r599_4eca00(
    mouse_x: i32,
    mouse_y: i32,
    left: i32,
    top: i32,
    height: i32,
    width: i32,
) -> bool {
    mouse_y > top
        && top.wrapping_add(height) > mouse_y
        && mouse_x > left
        && left.wrapping_add(width) > mouse_x
}

// ===========================================================================
// sub_52AD90 @ 0x0052AD90 -- clear ten active 232-byte records
// ===========================================================================

pub const R599_52AD90_BASE: u32 = 0x0089_81C4;
pub const R599_52AD90_STRIDE: u32 = 232;
pub const R599_52AD90_COUNT: usize = 10;
/// First dword of each of the ten records in all seven dumps: all zero.
pub const R599_52AD90_ACTIVE_DWORDS: [[u32; 10]; 7] = [[0; 10]; 7];
/// First eight dwords of record 0 in `pairfinal` (non-zero payload even
/// though the active flag at +0 is zero).
pub const R599_52AD90_RECORD0_DWORDS: [u32; 8] =
    [0, 811_546_196, 1_634_545_202, 100, 0, 2, 3222, 14_570];

/// Pure model of `sub_52AD90`: calls `clear(base + 232*i)` for every nonzero
/// first dword, and always returns 9 (the loop assigns result = i each time).
pub fn r599_52ad90(active: &[u32; 10], base: u32, mut clear: impl FnMut(u32)) -> i32 {
    let mut result = 0;
    for (i, &flag) in active.iter().enumerate() {
        if flag != 0 {
            clear(base.wrapping_add((i as u32).wrapping_mul(R599_52AD90_STRIDE)));
        }
        result = i as i32;
    }
    result
}

// ===========================================================================
// sub_546540 @ 0x00546540 -- one-time main-thread handle / critical section
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R599546540State {
    pub initialized_9e6ca8: u32,
    pub tid_9e6ca4: u32,
    pub hthread_9e6ca0: u32,
    pub critical_section_5c3a24: u32,
}

pub const R599_546540_INITIALIZED_9E6CA8: [u32; 7] = [1; 7];
pub const R599_546540_TID_9E6CA4: [u32; 7] =
    [18_940, 15_452, 18_712, 10_408, 15_120, 26_844, 29_236];
pub const R599_546540_HTHREAD_9E6CA0: [u32; 7] = [1000, 448, 440, 448, 468, 424, 420];
pub const R599_546540_CRITICAL_SECTION_5C3A24: [u32; 7] = [
    0x00B4_0FE0,
    0x001F_0FE0,
    0x001F_0FE0,
    0x028F_0FE0,
    0x001F_0FE0,
    0x00A8_0FE0,
    0x001F_0FE0,
];
pub const R599_546540_POOL_HEAD_5C4750: [u32; 7] = [
    0x00B4_0CE0,
    0x001F_0CE0,
    0x001F_0CE0,
    0x028F_0CE0,
    0x001F_0CE0,
    0x00A8_0D20,
    0x001F_0CE0,
];
/// The six dwords at `*(u32 *)0x5C3A24` in all seven dumps.  This is the
/// initialized critical-section object taken from the 5C4750 pool.
pub const R599_546540_CS_WORDS: [[u32; 6]; 7] =
    [[0xFFFF_FFFF, 0xFFFF_FFFF, 0, 0, 0, 0x0200_07D0]; 7];

/// Pure model of `sub_546540`.
///
/// API order from the disassembly: GetCurrentThreadId, GetCurrentProcess,
/// GetCurrentThread, GetCurrentProcess, DuplicateHandle(source process,
/// source thread, target process, &0x9E6CA0, 0, false, 2), then set the
/// initialized flag and call 0x555490(this) -> 0x5C3A24.
#[allow(clippy::too_many_arguments)]
pub fn r599_546540<GetTid, GetProcess, GetThread, Duplicate, AllocateSection>(
    state: &mut R599546540State,
    this_ecx: u32,
    mut get_tid: GetTid,
    mut get_process: GetProcess,
    mut get_thread: GetThread,
    mut duplicate: Duplicate,
    mut allocate_section: AllocateSection,
) where
    GetTid: FnMut() -> u32,
    GetProcess: FnMut() -> u32,
    GetThread: FnMut() -> u32,
    Duplicate: FnMut(u32, u32, u32, &mut u32, u32, bool, u32),
    AllocateSection: FnMut(u32) -> u32,
{
    if state.initialized_9e6ca8 != 0 {
        return;
    }
    state.tid_9e6ca4 = get_tid();
    let source_process = get_process();
    let source_thread = get_thread();
    let target_process = get_process();
    duplicate(
        source_process,
        source_thread,
        target_process,
        &mut state.hthread_9e6ca0,
        0,
        false,
        2,
    );
    state.initialized_9e6ca8 = 1;
    state.critical_section_5c3a24 = allocate_section(this_ecx);
}

// ===========================================================================
// sub_476B20 @ 0x00476B20 -- build "<label>: <formatted number>" line
// ===========================================================================

pub const R599_476B20_TABLE_7C4B80: [u32; 7] = [1; 7];
pub const R599_476B20_CURRENCY_7C3C10: [u32; 7] = [0; 7];
pub const R599_476B20_NUMBER_BUFFER_VA: u32 = 0x0068_BFA0;
pub const R599_476B20_OUTPUT_VA: u32 = 0x005B_3200;
pub const R599_476B20_FORMAT_VA: u32 = 0x0059_4679;
pub const R599_476B20_FORMAT: &str = "%s: %s";
pub const R599_476B20_NAME_INDEX: u32 = 0x4C;
pub const R599_476B20_MSG_TABLE_PTR_VA: u32 = 0x0089_A34C;
pub const R599_476B20_MSG_OFFSET: u32 = 0x2D43;
pub const R599_476B20_LABEL: &str = "Balance";
pub const R599_476B20_MESSAGE_BASE: [u32; 7] = [
    0x05BA_1A20,
    0x0321_1A20,
    0x032C_1A20,
    0x0323_1A20,
    0x0321_1A20,
    0x0321_1A20,
    0x0319_1A20,
];
pub const R599_476B20_RECORD_VALUE_OFFSET: usize = 20;
/// Round 645 w5: all seven dumps hold the same 81 B `sub_476B20` body.
pub const R599_476B20_CODE_SHA256: &str =
    "a8dceb2e890cc0def3cf942fb59a73aacd614fd8b75ef4ff6cb7c75ce0de2aa5";
pub const R599_476B20_CODE_FNV64: u64 = 0x96D8_87E4_28EC_942A;
/// `byte_68BFA0` is an empty string in all seven dumps.
pub const R599_476B20_NUMBER_BUFFER_DUMP: [&str; 7] = ["", "", "", "", "", "", ""];
/// `aBlarg` (0x5B3200) still holds its placeholder text in all seven dumps.
pub const R599_476B20_OUTPUT_DUMP: [&str; 7] = [
    "Blarg", "Blarg", "Blarg", "Blarg", "Blarg", "Blarg", "Blarg",
];

/// Read the float field at record offset +20 that `sub_476B20` loads with
/// `fld [ebp-0x18]` before calling `sub_49F820`.
pub fn r599_476b20_record_value(record: &[u8; 44]) -> f32 {
    let o = R599_476B20_RECORD_VALUE_OFFSET;
    f32::from_le_bytes([record[o], record[o + 1], record[o + 2], record[o + 3]])
}

/// The final `sprintf_(aBlarg, "%s: %s", label, number_buffer)` result.
pub fn r599_476b20_summary(label: &str, number_text: &str) -> String {
    format!("{label}: {number_text}")
}

/// `sub_49F820` with `dword_7C3C10=0` in 7/7 dumps: `sprintf_(buf, "$%0.0f", v)`.
pub fn r599_476b20_number_text(value: f32) -> String {
    format!("${value:.0}")
}

// ===========================================================================
// sub_5754D0 @ 0x005754D0 -- locked write through COM-port slot pointer
// ===========================================================================

pub const R599_5754D0_LOCK_5C79B0: [u32; 7] = [0; 7];
pub const R599_5754D0_DELAY_5C79AC: [u32; 7] = [0; 7];
/// `dword_A11EB0[0..16]`: all sixteen slot pointers are zero in every dump.
pub const R599_5754D0_SLOTS_A11EB0: [[u32; 16]; 7] = [[0; 16]; 7];
pub const R599_5754D0_SLOT_COUNT: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R5995754D0Outcome {
    /// `dword_5C79B0` is null: the retail code would call
    /// EnterCriticalSection(nullptr) before touching any slot.
    UninitializedLock,
    /// Lock taken, slot pointer null: only unlock runs.
    NoSlot,
    /// Lock taken, slot pointer non-null: write, delay, unlock.
    Wrote,
}

/// Pure model of `sub_5754D0` (void in the decompilation; there is no return
/// value).  The lock/delay/write callbacks make the order observable.
#[allow(clippy::too_many_arguments)]
pub fn r599_5754d0(
    lock_ptr: u32,
    delay_ptr: u32,
    slot_ptr: u32,
    value: u32,
    mut enter: impl FnMut(u32),
    mut write: impl FnMut(u32, u32),
    mut delay: impl FnMut(u32),
    mut leave: impl FnMut(u32),
) -> R5995754D0Outcome {
    if lock_ptr == 0 {
        return R5995754D0Outcome::UninitializedLock;
    }
    enter(lock_ptr);
    if slot_ptr == 0 {
        leave(lock_ptr);
        return R5995754D0Outcome::NoSlot;
    }
    write(slot_ptr, value);
    delay(delay_ptr);
    leave(lock_ptr);
    R5995754D0Outcome::Wrote
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUMPS: usize = 7;

    fn race_names() -> &'static [&'static str; 9] {
        &R599_492490_RACE_NAMES
    }

    #[test]
    fn r599j_49aa50_zero_index_table_maps_every_dumped_slot_to_record_zero() {
        assert_eq!(R599_49AA50_STRIDE, 0x324);
        assert_eq!(R599_49AA50_WORDS_72B3F4, [[0i16; 11]; 7]);
        for d in 0..DUMPS {
            assert_ne!(R599_49AA50_FLAG_72B3E4[d], 0, "dump {d} gate");
            assert_eq!(R599_49AA50_COUNT[d], 10, "dump {d} *base count");
            let base = R599_49AA50_BASE_72B3E8[d];
            for a1 in 0..=10i32 {
                assert_eq!(
                    r599_49aa50(
                        a1,
                        R599_49AA50_FLAG_72B3E4[d],
                        &R599_49AA50_WORDS_72B3F4[d],
                        R599_49AA50_COUNT[d] as i32,
                        base,
                    ),
                    Some(base + 4),
                    "dump {d} slot {a1} returns record 0 (index table all zero)"
                );
            }
            assert_eq!(
                r599_49aa50(
                    11,
                    R599_49AA50_FLAG_72B3E4[d],
                    &R599_49AA50_WORDS_72B3F4[d],
                    R599_49AA50_COUNT[d] as i32,
                    base,
                ),
                None,
                "dump {d} a1=11 rejected by signed jle"
            );
            assert_eq!(
                r599_49aa50(
                    0,
                    0,
                    &R599_49AA50_WORDS_72B3F4[d],
                    R599_49AA50_COUNT[d] as i32,
                    base,
                ),
                None,
                "dump {d} flag zero gate"
            );
            assert_eq!(
                r599_49aa50(
                    0,
                    R599_49AA50_FLAG_72B3E4[d],
                    &R599_49AA50_WORDS_72B3F4[d],
                    R599_49AA50_COUNT[d] as i32,
                    base,
                ),
                Some(R599_49AA50_BASE_72B3E8[d] + 4)
            );
            assert_eq!(
                R599_49AA50_FIRST_DWORDS[d],
                [
                    if d < 5 { 4 } else { 3 },
                    8,
                    1,
                    0,
                    9,
                    5,
                    6,
                    7,
                    if d < 5 { 3 } else { 2 },
                    if d < 5 { 2 } else { 4 }
                ],
                "dump {d} rank dwords at record starts"
            );
            assert_eq!(R599_49AA50_WORD_320[d][0], 0);
        }
        // Nonzero index-table branches, using the dumped count (10) and a
        // dumped base: 804*value + base + 4.  The observed dumps only have
        // index word 0, so these exercise the same formula with synthetic
        // in-range values.
        let base = R599_49AA50_BASE_72B3E8[0];
        let flag = R599_49AA50_FLAG_72B3E4[0];
        let mut words = [0i16; 11];
        words[2] = 7;
        assert_eq!(
            r599_49aa50(2, flag, &words, 10, base),
            Some(base + 4 + 804 * 7)
        );
        words[2] = 10;
        assert_eq!(
            r599_49aa50(2, flag, &words, 10, base),
            Some(base + 4 + 8040)
        );
        words[2] = 11;
        assert_eq!(r599_49aa50(2, flag, &words, 10, base), None);
        words[2] = -1;
        assert_eq!(r599_49aa50(2, flag, &words, 10, base), None);
        // The unaligned read is signed: 0xFFFF in the word is -1.
        assert_eq!(-1i16, i16::from_le_bytes([0xFF, 0xFF]));
    }

    #[test]
    #[allow(clippy::needless_range_loop)]
    fn r599j_492490_all_dumped_screen_names_match_case_insensitively() {
        assert_eq!(R599_492490_STRIDE, 48);
        assert_eq!(R599_492490_NAME_PTR_OFFSET, 0x14);
        assert_eq!(R599_492490_COUNT, [9, 9, 9, 9, 9, 47, 9]);
        assert_eq!(R599_492490_DIALOG_NAMES[0], "setup");
        assert_eq!(R599_492490_DIALOG_NAMES[46], "CommPan");
        assert_eq!(R599_492490_DIALOG_NAMES[2], "main");
        assert_eq!(R599_492490_ENTRY0_DWORDS[5], 0x0059_8CA6); // "setup"
        for d in 0..DUMPS {
            let (names, count): (&[&str], u32) = if d == 5 {
                (&R599_492490_DIALOG_NAMES, R599_492490_COUNT[d])
            } else {
                (race_names(), R599_492490_COUNT[d])
            };
            assert_eq!(names.len() as u32, count);
            for (i, name) in names.iter().enumerate() {
                let offset = 48 * i as u32;
                assert_eq!(
                    r599_492490(name, names, count),
                    Some(offset),
                    "dump {d} exact {name}"
                );
                let upper = name.to_ascii_uppercase();
                assert_eq!(
                    r599_492490(&upper, names, count),
                    Some(offset),
                    "dump {d} uppercase {upper}"
                );
                assert_eq!(
                    r599_492490(&name.to_ascii_lowercase(), names, count),
                    Some(offset),
                    "dump {d} lowercase {name}"
                );
            }
            assert_eq!(r599_492490("no-such-screen", names, count), None);
        }
        // Count gating is observable: "main" is a dialog entry but the race
        // dumps only search the first nine entries.
        assert_eq!(
            r599_492490("main", &R599_492490_DIALOG_NAMES, 47),
            Some(2 * 48)
        );
        assert_eq!(r599_492490("main", &R599_492490_RACE_NAMES, 9), None);
        assert_eq!(r599_492490("psaudio", &R599_492490_RACE_NAMES, 9), Some(48));
        assert_eq!(
            r599_492490("playpan", &R599_492490_DIALOG_NAMES, 47),
            Some(45 * 48)
        ); // case-insensitive: "PlayPan" at 45
        assert!(r599_stricmp_eq("Cr_garag", "cR_GARAG"));
        assert!(!r599_stricmp_eq("A", "B"));
        assert!(!r599_stricmp_eq("a", "aa"));
    }

    #[test]
    fn r599j_40a140_racer_profile_chain_and_clamp_boundaries() {
        assert_eq!(R599_40A140_TABLE0, [2, 2, 2, 1, 1, 0, 0, 1]);
        assert_eq!(
            R599_40A140_PROFILE_SLOT_INDICES_0X68,
            [0, 1, 2, 3, 4, 5, 6, 7]
        );
        assert_eq!(R599_40A140_PROFILE_NAMES[0], "River");
        assert_eq!(R599_40A140_PROFILE_NAMES[7], "Wild 1");
        for d in 0..DUMPS {
            assert_eq!(R599_40A140_LO_7C4D1C[d], 0);
            assert_eq!(R599_40A140_HI_7C4D20[d], 2);
            let mut active = 0usize;
            for r in 0..8 {
                let ptr = R599_40A140_RACER_PROFILE_PTRS[d][r];
                let id = R599_40A140_RACER_PROFILE_ID[d][r];
                if id < 0 {
                    assert_eq!(ptr, 0, "dump {d} racer {r} null profile pointer");
                    continue;
                }
                active += 1;
                // Every pointer lands at one of the eight 0x70-byte driver
                // records.  The slot index is stored at record +0x68; the
                // table index used by sub_40A140 is at +0x6C (the id above).
                assert!((0..R599_40A140_PROFILE_SLOT_INDICES_0X68.len() as u32)
                    .contains(&((ptr - R599_40A140_PROFILE_BASE) / R599_40A140_PROFILE_STRIDE)));
                let slot = ((ptr - R599_40A140_PROFILE_BASE) / R599_40A140_PROFILE_STRIDE) as usize;
                assert_eq!(
                    R599_40A140_PROFILE_SLOT_INDICES_0X68[slot], slot as u32,
                    "dump {d} racer {r} profile slot {slot} field at +0x68"
                );
                let id = id as u32;
                assert!(id < 8, "profile table index at +0x6C ({id}) in 0..8");
                let raw = R599_40A140_TABLE0[id as usize];
                let out = r599_40a140(raw, 0, 2);
                assert_eq!(out, raw, "dump {d} racer {r}: observed table row in range");
                assert!((0..=2).contains(&out));
            }
            if d == 5 {
                assert_eq!(active, 0, "dialog snapshot has no loaded racers");
            } else {
                assert_eq!(active, 8);
            }
        }
        // Synthetic inputs exercise both clamp branches using the dumped
        // bounds (lo=0, hi=2), including signed extremes and the inclusive
        // upper boundary.
        assert_eq!(r599_40a140(i32::MIN, 0, 2), 0);
        assert_eq!(r599_40a140(-1, 0, 2), 0);
        assert_eq!(r599_40a140(0, 0, 2), 0);
        assert_eq!(r599_40a140(1, 0, 2), 1);
        assert_eq!(r599_40a140(2, 0, 2), 2);
        assert_eq!(r599_40a140(3, 0, 2), 2);
        assert_eq!(r599_40a140(i32::MAX, 0, 2), 2);
        // Per-dump expected values from the dumped table rows.
        let pair = R599_40A140_RACER_PROFILE_ID[0];
        let expected: [i32; 8] = core::array::from_fn(|r| {
            let id = pair[r] as usize;
            r599_40a140(R599_40A140_TABLE0[id], 0, 2)
        });
        assert_eq!(expected, [2, 2, 0, 2, 1, 2, 1, 0]);
    }

    #[test]
    fn r599j_4eca00_mouse_coordinates_and_caller_rectangles_are_strict() {
        assert_eq!(R599_4ECA00_MOUSE_X_821B30[0], 365);
        assert_eq!(R599_4ECA00_MOUSE_Y_821B34[0], 460);
        assert_eq!(R599_4ECA00_MOUSE_X_821B30[5], 359);
        assert_eq!(R599_4ECA00_MOUSE_Y_821B34[5], 202);
        assert_eq!(R599_4ECA00_MOUSE_X_821B30[6], 56);
        assert_eq!(R599_4ECA00_MOUSE_Y_821B34[6], 103);
        assert_eq!(R599_4ECA00_FLAG_6817EC, [0; 7]);
        for d in 0..DUMPS {
            let mx = R599_4ECA00_MOUSE_X_821B30[d];
            let my = R599_4ECA00_MOUSE_Y_821B34[d];
            // Reproduce caller sub_460800's selection of rectangle globals
            // (mode 1) or its static fallback rect (mode 0) and check the
            // observed 0x6817EC flag.
            let hit = if R599_4ECA00_MODE_729284[d] != 0 {
                let r = R599_4ECA00_RECT_6817F0[d];
                assert_eq!(r, [0, 0, 0, 0]);
                r599_4eca00(mx, my, r[0] as i32, r[1] as i32, r[3] as i32, r[2] as i32)
            } else {
                let r = R599_4ECA00_STATIC_RECT_460800;
                r599_4eca00(mx, my, r[0], r[1], r[3], r[2])
            };
            assert!(!hit, "dump {d}: caller rectangle is not hit");
            assert_eq!(R599_4ECA00_FLAG_6817EC[d], 0);
            // A 2x2 rectangle centered around the actual dumped cursor is
            // strictly hit; touching any edge is rejected.
            assert!(r599_4eca00(mx, my, mx - 1, my - 1, 2, 2));
            assert!(!r599_4eca00(mx, my, mx, my - 1, 2, 2));
            assert!(!r599_4eca00(mx, my, mx - 2, my - 1, 2, 2));
            assert!(!r599_4eca00(mx, my, mx - 1, my, 2, 2));
            assert!(!r599_4eca00(mx, my, mx - 1, my - 2, 2, 2));
        }
        // Signed/wrapping arithmetic and zero-size rectangles.
        assert!(r599_4eca00(-5, -5, -100, -100, 200, 200));
        assert!(!r599_4eca00(0, 0, 0, 0, 10, 10)); // top-left edge excluded
        assert!(!r599_4eca00(10, 0, 0, 0, 10, 10)); // right edge excluded
        assert!(!r599_4eca00(0, 10, 0, 0, 10, 10)); // bottom edge excluded
        assert!(r599_4eca00(1, 1, 0, 0, 10, 10));
        assert!(!r599_4eca00(1, 1, 0, 0, 1, 1)); // height/width one
                                                 // Caller sub_4606F0 rectangles, with 0x681720==0 in all dumps:
        for d in 0..DUMPS {
            let mx = R599_4ECA00_MOUSE_X_821B30[d];
            let my = R599_4ECA00_MOUSE_Y_821B34[d];
            for top in [0x10E, 0x176, 0x77, 0xDF] {
                assert!(!r599_4eca00(mx, my, 0x267, top, 0x10, 0x10));
            }
        }
    }

    #[test]
    #[allow(clippy::needless_range_loop)]
    fn r599j_52ad90_all_dumped_slots_zero_and_stride_is_232_bytes() {
        assert_eq!(R599_52AD90_BASE, 0x0089_81C4);
        assert_eq!(R599_52AD90_STRIDE, 232);
        assert_eq!(R599_52AD90_COUNT, 10);
        assert_eq!(R599_52AD90_ACTIVE_DWORDS, [[0u32; 10]; 7]);
        for d in 0..DUMPS {
            let mut cleared = Vec::new();
            let ret = r599_52ad90(&R599_52AD90_ACTIVE_DWORDS[d], R599_52AD90_BASE, |a| {
                cleared.push(a)
            });
            assert_eq!(ret, 9, "dump {d} loop leaves EAX=9");
            assert!(cleared.is_empty(), "dump {d} has no active slot to clear");
        }
        assert_eq!(R599_52AD90_RECORD0_DWORDS[0], 0);
        assert_eq!(R599_52AD90_RECORD0_DWORDS[1], 811_546_196);
        // Synthetic active flags (same 10-slot, 232-byte stride) exercise
        // the callback address formula and verify the return stays 9.
        let active = [1, 0, 1, 0, 0, 0, 0, 0, 0, 1];
        let mut cleared = Vec::new();
        let ret = r599_52ad90(&active, R599_52AD90_BASE, |a| cleared.push(a));
        assert_eq!(ret, 9);
        assert_eq!(
            cleared,
            [
                R599_52AD90_BASE,
                R599_52AD90_BASE + 2 * 232,
                R599_52AD90_BASE + 9 * 232
            ]
        );
        let mut all = [0u32; 10];
        all.fill(7);
        let mut cleared = Vec::new();
        let ret = r599_52ad90(&all, R599_52AD90_BASE, |a| cleared.push(a));
        assert_eq!(ret, 9);
        assert_eq!(cleared.len(), 10);
        for (i, &addr) in cleared.iter().enumerate() {
            assert_eq!(addr, R599_52AD90_BASE + 232 * i as u32);
        }
    }

    #[test]
    fn r599j_546540_dumped_initialised_state_and_noop_guard() {
        assert_eq!(R599_546540_INITIALIZED_9E6CA8, [1; 7]);
        for d in 0..DUMPS {
            assert_eq!(R599_546540_INITIALIZED_9E6CA8[d], 1);
            assert_ne!(R599_546540_TID_9E6CA4[d], 0);
            assert_ne!(R599_546540_HTHREAD_9E6CA0[d], 0);
            assert_eq!(R599_546540_HTHREAD_9E6CA0[d] % 4, 0);
            assert_ne!(
                R599_546540_CRITICAL_SECTION_5C3A24[d],
                R599_546540_POOL_HEAD_5C4750[d]
            );
            assert_eq!(
                R599_546540_CS_WORDS[d],
                [0xFFFF_FFFF, 0xFFFF_FFFF, 0, 0, 0, 0x0200_07D0],
                "dump {d} initialized critical section words"
            );
            let observed = R599546540State {
                initialized_9e6ca8: 1,
                tid_9e6ca4: R599_546540_TID_9E6CA4[d],
                hthread_9e6ca0: R599_546540_HTHREAD_9E6CA0[d],
                critical_section_5c3a24: R599_546540_CRITICAL_SECTION_5C3A24[d],
            };
            let mut state = R599546540State::default();
            let trace = std::cell::RefCell::new(Vec::<&str>::new());
            let duplicate_args = std::cell::Cell::new(None);
            r599_546540(
                &mut state,
                0x7777,
                || {
                    trace.borrow_mut().push("tid");
                    observed.tid_9e6ca4
                },
                || {
                    trace.borrow_mut().push("process");
                    0x2222
                },
                || {
                    trace.borrow_mut().push("thread");
                    0x3333
                },
                |sp, st, tp, target, access, inherit, options| {
                    trace.borrow_mut().push("duplicate");
                    duplicate_args.set(Some((sp, st, tp, access, inherit, options)));
                    *target = observed.hthread_9e6ca0;
                },
                |this| {
                    trace.borrow_mut().push("allocate_section");
                    assert_eq!(this, 0x7777);
                    observed.critical_section_5c3a24
                },
            );
            assert_eq!(state, observed, "dump {d}: one-time init reproduces state");
            assert_eq!(
                duplicate_args.get(),
                Some((0x2222, 0x3333, 0x2222, 0, false, 2))
            );
            let trace = trace.into_inner();
            assert_eq!(
                trace,
                [
                    "tid",
                    "process",
                    "thread",
                    "process",
                    "duplicate",
                    "allocate_section"
                ]
            );
            // The dumped flag is already 1: a second call must not invoke any
            // callback or change the state.
            let before = state;
            let called = std::cell::Cell::new(0u32);
            r599_546540(
                &mut state,
                0x9999,
                || {
                    called.set(called.get() + 1);
                    1
                },
                || {
                    called.set(called.get() + 1);
                    2
                },
                || {
                    called.set(called.get() + 1);
                    3
                },
                |_, _, _, _, _, _, _| called.set(called.get() + 1),
                |_| {
                    called.set(called.get() + 1);
                    4
                },
            );
            assert_eq!(called.get(), 0, "dump {d}: initialized guard is a no-op");
            assert_eq!(state, before);
        }
    }

    #[test]
    fn r599j_476b20_dumped_label_format_and_untouched_buffers() {
        assert_eq!(R599_476B20_TABLE_7C4B80, [1; 7]);
        assert_eq!(R599_476B20_CURRENCY_7C3C10, [0; 7]);
        assert_eq!(R599_476B20_NAME_INDEX, 0x4C);
        assert_eq!(R599_476B20_FORMAT, "%s: %s");
        assert_eq!(R599_476B20_MSG_OFFSET, 0x2D43);
        assert_eq!(R599_476B20_LABEL, "Balance");
        assert_eq!(R599_476B20_NUMBER_BUFFER_DUMP, [""; 7]);
        assert_eq!(
            R599_476B20_OUTPUT_DUMP,
            ["Blarg", "Blarg", "Blarg", "Blarg", "Blarg", "Blarg", "Blarg"]
        );
        assert_eq!(R599_476B20_NUMBER_BUFFER_VA, 0x0068_BFA0);
        assert_eq!(R599_476B20_OUTPUT_VA, 0x005B_3200);
        assert_eq!(R599_476B20_MESSAGE_BASE[0], 0x05BA_1A20);
        assert_eq!(R599_476B20_MESSAGE_BASE[5], 0x0321_1A20);
        for d in 0..DUMPS {
            assert_eq!(R599_476B20_TABLE_7C4B80[d], 1);
            assert_eq!(R599_476B20_CURRENCY_7C3C10[d], 0);
            assert_eq!(R599_476B20_NUMBER_BUFFER_DUMP[d], "");
            assert_eq!(R599_476B20_OUTPUT_DUMP[d], "Blarg");
            // msg id 0x4C resolves through dword_89A34C to "Balance" in every
            // retained process image.
            assert_eq!(R599_476B20_LABEL, "Balance");
        }
        assert_eq!(r599_476b20_summary("Balance", "$0"), "Balance: $0");
        assert_eq!(r599_476b20_summary("Balance", "$1234"), "Balance: $1234");
        assert_ne!(r599_476b20_summary("Balance", "$0"), "Blarg");
        // Field offset 20 read as little-endian f32: 12.5 is 0x41480000.
        let mut record = [0u8; 44];
        record[20..24].copy_from_slice(&0x4148_0000u32.to_le_bytes());
        assert_eq!(r599_476b20_record_value(&record), 12.5f32);
        assert_eq!(r599_476b20_record_value(&record).to_bits(), 0x4148_0000);
        // A different field must not affect the value.
        record[0..4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        assert_eq!(r599_476b20_record_value(&record), 12.5f32);
        assert_eq!(R599_476B20_RECORD_VALUE_OFFSET, 20);
    }

    /// Round 645 w5 dump-code observed-state oracle for `sub_476B20`: the
    /// dumps' own 81 B body runs on their own mapped memory, with `sub_451890`
    /// (verified file-backed record provider) returning a synthetic 44-byte
    /// record and `sub_545E80` (`sprintf_`) hooked to format `"$%0.0f"` /
    /// `"%s: %s"`. `sub_49F820` and `sub_530080` run their real dump code.
    /// 7 dumps x 12 integer-valued records = 84 runs; every run produced
    /// `<label>: $<value>` in 0x5B3200 and `$<value>` in 0x68BFA0 with the call
    /// order 451890 -> 49F820 -> sprintf -> 530080 -> sprintf.
    #[test]
    fn r645_w5_476b20_dump_code_oracle_with_record_provider() {
        let data: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/data/round645_476b20_oracle.json"
        ))
        .unwrap();
        assert_eq!(data["code_pin"]["same"].as_bool(), Some(true));
        assert_eq!(
            R599_476B20_CODE_SHA256,
            data["code_pin"]["sha256"][0].as_str().unwrap()
        );
        assert_eq!(R599_476B20_CODE_SHA256.len(), 64);
        assert_eq!(R599_476B20_CODE_FNV64, 0x96D8_87E4_28EC_942A);
        for sha in data["code_pin"]["sha256"].as_array().unwrap() {
            assert_eq!(sha.as_str().unwrap(), R599_476B20_CODE_SHA256);
        }
        assert_eq!(data["size"].as_u64(), Some(81));
        assert_eq!(data["hooks"]["record_provider"].as_str(), Some("0x451890"));
        assert_eq!(data["hooks"]["sprintf"].as_str(), Some("0x545e80"));
        assert_eq!(
            data["real_callees"],
            serde_json::json!(["0x49F820", "0x530080"])
        );

        let expected_calls = ["0x451890", "0x49F820", "0x545e80", "0x530080", "0x545e80"];
        let mut runs = 0usize;
        let dumps = data["dumps"].as_object().unwrap();
        assert_eq!(dumps.len(), 7);
        for (name, rows) in dumps {
            let rows = rows.as_array().unwrap();
            assert_eq!(rows.len(), 12, "{name}");
            for row in rows {
                let value = row["value"].as_f64().unwrap() as f32;
                let number = r599_476b20_number_text(value);
                assert_eq!(
                    row["number_buffer"].as_str().unwrap(),
                    number,
                    "{name} {value}"
                );
                let out = r599_476b20_summary(R599_476B20_LABEL, &number);
                assert_eq!(row["output"].as_str().unwrap(), out, "{name} {value}");
                assert_eq!(
                    row["ret"].as_u64().unwrap() as usize,
                    out.len(),
                    "{name} {value}"
                );
                let calls = row["calls"].as_array().unwrap();
                assert_eq!(calls.len(), 5, "{name} {value}");
                for (call, expected) in calls.iter().zip(expected_calls) {
                    assert_eq!(call["fn"].as_str(), Some(expected), "{name} {value}");
                }
                assert_eq!(
                    calls[2]["dest"].as_u64().unwrap() as u32,
                    R599_476B20_NUMBER_BUFFER_VA
                );
                assert_eq!(
                    calls[4]["dest"].as_u64().unwrap() as u32,
                    R599_476B20_OUTPUT_VA
                );
                assert_eq!(calls[2]["fmt"].as_str(), Some("$%0.0f"));
                assert_eq!(calls[4]["fmt"].as_str(), Some("%s: %s"));
                assert_eq!(calls[2]["out"].as_str().unwrap(), number);
                assert_eq!(calls[4]["out"].as_str().unwrap(), out);
                // The record provider wrote the value at +20 and sentinels at
                // +0 / +40; only the +20 f32 reaches the text.
                let mut record = [0u8; 44];
                record[0..4].copy_from_slice(&0xEFBE_ADDEu32.to_le_bytes());
                record[20..24].copy_from_slice(&value.to_bits().to_le_bytes());
                record[40..44].copy_from_slice(&0x4433_2211u32.to_le_bytes());
                assert_eq!(r599_476b20_record_value(&record).to_bits(), value.to_bits());
                runs += 1;
            }
        }
        assert_eq!(runs, 84);
    }

    #[test]
    #[allow(clippy::needless_range_loop)]
    fn r599j_5754d0_dumped_uninitialised_globals_and_guarded_write_path() {
        assert_eq!(R599_5754D0_LOCK_5C79B0, [0; 7]);
        assert_eq!(R599_5754D0_DELAY_5C79AC, [0; 7]);
        assert_eq!(R599_5754D0_SLOTS_A11EB0, [[0u32; 16]; 7]);
        for d in 0..DUMPS {
            assert_eq!(R599_5754D0_LOCK_5C79B0[d], 0);
            assert!(R599_5754D0_SLOTS_A11EB0[d].iter().all(|&p| p == 0));
            let calls = std::cell::RefCell::new(Vec::new());
            let outcome = r599_5754d0(
                0,
                R599_5754D0_DELAY_5C79AC[d],
                0,
                7,
                |a| calls.borrow_mut().push(('e', a)),
                |a, v| calls.borrow_mut().push(('w', a ^ v)),
                |a| calls.borrow_mut().push(('d', a)),
                |a| calls.borrow_mut().push(('l', a)),
            );
            assert_eq!(outcome, R5995754D0Outcome::UninitializedLock);
            assert!(
                calls.borrow().is_empty(),
                "dump {d}: lock pointer null, no body"
            );
        }
        // Synthetic lock/slot pointers exercise the full guarded-write path.
        let calls = std::cell::RefCell::new(Vec::new());
        let outcome = r599_5754d0(
            0x1111,
            0x2222,
            0x3333,
            77,
            |a| calls.borrow_mut().push(('e', a)),
            |a, _v| calls.borrow_mut().push(('w', a)),
            |a| calls.borrow_mut().push(('d', a)),
            |a| calls.borrow_mut().push(('l', a)),
        );
        assert_eq!(outcome, R5995754D0Outcome::Wrote);
        assert_eq!(
            calls.borrow().as_slice(),
            &[('e', 0x1111), ('w', 0x3333), ('d', 0x2222), ('l', 0x1111)]
        );
        let calls = std::cell::RefCell::new(Vec::new());
        let outcome = r599_5754d0(
            0x1111,
            0,
            0,
            77,
            |a| calls.borrow_mut().push(('e', a)),
            |_, _| calls.borrow_mut().push(('w', 0)),
            |a| calls.borrow_mut().push(('d', a)),
            |a| calls.borrow_mut().push(('l', a)),
        );
        assert_eq!(outcome, R5995754D0Outcome::NoSlot);
        assert_eq!(calls.borrow().as_slice(), &[('e', 0x1111), ('l', 0x1111)]);
        // All 16 slots are addresses 0xA11EB0 + 4*i (sub_5759B0 bounds
        // index < 0x10) and all were null in every observation.
        for i in 0..R599_5754D0_SLOT_COUNT {
            assert_eq!(R599_5754D0_SLOTS_A11EB0[0][i], 0);
            assert_eq!(
                0xA11EB0u32 + 4 * i as u32,
                0xA11EB0u32.wrapping_add(4 * i as u32)
            );
        }
    }

    #[test]
    fn r644_u0_5754d0_dump_code_oracle_locked_write() {
        // Round644 observed-state oracle: Unicorn ran 0x005754D0 from all 7
        // dumps with the dump's IAT targets recorded (EnterCriticalSection
        // 0x58F4F0, LeaveCriticalSection 0x58F5D0, both stdcall pop4) and a
        // 0x5469E0 delay recorder.  Synthetic scratch: 5C79B0=0x1111,
        // 5C79AC=0x2222, A11EB0[3]=0x10012000 (initial 0xAAAA5555), edx=77.
        // All seven: enter(0x1111) -> *slot=0x4D -> delay(eax=0x2222) ->
        // leave(0x1111); a null slot (index 5) gives enter/leave only.
        let calls = std::cell::RefCell::new(Vec::new());
        let mut slot = 0xAAAA_5555u32;
        let outcome = r599_5754d0(
            0x1111,
            0x2222,
            0x1001_2000,
            77,
            |a| calls.borrow_mut().push(('e', a)),
            |a, v| {
                slot = v;
                calls.borrow_mut().push(('w', a));
            },
            |a| calls.borrow_mut().push(('d', a)),
            |a| calls.borrow_mut().push(('l', a)),
        );
        assert_eq!(outcome, R5995754D0Outcome::Wrote);
        assert_eq!(slot, 77);
        assert_eq!(
            calls.borrow().as_slice(),
            &[
                ('e', 0x1111u32),
                ('w', 0x1001_2000),
                ('d', 0x2222),
                ('l', 0x1111),
            ]
        );

        let calls2 = std::cell::RefCell::new(Vec::new());
        let outcome2 = r599_5754d0(
            0x1111,
            0x2222,
            0,
            77,
            |a| calls2.borrow_mut().push(('e', a)),
            |a, _v| calls2.borrow_mut().push(('w', a)),
            |a| calls2.borrow_mut().push(('d', a)),
            |a| calls2.borrow_mut().push(('l', a)),
        );
        assert_eq!(outcome2, R5995754D0Outcome::NoSlot);
        assert_eq!(
            calls2.borrow().as_slice(),
            &[('e', 0x1111u32), ('l', 0x1111)]
        );

        // The dumped state itself has lock pointer 0 and all 16 slots null.
        assert_eq!(R599_5754D0_LOCK_5C79B0, [0; 7]);
        assert_eq!(R599_5754D0_SLOTS_A11EB0, [[0u32; 16]; 7]);
        assert_eq!(
            r599_5754d0(0, 0, 0, 0, |_| {}, |_, _| {}, |_| {}, |_| {}),
            R5995754D0Outcome::UninitializedLock
        );
    }
}
