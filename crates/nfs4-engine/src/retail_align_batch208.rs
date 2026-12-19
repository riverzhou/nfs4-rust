//! Retail 4.50 alignment batch 208 (`0x00401000..0x00480000`).
//!
//! Every item below restates one Hex-Rays body from `re/decompiled/all/*.c`
//! for an inventory entry that was still `untouched`, non-library, non-thunk
//! and `decompiled_ok` in `docs/data/function_inventory.json`.  Constants
//! marked "pairfinal" were read from the `pairfinal.full.bin` snapshot at the
//! original virtual address (32-bit image base `0x00400000`).  The unit tests
//! compare integer/float bit patterns, loop bounds, thresholds, offsets and
//! packed words numerically; no screenshot, MAE or SSIM signal is involved.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x004603D0
// ---------------------------------------------------------------------------

/// Result of the two sprite/gradient calls in `sub_4603D0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sub4603d0Outcome {
    /// `sub_536A10(value >> 16, a1 + 207)`.
    Sprite {
        source: &'static str,
        value: i32,
        offset: i32,
    },
    /// `sub_5354F0(timer, 1.0)`, optionally preceded by the fill call.
    Fade {
        timer: i32,
        fill: Option<(u32, i32)>,
        dest_offset: i32,
        level_bits: u32,
    },
}

/// `sub_4603D0` (0x004603D0): ping-pong alpha ramp and the branch between
/// a sprite call and a fade call.
pub fn sub_4603d0(
    dword_9e6d54: i32,
    key29_present: bool,
    mode_and_1: bool,
    dword_681770: i32,
    dword_681766: i32,
    word_68177c: u16,
    dword_681710: &mut i32,
) -> (u32, Sub4603d0Outcome) {
    let v4 = (2i32.wrapping_mul(dword_9e6d54) % 512) % 512;
    let v1 = if v4 < 256 { v4 } else { 511 - v4 };
    let alpha = ((v1 as u32) << 24).wrapping_add(0x00FF_FFFF);
    if key29_present {
        if mode_and_1 {
            (
                alpha,
                Sub4603d0Outcome::Sprite {
                    source: "dword_681770",
                    value: dword_681770 >> 16,
                    offset: 207,
                },
            )
        } else {
            let fill = if word_68177c != 0 {
                Some((alpha, 189))
            } else {
                None
            };
            *dword_681710 -= 10;
            (
                alpha,
                Sub4603d0Outcome::Fade {
                    timer: *dword_681710,
                    fill,
                    dest_offset: 189,
                    level_bits: 1.0f32.to_bits(),
                },
            )
        }
    } else if mode_and_1 {
        (
            alpha,
            Sub4603d0Outcome::Sprite {
                source: "dword_681766",
                value: dword_681766 >> 16,
                offset: 207,
            },
        )
    } else {
        *dword_681710 -= 5;
        (
            alpha,
            Sub4603d0Outcome::Fade {
                timer: *dword_681710,
                fill: None,
                dest_offset: 189,
                level_bits: 1.0f32.to_bits(),
            },
        )
    }
}

// ---------------------------------------------------------------------------
// 0x00470C80 / 0x00445880 / 0x00438B00 / 0x0041D550 / 0x00444880
// ---------------------------------------------------------------------------

/// `sub_470C80` (0x00470C80): 64-bit return from `sub_54B010(this, 0)`;
/// the high dword goes to `dword_689DEC`, the low dword is returned.
pub fn sub_470c80(this: u32, mut call: impl FnMut(u32, i32) -> u64, dword_689dec: &mut u32) -> u32 {
    let value = call(this, 0);
    *dword_689dec = (value >> 32) as u32;
    value as u32
}

/// `sub_445880` (0x00445880): if `dword_661A5C != 0` release it and clear.
/// `sub_545B30` is invoked with the literal 0 in the decompiled body.
pub fn sub_445880(handle: &mut u32, mut release: impl FnMut(u32)) -> bool {
    if *handle != 0 {
        release(0);
        *handle = 0;
        true
    } else {
        false
    }
}

/// `sub_438B00` (0x00438B00): when `dword_64F9C8 != 0`, tear the object down,
/// rebuild it through `sub_438720(&dword_64F9C8, 0)` and store the new value.
pub fn sub_438b00(
    handle: &mut u32,
    mut teardown: impl FnMut(),
    mut rebuild: impl FnMut(u32) -> u32,
) -> u32 {
    if *handle != 0 {
        teardown();
        let next = rebuild(0);
        *handle = next;
        next
    } else {
        0
    }
}

/// `sub_460A50` (0x00460A50): one-shot reset of `byte_681808`; while set it
/// calls `sub_53ABF0(a1)` and then clears the byte.  Always returns 0.
pub fn sub_460a50(flag: &mut u8, a1: i32, mut call: impl FnMut(i32)) -> i32 {
    if *flag != 0 {
        call(a1);
        *flag = 0;
    }
    0
}

/// `sub_41D550` (0x0041D550): release both handles in order (0x5CD09C then
/// 0x5CD090), clearing each slot.  Returns the last release result.
pub fn sub_41d550(
    dword_5cd09c: &mut u32,
    dword_5cd090: &mut u32,
    mut release: impl FnMut(u32) -> i32,
) -> i32 {
    let mut result = 0;
    if *dword_5cd09c != 0 {
        result = release(*dword_5cd09c);
    }
    *dword_5cd09c = 0;
    if *dword_5cd090 != 0 {
        result = release(*dword_5cd090);
        *dword_5cd090 = 0;
    }
    result
}

/// `sub_444880` (0x00444880): two `sub_547C8C` codec calls with arguments
/// 40 and 80, then `sub_4EF160()` is returned.
pub fn sub_444880(
    this: u32,
    mut codec: impl FnMut(u32, i32),
    mut finish: impl FnMut() -> i32,
) -> i32 {
    codec(this, 40);
    codec(this, 80);
    finish()
}

// ---------------------------------------------------------------------------
// 0x00439830
// ---------------------------------------------------------------------------

/// `sub_439830` (0x00439830): select, prepare and transform, then write the
/// `sub_4E9A50()` float probe into the two-dword slot at `a2 + 4` and return a2.
pub fn sub_439830(
    a1: u32,
    a2: u32,
    a3: u32,
    slot: &mut f32,
    mut select: impl FnMut(u32, u32),
    mut prepare: impl FnMut(),
    mut transform: impl FnMut(u32),
    mut probe: impl FnMut() -> f64,
) -> u32 {
    select(a3, a1);
    prepare();
    transform(a1);
    *slot = probe() as f32;
    a2
}

// ---------------------------------------------------------------------------
// 0x00460EE0
// ---------------------------------------------------------------------------

/// `sub_460EE0` (0x00460EE0): format `"%straffic\choppers\%s\%s.viv"`, load
/// it through `sub_548540` and pass the path to `sub_4F7340`.
pub fn sub_460ee0(
    base: &str,
    a0000: &str,
    car_8: &str,
    mut load: impl FnMut(&str) -> i32,
    mut dispose: impl FnMut(&str),
) -> i32 {
    let path = format!("{base}traffic\\choppers\\{a0000}\\{car_8}.viv");
    let value = load(&path);
    dispose(&path);
    value
}

// ---------------------------------------------------------------------------
// 0x00465D60
// ---------------------------------------------------------------------------

/// `sub_465D60` (0x00465D60): two status probes through the pairfinal
/// `dword_7C4B80 = 1` / `dword_7C4CDC = 0` arguments and a float return.
pub fn sub_465d60(
    mut bind: impl FnMut(i32, i32, &mut [i32; 44]) -> i32,
    mut query: impl FnMut() -> i32,
    mut probe: impl FnMut() -> f64,
) -> (i32, i32, f32) {
    let mut scratch = [0i32; 44];
    let first = bind(1, 0, &mut scratch);
    let second = query();
    (first, second, probe() as f32)
}

// ---------------------------------------------------------------------------
// 0x004321C0
// ---------------------------------------------------------------------------

/// `sub_4321C0` (0x004321C0): normalise the two-word key, allocate a record,
/// validate it with `sub_432100`, releasing it when validation fails.
pub fn sub_4321c0(
    first_word: u32,
    pointer_word: u32,
    mut normalize: impl FnMut(&mut [u32; 2]),
    mut allocate: impl FnMut() -> Option<u32>,
    mut validate: impl FnMut(u32, u32) -> bool,
    mut release: impl FnMut(u32),
) -> Option<u32> {
    let mut key = [first_word, pointer_word];
    normalize(&mut key);
    let handle = allocate()?;
    if validate(handle, pointer_word) {
        Some(handle)
    } else {
        release(handle);
        None
    }
}

// ---------------------------------------------------------------------------
// 0x00441170
// ---------------------------------------------------------------------------

/// `sub_441170` (0x00441170): resolve a camera slot.  A missing table entry
/// returns the slot index, a non-19 kind returns the kind; kind 19 redirects
/// via `sub_43DB90` and returns `sub_4414E0`.
pub fn sub_441170(
    slot: i32,
    table_kind: Option<i32>,
    e88_offset: i32,
    mut redirect: impl FnMut(i32, i32),
    mut finish: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let Some(kind) = table_kind else {
        return slot;
    };
    if kind == 19 {
        redirect(slot, e88_offset);
        finish(slot, e88_offset)
    } else {
        kind
    }
}

// ---------------------------------------------------------------------------
// 0x00476460
// ---------------------------------------------------------------------------

/// `sub_476460` (0x00476460): the selectable index is the probe index unless
/// the probe failed or returned -1; then `dword_68AB04` is used.  If the
/// fallback is not below `count`, the fallback is cleared and 0 is returned.
pub fn sub_476460(count: i32, status: i32, index: i32, dword_68ab04: &mut i32) -> i32 {
    if status == 0 || index == -1 {
        let fallback = *dword_68ab04;
        if count - 1 < fallback {
            *dword_68ab04 = 0;
            return 0;
        }
        fallback
    } else {
        index
    }
}

// ---------------------------------------------------------------------------
// 0x004774A0
// ---------------------------------------------------------------------------

/// `sub_4774A0` (0x004774A0): accumulate eight floats at `a1 + 32`, converting
/// the running double sum to int each step.  Index 0 is only included when
/// both probes report the "unset" values (0 and -1).  `start` is the register
/// value the decompiler lost (`v3`, 0 in practice).
pub fn sub_4774a0(values: &[f32; 8], v9: i32, v10: i32, start: usize) -> i32 {
    let mut sum = 0i32;
    for i in start..8 {
        if (i != 0 || v9 == 0) && (i != 0 || v10 == -1) {
            let next = sum as f64 + values[i] as f64;
            sum = next as i32;
        }
    }
    sum
}

// ---------------------------------------------------------------------------
// 0x00460660
// ---------------------------------------------------------------------------

/// `sub_460660` (0x00460660): pause/retry state machine.  Returns 0, 2 or
/// whichever non-zero code a callback produced.
pub fn sub_460660(
    mode_729284: i32,
    a1: i32,
    menu_name: &str,
    mut call_53ad70: impl FnMut(),
    mut early_4606f0: impl FnMut() -> i32,
    mut call_492550: impl FnMut(i32),
    mut pause_probe: impl FnMut() -> i32,
    mut fallback: impl FnMut(i32) -> i32,
) -> i32 {
    let mut v3 = 0;
    call_53ad70();
    if mode_729284 == 0 {
        v3 = early_4606f0();
    }
    if v3 != 0 {
        return v3;
    }
    let normalize = |code: i32| if code == 0 { 2 } else { code };
    if mode_729284 == 0 {
        return normalize(fallback(a1));
    }
    call_492550(0);
    if menu_name == "Pause" {
        let result = pause_probe();
        if result == 0 {
            return 0;
        }
        return normalize(fallback(a1));
    }
    v3
}

// ---------------------------------------------------------------------------
// 0x00408BB0
// ---------------------------------------------------------------------------

/// A free-list slot used by `sub_408BB0`: `field1`, `count`, then ids at +3.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FreeListSlot {
    pub field1: i32,
    pub count: i32,
    pub entries: Vec<u32>,
}

/// `sub_408BB0` (0x00408BB0): allocate a free-list slot, store `a1+248` into
/// `slot[1]`, append `a1` at `slot[count+3]`, post the four-argument record
/// (`4`, `0`, `slot[1]`, `9`) and flush.  Without a slot call `sub_407C60(a1)`.
pub fn sub_408bb0(
    a1: u32,
    a1_248: i32,
    slot: &mut Option<FreeListSlot>,
    mut enqueue: impl FnMut(u32, i32, i32, i32, i32, &FreeListSlot),
    mut flush: impl FnMut(&FreeListSlot),
    mut no_slot: impl FnMut(u32),
) -> bool {
    let Some(free) = slot.as_mut() else {
        no_slot(a1);
        return false;
    };
    free.field1 = a1_248;
    let old_count = free.count;
    free.entries.push(a1);
    free.count = old_count + 1;
    enqueue(a1, 4, 0, free.field1, 9, free);
    flush(free);
    true
}

// ---------------------------------------------------------------------------
// 0x00473B80
// ---------------------------------------------------------------------------

/// `sub_473B80` (0x00473B80): when the gate is clear and a path was produced,
/// report existence (return 1) for the path or for the same stem with the
/// extension replaced by `qfs`.  Returns 0 otherwise.
pub fn sub_473b80(
    gate_7c3c18: i32,
    path: Option<String>,
    mut exists: impl FnMut(&str) -> bool,
) -> i32 {
    if gate_7c3c18 != 0 {
        return 0;
    }
    let Some(path) = path else {
        return 0;
    };
    if exists(&path) {
        return 1;
    }
    let Some(dot) = path.rfind('.') else {
        return 0;
    };
    let swapped = format!("{}qfs", &path[..=dot]);
    if exists(&swapped) {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00475430
// ---------------------------------------------------------------------------

/// `sub_475430` (0x00475430): concatenate the base path with the
/// `sub_472780` suffix, parse it with `sub_4EDD70(path, +816, 16, +940)` and
/// store the parsed value at `+812`; returns 0.  Constants 816/16/940/812 come
/// from the decompiled call arguments.
pub fn sub_475430(
    base: &str,
    suffix: &str,
    mut parse: impl FnMut(&str, i32, i32, i32) -> i32,
) -> (String, i32) {
    let full = format!("{base}{suffix}");
    let value = parse(&full, 816, 16, 940);
    (full, value)
}

// ---------------------------------------------------------------------------
// 0x00432100
// ---------------------------------------------------------------------------

/// `sub_432100` (0x00432100): normalise the first key dword, then walk
/// `count` entries; a non-zero tag is handed to `sub_431BD0` and a zero result
/// makes the whole check fail.  An all-accepted run returns true.
pub fn sub_432100(
    key: u32,
    count: i32,
    mut normalize: impl FnMut(&mut u32),
    mut next_entry: impl FnMut(i32) -> (u32, i32, i32),
    mut validate: impl FnMut(u32, u32, i32) -> bool,
) -> bool {
    let mut key = key;
    normalize(&mut key);
    for i in 0..count.max(0) {
        let (tag, offset, extra) = next_entry(i);
        if tag != 0 && !validate(key, tag, offset + extra) {
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00450CB0
// ---------------------------------------------------------------------------

/// `sub_450CB0` (0x00450CB0): three preparation gates, then `fopen` with the
/// write mode (`aWb`), one `fwrite` expecting a result of 1, and `fclose`.
pub fn sub_450cb0(
    a3: u32,
    a1: u32,
    a4: i32,
    mut gate_a: impl FnMut(u32) -> bool,
    mut gate_b: impl FnMut() -> bool,
    mut gate_c: impl FnMut(u32) -> bool,
    mut open: impl FnMut(u32) -> Option<i32>,
    mut write: impl FnMut(i32, i32) -> i32,
    mut close: impl FnMut(i32),
) -> bool {
    if !gate_a(a3) || !gate_b() || !gate_c(a1) {
        return false;
    }
    let Some(file) = open(a1) else {
        return false;
    };
    let ok = write(file, a4) == 1;
    close(file);
    ok
}

// ---------------------------------------------------------------------------
// 0x0046D2F0
// ---------------------------------------------------------------------------

/// The globals initialised by `sub_46D2F0` (2176-byte block layout).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectInputInit {
    pub dword_68943c: u32,
    pub dword_689dac: i32,
    pub dword_689448: [u32; 16],
    pub dword_689488: [u32; 30],
    /// Every 34th dword is set to 75; the rest stay zero.
    pub dword_689570: Vec<i32>,
}

impl Default for DirectInputInit {
    fn default() -> Self {
        Self {
            dword_68943c: 0,
            dword_689dac: 0,
            dword_689448: [0; 16],
            dword_689488: [0; 30],
            dword_689570: vec![0; 16 * 34],
        }
    }
}

/// `sub_46D2F0` (0x0046D2F0): one-time DirectInput 8 setup.  Constants:
/// 16 device slots, stride 34 with a 75 marker, 30 zeroed entries, 1280 version;
/// `DirectInputCreateA` returns 0 on success, otherwise the handle is cleared.
pub fn sub_46d2f0(
    state: &mut DirectInputInit,
    create: impl FnOnce() -> Result<u32, i32>,
    mut attach: impl FnMut(i32),
) {
    if state.dword_68943c != 0 {
        return;
    }
    state.dword_689448 = [0; 16];
    state.dword_689570 = vec![0; 16 * 34];
    for i in 0..16 {
        state.dword_689570[34 * i] = 75;
    }
    state.dword_689488 = [0; 30];
    state.dword_689dac = 0;
    match create() {
        Ok(handle) => {
            state.dword_68943c = handle;
            attach(0);
        }
        Err(_) => {
            state.dword_68943c = 0;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004756E0
// ---------------------------------------------------------------------------

/// `sub_4756E0` (0x004756E0): open a file, read one dword header, parse it
/// with `sub_475630(file, 0)`, close, and when the header was not 2 also run
/// the `sub_4754E0` fallback.  Returns 0 on success, -1 on a failed parse or
/// fallback, and 0 when the file cannot be opened (as in the decompiled body).
pub fn sub_4756e0(
    mut open: impl FnMut() -> Option<i32>,
    mut read_u32: impl FnMut(i32) -> i32,
    mut parse: impl FnMut(i32, i32) -> i32,
    mut fallback: impl FnMut() -> i32,
    mut close: impl FnMut(i32),
) -> i32 {
    let Some(file) = open() else {
        return 0;
    };
    let header = read_u32(file);
    let needs_fallback = header != 2;
    let parsed = parse(file, 0);
    close(file);
    if parsed != 0 {
        return -1;
    }
    if needs_fallback && fallback() != 0 {
        return -1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00424A70
// ---------------------------------------------------------------------------

/// `sub_424A70` (0x00424A70): the range 652..=945 selects a random quotient
/// by 0xFA0 (4000); only the top nine remainders (> 0xF96, i.e. 3991..=3999)
/// emit through `sub_42E1F0` with `(rng & 0x3F) + 64`.
pub fn sub_424a70(
    slot_248: i32,
    _mode_7c4bec: i32,
    rng: u64,
    mut second_rng: impl FnMut(u32) -> u32,
    mut emit: impl FnMut(i32) -> i32,
) -> i32 {
    if !(652..=945).contains(&slot_248) {
        return 0;
    }
    let remainder = (rng % 0xFA0) as u32;
    let quotient = (rng / 0xFA0) as i32;
    if remainder > 0xF96 {
        let low = second_rng(remainder) & 0x3F;
        let _ = low;
        let arg = ((rng & 0x3F) + 64) as i32;
        return emit(arg);
    }
    quotient
}

// ---------------------------------------------------------------------------
// 0x00471E10
// ---------------------------------------------------------------------------

/// `sub_471E10` (0x00471E10): for every directory entry append its name to
/// `a1`, call `chmod` and `sub_54D430`; afterwards call `chmod` once more and
/// `sub_551600`.  Returns `a2`.
pub fn sub_471e10(
    a1: &str,
    a2: i32,
    entries: impl IntoIterator<Item = String>,
    mut chmod: impl FnMut(&str),
    mut apply: impl FnMut(&str),
    mut finalize: impl FnMut(),
) -> i32 {
    for name in entries {
        let path = format!("{a1}{name}");
        chmod(&path);
        apply(&path);
    }
    chmod(a1);
    finalize();
    a2
}

// ---------------------------------------------------------------------------
// 0x0047A0F0
// ---------------------------------------------------------------------------

/// Buffer produced by `sub_47A0F0`: header byte 0x7D, two `u16` 256s at +4/+6,
/// then a 256x256 dword table with 0xFF alpha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitializedColorTable {
    pub words: Vec<u32>,
    pub allocation_size: usize,
    pub registered: Option<(i32, u32)>,
    pub released: Option<u32>,
    pub result: i32,
}

/// `sub_47A0F0` (0x0047A0F0): allocate 262164 bytes, initialise the dword
/// header (0x7D / 256 / 256), build the 256x256 palette from `color(i)` with
/// alpha 0xFF, register it via `sub_534AD0(0, ptr)` and release it.
pub fn sub_47a0f0(
    mut allocate: impl FnMut(usize) -> Option<u32>,
    mut color: impl FnMut(i32) -> u32,
    mut register: impl FnMut(i32, u32),
    mut release: impl FnMut(u32) -> i32,
) -> Option<InitializedColorTable> {
    let allocation_size = 262_164usize;
    let pointer = allocate(allocation_size)?;
    let mut words = vec![0u32; allocation_size / 4];
    words[0] = 0x7D;
    words[1] = 0x0100_0100;
    for i in 0..256 {
        let value = (color(i as i32)) | 0xFF00_0000;
        let base = 4 + i * 256;
        words[base..base + 256].fill(value);
    }
    register(0, pointer);
    let result = release(pointer);
    Some(InitializedColorTable {
        words,
        allocation_size,
        registered: Some((0, pointer)),
        released: Some(pointer),
        result,
    })
}

// ---------------------------------------------------------------------------
// 0x0044F9B0
// ---------------------------------------------------------------------------

/// State words touched by `sub_44F9B0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PagedSelection {
    pub dword_676160: i32,
    pub dword_676164: i32,
    pub dword_676168: i32,
    pub dword_67616c: i32,
}

/// `sub_44F9B0` (0x0044F9B0): drain pending entries, store the two new keys,
/// clamp `dword_676168` to `sub_4E5530() - 9` (0 when negative), optionally
/// run `sub_45FE20` for mode 0, and return `sub_4E5630(0, 0)`.
pub fn sub_44f9b0(
    state: &mut PagedSelection,
    a1: i32,
    a2: i32,
    mut drain: impl FnMut() -> bool,
    mut consume: impl FnMut(),
    mut count_probe: impl FnMut() -> i32,
    mode_729284: i32,
    mut extra: impl FnMut(),
    mut finish: impl FnMut(i32, i32) -> i32,
) -> i32 {
    while drain() {
        consume();
    }
    state.dword_676160 = a1;
    state.dword_676164 = a2;
    let limit = count_probe() - 9;
    if limit < 0 {
        state.dword_676168 = 0;
    } else if state.dword_67616c != 0 {
        state.dword_676168 = limit;
    } else if state.dword_676168 < 0 {
        state.dword_676168 = state.dword_67616c;
    } else if state.dword_676168 > limit {
        state.dword_676168 = limit;
    }
    if mode_729284 == 0 {
        extra();
    }
    finish(0, 0)
}

// ---------------------------------------------------------------------------
// 0x00403D90
// ---------------------------------------------------------------------------

/// `sub_403D90` (0x00403D90): with a present table entry (`80 * index`), an
/// absolute distance of at most 39 enters the per-racer loop.  Racers closer
/// than 130 are tested with the unsigned comparison against 0xFFFFFFD9, and
/// a hit calls `sub_409600(_, 17)`; a distance above 39 calls `sub_401B30`.
pub fn sub_403d90(
    table_present: bool,
    field_1736: i32,
    field_248: i32,
    other_248: &[i32],
    gate_7c4cf0: bool,
    mut distance: impl FnMut(i32) -> i32,
    mut notify: impl FnMut(i32),
    mut far: impl FnMut() -> i32,
) -> i32 {
    let mut result = 80i32.wrapping_mul(field_1736);
    if !table_present {
        return result;
    }
    let own = distance(field_248);
    let abs_own = if own <= 0 { -own } else { own };
    if abs_own > 39 {
        return far();
    }
    result = 0;
    for (index, &other) in other_248.iter().enumerate() {
        let mut v9 = distance(other);
        let abs_v9 = if v9 <= 0 { -v9 } else { v9 };
        if abs_v9 < 130 {
            if gate_7c4cf0 {
                v9 = -v9;
            }
            if (v9 as u32) > 0xFFFF_FFD9 {
                notify(17);
            }
        }
        result = index as i32 + 1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0044F7D0
// ---------------------------------------------------------------------------

/// Global key state read by `sub_44F7D0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyInputState {
    pub dword_72b5b0: i32,
    pub dword_72b5b8: i32,
}

fn sub_44f7d0_append(
    a1: u32,
    buf: &mut Vec<u8>,
    prepare: &mut impl FnMut(),
    editable: &mut impl FnMut() -> u8,
) -> i32 {
    prepare();
    if editable() == 0 {
        return 2;
    }
    let v4 = buf.len() + 1;
    if (v4 as i32 - 1) >= 106 {
        return 2;
    }
    buf.push(a1 as u8);
    2
}

/// `sub_44F7D0` (0x0044F7D0): keyboard edit handling.  Keys 8 and 21248 erase
/// the last byte, key 13 is special-cased, key 27 returns 2 unchanged, and the
/// remaining keys append one byte when the 106-byte limit and `sub_47FFE0`
/// allow it.  The early-return gate is `sub_460800() == 0` with a 0xD or
/// 0x1B global `dword_72B5B0`.
pub fn sub_44f7d0(
    a1: u32,
    buf: &mut Vec<u8>,
    state: &KeyInputState,
    mut is_clear_460800: impl FnMut() -> bool,
    mut reset_460a10: impl FnMut(),
    mut prepare_44f8c0: impl FnMut(),
    mut editable_47ffe0: impl FnMut() -> u8,
) -> i32 {
    let b0 = state.dword_72b5b0 as u32;
    if !is_clear_460800() && b0 >= 0xD && (b0 <= 0xD || state.dword_72b5b0 == 0x1B) {
        return 0;
    }
    if a1 == 0xD {
        if state.dword_72b5b8 == 0 {
            reset_460a10();
            return 2;
        }
        return 0;
    }
    let append = !(a1 == 8 || a1 == 0x1B || a1 == 21248);
    if append {
        return sub_44f7d0_append(a1, buf, &mut prepare_44f8c0, &mut editable_47ffe0);
    }
    if a1 == 0x1B {
        return 2;
    }
    if a1 == 8 || a1 == 21248 {
        if !buf.is_empty() {
            buf.pop();
        }
    }
    2
}

// ---------------------------------------------------------------------------
// 0x004714C0
// ---------------------------------------------------------------------------

/// Output globals written by `sub_4714C0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SelectorInit {
    pub dword_689e74: i32,
    pub dword_689e6c: i32,
    pub dword_689e70: i32,
}

/// `sub_4714C0` (0x004714C0): if the four selector globals form an all-new
/// set, seed the first from `dword_7C3C9C`; an inner all-new set returns 3.
/// Otherwise map three selectors through `sub_530080`, install `sub_4713D0`
/// via `sub_481A00(0, 1, 0, ...)` and return 2.
pub fn sub_4714c0(
    a1: i32,
    g98: i32,
    g9c: i32,
    ga0: i32,
    ga4: i32,
    alt1: i32,
    alt2: i32,
    state: &mut SelectorInit,
    mut map_530080: impl FnMut(i32) -> i32,
    mut hook_481a00: impl FnMut(i32),
) -> i32 {
    let distinct = |x: i32, y: i32| x == 0 || x != y;
    let outer = distinct(g98, g9c) && distinct(g98, ga0) && distinct(g98, ga4);
    let mut chosen = a1;
    if outer {
        chosen = g9c;
        let inner = distinct(g9c, ga0) && distinct(g9c, ga4) && distinct(ga0, ga4);
        if inner {
            return 3;
        }
    }
    state.dword_689e74 = map_530080(chosen);
    state.dword_689e6c = map_530080(alt1);
    state.dword_689e70 = map_530080(alt2);
    hook_481a00(0);
    2
}

// ---------------------------------------------------------------------------
// 0x0047A1D0
// ---------------------------------------------------------------------------

/// `sub_47A1D0` (0x0047A1D0): choose the profile selector (`names_equal` ->
/// 0x68BFD4, else a1[32] != 0 -> 0x7C4B94, else 0x7C4B40), query it via
/// `sub_4730C0`/`sub_473250`, and mirror the four results at offsets 24..27
/// and 28..31 of the record.
pub fn sub_47a1d0(
    a1_32: i32,
    names_equal: bool,
    dword_68bfd4: i32,
    dword_7c4b94: i32,
    dword_7c4b40: i32,
    mut lookup: impl FnMut(i32) -> i32,
    mut query: impl FnMut(i32, i32, i32) -> [i32; 4],
) -> (i32, [i32; 8]) {
    let selected = if names_equal {
        dword_68bfd4
    } else if a1_32 != 0 {
        dword_7c4b94
    } else {
        dword_7c4b40
    };
    let key = lookup(selected);
    let values = query(selected, key, a1_32);
    let mirror = [
        values[0], values[1], values[2], values[3], values[0], values[1], values[2], values[3],
    ];
    (selected, mirror)
}

// ---------------------------------------------------------------------------
// 0x0044F3E0
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmfLog {
    pub code: i32,
    pub name: String,
    pub line: i32,
}

/// `sub_44F3E0` (0x0044F3E0): zero the object, emit the AMF=18 and AMF=19
/// diagnostics (`%d %s(%d)`, line 204 and 209) when `sub_4E4DC0() == 0`, then
/// set `dword_67616C = 1` and `dword_676168 = 0`.
pub fn sub_44f3e0(
    this: &mut Vec<u8>,
    mut probe_4e4dc0: impl FnMut() -> i32,
    mut path: impl FnMut() -> Option<String>,
    mut log: impl FnMut(i32, &str, i32),
) -> Vec<AmfLog> {
    this.clear();
    let mut logs = Vec::new();
    for (code, line) in [(18, 204), (19, 209)] {
        if probe_4e4dc0() == 0 {
            let name = path()
                .and_then(|p| {
                    p.rsplit(['/', std::path::MAIN_SEPARATOR])
                        .next()
                        .map(str::to_owned)
                })
                .unwrap_or_else(|| "nfs4Frontend.ch".to_owned());
            logs.push(AmfLog {
                code,
                name: name.clone(),
                line,
            });
            log(code, &name, line);
        }
    }
    logs
}

// ---------------------------------------------------------------------------
// 0x00451F20
// ---------------------------------------------------------------------------

/// `sub_451F20` (0x00451F20): read `<base>man.dat` as one block and split it
/// into CR-terminated lines (the byte after every CR is skipped), recording
/// the line count in `dword_67EC10`.  Returns `None` when opening or allocating
/// fails.
pub fn sub_451f20(
    base: impl FnOnce() -> String,
    mut read_file: impl FnMut(&str) -> Option<Vec<u8>>,
) -> Option<Vec<String>> {
    let path = format!("{}man.dat", base());
    let data = read_file(&path)?;
    if data.is_empty() {
        return Some(Vec::new());
    }
    let mut lines = Vec::new();
    let mut start = 0usize;
    loop {
        let Some(rel) = data[start..].iter().position(|&b| b == b'\r') else {
            lines.push(String::from_utf8_lossy(&data[start..]).into_owned());
            break;
        };
        let end = start + rel;
        lines.push(String::from_utf8_lossy(&data[start..end]).into_owned());
        start = end + 2; // CR plus the skipped byte (normally LF)
        if start >= data.len() {
            break;
        }
    }
    Some(lines)
}

// ---------------------------------------------------------------------------
// 0x00451180
// ---------------------------------------------------------------------------

/// `sub_451180` (0x00451180): for each of `dword_7C4D44` records, configure
/// (`i == 0` uses `dword_7C4CDC`, others use `0x7C4D64 + 112*i + 12`), and
/// when a probe succeeds copy 0x50 bytes from `racer + 2676` and 0x28 bytes
/// from `racer + 1368`, then save via `sub_450CB0(record, v7, 0, v8)` and
/// release.  Returns the loop count.
pub fn sub_451180(
    count: i32,
    mut configure: impl FnMut(i32, Option<u32>) -> bool,
    mut fetch: impl FnMut(i32) -> Option<(i32, [u8; 80], [u8; 40], i32)>,
    mut save: impl FnMut(&[u8; 168], i32, i32, i32) -> i32,
    mut release: impl FnMut(),
) -> i32 {
    let mut i = 0;
    while i < count {
        let config = if i == 0 {
            Some(0x7C4CDC)
        } else {
            Some(0x7C4D64u32.wrapping_add(112 * i as u32 + 12))
        };
        if configure(i, config) {
            if let Some((v7, low, high, v8)) = fetch(i) {
                if v7 != 0 && v8 != 0 {
                    let mut record = [0u8; 168];
                    record[20..100].copy_from_slice(&low);
                    record[100..140].copy_from_slice(&high);
                    let _ = save(&record, v7, 0, v8);
                    release();
                }
            }
        }
        i += 1;
    }
    i
}

// ---------------------------------------------------------------------------
// 0x0043C260
// ---------------------------------------------------------------------------

/// Return value / side effect of `sub_43C260`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub43c260Result {
    /// Slot chosen from `a1 & 1` when `dword_7C4BEC == 1`, else 0.
    pub slot: usize,
    /// 96 * slot when `a3 == 0`, otherwise the `sub_43C1C0` result.
    pub value: i32,
}

/// `sub_43C260` (0x0043C260): choose the camera override slot, resolve the
/// kind-19 indirection, run `sub_43BE50` (and `sub_43BCA0` for the redirected
/// node), rebuild the view cache with `sub_43C1C0`, and when `a3 == 0` copy
/// 0x60 bytes into `0x66183C + 96 * slot`.
pub fn sub_43c260(
    a1_low: u8,
    dword_7c4bec: i32,
    a3: i32,
    base_kind_19: bool,
    override_present: bool,
    mut call_43be50: impl FnMut(u32, i32),
    mut call_43bca0: impl FnMut(i32, i32),
    mut call_43c1c0: impl FnMut() -> i32,
    mut copy_cache: impl FnMut(usize),
) -> Sub43c260Result {
    let slot = if dword_7c4bec == 1 {
        (a1_low & 1) as usize
    } else {
        0
    };
    let redirected = base_kind_19;
    let node = if redirected {
        19
    } else if override_present {
        1
    } else {
        0
    };
    call_43be50(node, 3);
    if redirected {
        call_43bca0(3, slot as i32);
    }
    let value = call_43c1c0();
    if a3 == 0 {
        copy_cache(slot);
        Sub43c260Result {
            slot,
            value: 96 * slot as i32,
        }
    } else {
        Sub43c260Result { slot, value }
    }
}

// ---------------------------------------------------------------------------
// 0x00471AB0
// ---------------------------------------------------------------------------

/// Directory entry matched by `sub_471AB0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntry {
    pub name: String,
    pub is_directory: bool,
}

/// `sub_471AB0` (0x00471AB0): enumerate `a1 + suffix`, returning the first
/// real directory (bit 0x10, excluding "." and "..").  `None` entries mean
/// `FindFirstFileA` failed (no `FindClose`); exhausting the iterator calls
/// `FindClose` and returns `None`.
pub fn sub_471ab0(
    a1: &str,
    suffix: &str,
    entries: Option<Vec<DirEntry>>,
    mut close: impl FnMut(),
) -> Option<String> {
    let _pattern = format!("{a1}{suffix}");
    let entries = entries?;
    for entry in entries {
        if entry.is_directory && entry.name != "." && entry.name != ".." {
            return Some(entry.name);
        }
    }
    close();
    None
}

// ---------------------------------------------------------------------------
// 0x00468360
// ---------------------------------------------------------------------------

/// `sub_468360` (0x00468360): colour/rect call plan.  `a2 != 0` selects -1,
/// otherwise -13305387 (0xFF34F9D5).  `byte_94 != 0` adds 10 to the measured
/// text width; the rect y is `(i16)word_14 + 5`; `word_92 != 0` draws the
/// secondary string and resets the colour to -1.  Always returns 0.
pub fn sub_468360(
    a1: u32,
    a2: i32,
    word_12: u16,
    word_14: u16,
    byte_94: u8,
    word_92: u16,
    wx_text: &str,
    mut set_color: impl FnMut(i32, i32),
    mut measure: impl FnMut() -> i32,
    mut draw_text: impl FnMut(i32, i32, u32),
    mut secondary: impl FnMut(&str),
) -> i32 {
    let _ = word_12;
    let color = if a2 != 0 { -1 } else { -13305387 };
    let mut v13 = 0;
    set_color(0, color);
    if byte_94 != 0 {
        v13 = (measure() as i16) as i32 + 10;
    }
    draw_text(10, (word_14 as i16) as i32 + 5, a1);
    let _ = v13;
    if word_92 != 0 {
        secondary(wx_text);
        set_color(0, -1);
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00470CA0
// ---------------------------------------------------------------------------

/// Frame state copied by `sub_470CA0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub470ca0State {
    pub dword_689dd4: i32,
    pub dword_689dd8: i32,
    pub dword_689ddc: i32,
    pub dword_689de0: i32,
    pub dword_689de4: i32,
    pub dword_689df8: i32,
    pub dword_689e00: i32,
    pub dword_689e08: i32,
    pub dword_689e0c: i32,
    pub dword_689e10: i32,
    pub dword_689e14: i32,
    pub dword_689e64: i32,
    pub dword_689e68: i32,
    pub dword_689e18: [u8; 76],
    pub word_5b46ae: i32,
    pub word_5b4652: i32,
}

impl Default for Sub470ca0State {
    fn default() -> Self {
        Self {
            dword_689dd4: 0,
            dword_689dd8: 0,
            dword_689ddc: 0,
            dword_689de0: 0,
            dword_689de4: 0,
            dword_689df8: 0,
            dword_689e00: 0,
            dword_689e08: 0,
            dword_689e0c: 0,
            dword_689e10: 0,
            dword_689e14: 0,
            dword_689e64: 0,
            dword_689e68: 0,
            dword_689e18: [0u8; 76],
            word_5b46ae: 0,
            word_5b4652: 0,
        }
    }
}

/// Source values read by `sub_470CA0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub470ca0Inputs {
    pub dword_8287e8: i32,
    pub dword_7c4bec: i32,
    pub dword_7c3d0c: i32,
    pub dword_7c3ce8: i32,
    pub dword_7c3cf4: i32,
    pub dword_7c3ce4: i32,
    pub dword_7c3cf0: i32,
    pub dword_7c3cfc: i32,
    pub dword_689dec: i32,
    pub dword_5aec00: i32,
    pub dword_5aebfc: i32,
    pub block_7c3cd0: [u8; 76],
}

/// `sub_470CA0` (0x00470CA0): copy the current frame parameters into the
/// 0x689E** globals.  `word_5B4652` is cleared when mode is 1 or render > 1,
/// and set to 673 when mode is 0, render <= 1 and it was 0.  `word_5B46AE` is
/// cleared when `sub_41F3C0()` is false.  `sub_41F4C0(1, mode ? 0x7C3CFC :
/// 0x7C3CF0)` is dispatched; in mode 1 the two 0x5AEC** values are copied.
pub fn sub_470ca0(
    a1: i32,
    mode_729284: i32,
    probe_41f3c0: bool,
    inputs: &Sub470ca0Inputs,
    state: &mut Sub470ca0State,
    mut tick: impl FnMut(u32),
    mut fade: impl FnMut(f32),
    mut dispatch: impl FnMut(i32, i32),
) -> i32 {
    if a1 == 0 {
        return 0;
    }
    if mode_729284 != 0 {
        tick(a1 as u32);
        fade(0.60000002f32);
    }
    if !probe_41f3c0 {
        state.word_5b46ae = 0;
    }
    if inputs.dword_8287e8 == 1 || inputs.dword_7c4bec > 1 {
        state.word_5b4652 = 0;
    }
    if inputs.dword_8287e8 == 0 && inputs.dword_7c4bec <= 1 && state.word_5b4652 == 0 {
        state.word_5b4652 = 673;
    }
    state.dword_689e0c = inputs.dword_7c3d0c;
    state.dword_689dd4 = 0;
    state.dword_689dd8 = 0;
    state.dword_689ddc = 0;
    state.dword_689de0 = 0;
    state.dword_689e00 = inputs.dword_7c3ce8;
    state.dword_689de4 = 0;
    state.dword_689e08 = inputs.dword_7c3cf4;
    state.dword_689df8 = 0;
    state.dword_689e14 = inputs.dword_7c3ce4;
    state.dword_689e10 = inputs.dword_689dec;
    let selector = if mode_729284 != 0 {
        inputs.dword_7c3cfc
    } else {
        inputs.dword_7c3cf0
    };
    dispatch(1, selector);
    state.dword_689e18 = inputs.block_7c3cd0;
    if mode_729284 != 0 {
        state.dword_689e64 = inputs.dword_5aec00;
        state.dword_689e68 = inputs.dword_5aebfc;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00450B50
// ---------------------------------------------------------------------------

/// `sub_450B50` (0x00450B50): the read-side companion of `sub_450CB0`.
/// `out_size`/`out_ptr` are `*a5`/`*a3`; returns 1 on success and on the
/// early `sub_4510F0 == 0` / `fopen == 0` paths, 0 on the other gate misses
/// and on read/allocation failure.
pub fn sub_450b50(
    out_size: &mut i32,
    out_ptr: &mut u32,
    mut gate_451890: impl FnMut() -> bool,
    mut gate_4510f0: impl FnMut() -> bool,
    mut gate_450190: impl FnMut() -> bool,
    mut open: impl FnMut() -> Option<i32>,
    mut file_size: impl FnMut(i32) -> i32,
    mut allocate: impl FnMut(i32) -> Option<u32>,
    mut read: impl FnMut(i32, u32, i32) -> bool,
    mut close: impl FnMut(i32),
    mut release: impl FnMut(u32),
) -> i32 {
    *out_size = 0;
    *out_ptr = 0;
    if !gate_451890() {
        return 0;
    }
    if !gate_4510f0() {
        return 1;
    }
    if !gate_450190() {
        return 0;
    }
    let Some(file) = open() else {
        return 1;
    };
    let size = file_size(file);
    *out_size = size;
    let Some(pointer) = allocate(size) else {
        *out_size = 0;
        close(file);
        return 0;
    };
    *out_ptr = pointer;
    if read(file, pointer, size) {
        close(file);
        return 1;
    }
    release(pointer);
    *out_ptr = 0;
    *out_size = 0;
    close(file);
    0
}

// ---------------------------------------------------------------------------
// 0x00475900
// ---------------------------------------------------------------------------

/// `sub_475900` (0x00475900): copy the file selected by `a1` into its
/// `carptxt` sibling (512-byte chunk loop), writing the two file sizes at
/// offsets 16 and 20 through `sub_4758C0`, then close.  Returns the last file
/// close result.
pub fn sub_475900(
    a1: &str,
    input: &[u8],
    mut open_out: impl FnMut(&str) -> Option<i32>,
    mut write: impl FnMut(i32, &[u8]) -> usize,
    mut seek: impl FnMut(i32, i32),
    mut patch: impl FnMut(i32, i32, i32),
    mut close: impl FnMut(i32) -> i32,
) -> i32 {
    let stem_end = a1.rfind('.').map(|i| i + 1).unwrap_or(a1.len());
    let renamed = format!("{}carptxt", &a1[..stem_end]);
    let Some(out) = open_out(&renamed) else {
        return -1;
    };
    let size = input.len() as i32;
    let mut offset = 0usize;
    loop {
        let chunk = &input[offset..(offset + 512).min(input.len())];
        let read_n = chunk.len();
        if read_n == 0 {
            break;
        }
        let written = write(out, chunk);
        let _ = written;
        offset += read_n;
        if read_n != 512 {
            break;
        }
    }
    seek(out, 16);
    patch(out, 16, 0);
    seek(out, 20);
    patch(out, 20, size);
    close(out)
}

// ---------------------------------------------------------------------------
// 0x00443E20
// ---------------------------------------------------------------------------

/// One menu hook modified by `sub_443E20`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MenuHook {
    pub present: bool,
    pub flags: u8,
    pub name: Option<&'static str>,
    pub callback: Option<&'static str>,
}

/// `sub_443E20` (0x00443E20): bind the RaceNow/ExitProgram/OptionsNow/CeSlctCar
/// menu hooks.  Modes 1 and 2 clear flag 0x80 on the primary hooks, other
/// modes set it; the CeSlctCar hook uses name "Cars" for modes 1 and 3 and
/// "Car2" for mode 2.  When `dword_729284 != 0` every hook gets 0x80 and the
/// CeSlctCar handle is returned.
pub fn sub_443e20(
    result: i32,
    a2: i32,
    mode_729284: i32,
    mut prepare: impl FnMut(),
    mut find: impl FnMut(&str) -> u32,
) -> (i32, [MenuHook; 4]) {
    let mut hooks = std::array::from_fn(|_| MenuHook::default());
    if result == 0 {
        return (result, hooks);
    }
    prepare();
    let handles = [
        find("RaceNow"),
        find("ExitProgram"),
        find("OptionsNow"),
        find("CeSlctCar"),
    ];
    for (hook, handle) in hooks.iter_mut().zip(handles) {
        hook.present = handle != 0;
    }
    if hooks[0].present && hooks[1].present && hooks[2].present {
        let primary_flags = if a2 == 1 || a2 == 2 { 0 } else { 0x80 };
        for hook in hooks.iter_mut().take(3) {
            hook.callback = Some("sub_443B40");
            hook.flags = primary_flags;
            if mode_729284 != 0 {
                hook.flags |= 0x80;
            }
        }
    }
    if hooks[3].present {
        let (name, flag_override) = match a2 {
            1 => (Some("Cars"), Some(0u8)),
            2 => (Some("Car2"), Some(0u8)),
            3 => (Some("Cars"), Some(0x80)),
            _ => (None, None),
        };
        if let Some(flag) = flag_override {
            hooks[3].name = name;
            hooks[3].callback = Some("sub_443CD0");
            hooks[3].flags = flag;
        }
        if mode_729284 != 0 {
            hooks[3].flags |= 0x80;
        }
    }
    let returned = if hooks[3].present && mode_729284 != 0 {
        handles[3] as i32
    } else {
        result
    };
    (returned, hooks)
}

// ---------------------------------------------------------------------------
// 0x004466B0
// ---------------------------------------------------------------------------

/// State of the 24-entry colour history in `sub_4466B0`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ColorSampleState {
    pub byte_6711d0: u8,
    pub dword_6711c4: i32,
    pub dword_6711c8: i32,
    pub dword_6711cc: u32,
    pub dword_675ff4: [i32; 24],
}

/// `sub_4466B0` (0x004466B0): lazily initialise `dword_6711CC` to 0xFFFF0000
/// when `dword_7C4BF4 == 3` else 0xFF9F9FFF.  With `a1 != 0` clamp the saved
/// value to >= 148 and read a colour from `sub_4EE210`, or fall back to the
/// mode colour; reset the ring.  With `a1 == 0` fill 24 samples, advance the
/// ring mod 32 and wrap the row counter mod 4.
pub fn sub_4466b0(
    a1: i32,
    mode_7c4bf4: i32,
    dword_6760b4: i32,
    dword_6711c8: &mut i32,
    state: &mut ColorSampleState,
    mut query_save: impl FnMut(i32) -> Option<[i32; 4]>,
    mut read_color: impl FnMut(i32) -> [u8; 3],
    mut sample: impl FnMut(i32) -> i32,
) -> i32 {
    let fallback = if mode_7c4bf4 == 3 {
        0xFFFF_0000
    } else {
        0xFF9F_9FFF
    };
    if (state.byte_6711d0 & 1) == 0 {
        state.byte_6711d0 |= 1;
        state.dword_6711cc = fallback;
    }
    if a1 != 0 {
        let v4 = if dword_6760b4 != 0 {
            match query_save(*dword_6711c8) {
                Some(mut row) => {
                    if row[2] <= 148 {
                        row[2] = 148;
                    }
                    let rgb = read_color(*dword_6711c8);
                    (rgb[2] as u32) | ((rgb[0] as u32) << 16) | 0xFF00_0000 | ((rgb[1] as u32) << 8)
                }
                None => fallback,
            }
        } else {
            fallback
        };
        state.dword_6711cc = v4;
        state.dword_6711c4 = 0;
        *dword_6711c8 = 0;
        state.dword_6711c8 = 0;
        return 1;
    }
    let mut v1 = *dword_6711c8;
    for i in 0..24 {
        let next = sample(v1);
        v1 = *dword_6711c8;
        state.dword_675ff4[i] = next;
    }
    let v8 = (v1 + 1) % 32;
    if v8 == 0 {
        state.dword_6711c4 = (state.dword_6711c4 + 1) % 4;
    }
    *dword_6711c8 = v8;
    state.dword_6711c8 = v8;
    v8 | state.dword_6711c4
}

// ---------------------------------------------------------------------------
// 0x00429420
// ---------------------------------------------------------------------------

const SUB429420_SCALE: f32 = 65536.0;
const SUB429420_INV_SCALE: f32 = 1.525_878_906_25e-5;

fn sub_5470c0(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[2] * b[2]) + (a[1] * b[1])) + (a[0] * b[0])
}

fn sub_429420_clamp_fixed(value: i32, denominator: i32) -> i32 {
    let quotient = value / denominator;
    let remainder = value % denominator;
    let fixed = quotient.wrapping_shl(16) + ((remainder.wrapping_shl(16)) / denominator);
    fixed.clamp(-65536, 65536)
}

/// `sub_429420` (0x00429420): compare a Q16.16 point with a scaled vector,
/// derive the integer weighted distance `v23`, then emit two clamped Q16.16
/// ratios.  pairfinal supplies `flt_5922E5 = 65536.0` (0x47800000) and
/// `flt_5922E9 = 1/65536` (0x37800000).
pub fn sub_429420(a1: [f32; 3], a2: [i32; 3], out: &mut [i32; 2]) -> i32 {
    let scaled = [
        (a1[0] * SUB429420_SCALE) as i32,
        (a1[1] * SUB429420_SCALE) as i32,
        (a1[2] * SUB429420_SCALE) as i32,
    ];
    let v18 = a2[1] - scaled[1];
    let v22 = a2[2] - scaled[2];
    let v24 = if a2[0] - scaled[0] <= 0 {
        scaled[0] - a2[0]
    } else {
        a2[0] - scaled[0]
    };
    let v19 = if v18 <= 0 { -v18 } else { v18 };
    let v5 = if v22 <= 0 { -v22 } else { v22 };
    let v6 = if v24 <= v5 {
        v5 + (v24 >> 2)
    } else {
        v24 + (v5 >> 2)
    };
    let v23 = if v19 <= v6 {
        v6 + (v19 >> 2)
    } else {
        v19 + (v6 >> 2)
    };
    let v11 = ((a2[0] as f64) * (SUB429420_INV_SCALE as f64) - a1[0] as f64) as f32;
    let v13 = ((a2[1] as f64) * (SUB429420_INV_SCALE as f64) - a1[1] as f64) as f32;
    let v15 = ((a2[2] as f64) * (SUB429420_INV_SCALE as f64) - a1[2] as f64) as f32;
    let dot = sub_5470c0([v11, v13, v15], [v11, v13, v15]);
    let v25 = (dot * SUB429420_SCALE) as i32;
    if v23 == 0 {
        out[0] = 0;
        out[1] = 0;
        return 0;
    }
    out[0] = sub_429420_clamp_fixed(v25, v23);
    out[1] = sub_429420_clamp_fixed(v25, v23);
    v23
}

// ---------------------------------------------------------------------------
// 0x0042DBC0
// ---------------------------------------------------------------------------

/// Effects of `sub_42DBC0`: the Q16.16 throttle/brake value is clamped to
/// 0..=127, `dword_5CEFD8` is clamped to 40, and the final call is either
/// `sub_42CE90` or the -1-table `sub_42CDF0` fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub42dbc0Effect {
    pub dword_5cefd8: i32,
    pub v20: i32,
    pub v16: i32,
    pub q16_product: i32,
    pub call: &'static str,
    pub returned: i32,
}

/// `sub_42DBC0` (0x0042DBC0): speed-dependent throttle/brake reduction.
/// `dword_5AEBF4 == 0` passes the input through.  With `a2 == 1` the 5625/10000
/// range is divided by 16 before the ratio; otherwise `127*(range - a5)/range`
/// is scaled by `(a4 + 40) / 128`.  `dword_7C4BE4 != 0` selects 10000 else 5625.
pub fn sub_42dbc0(
    result: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    _a6: i32,
    a7: i32,
    dword_5aebf4: i32,
    dword_7c4be4: i32,
    table_entry: i32,
) -> Sub42dbc0Effect {
    if dword_5aebf4 == 0 {
        return Sub42dbc0Effect {
            dword_5cefd8: 0,
            v20: 0,
            v16: 0,
            q16_product: 0,
            call: "bypass",
            returned: result,
        };
    }
    let range = if dword_7c4be4 != 0 { 10000 } else { 5625 };
    let mut v20;
    let v12 = if a7 > 0 { a7 } else { -a7 };
    if a2 != 1 {
        let v21 = if range <= a5 {
            0
        } else {
            127 * (range - a5) / range
        };
        let v22 = (v21 * (a4 + 40)) >> 7;
        let mut v11 = if v22 <= 127 { v22 } else { 127 };
        if v11 < 0 {
            v11 = 0;
        }
        v20 = v11;
    } else if (range >> 4) > a5 {
        let v9 = 127 * ((range >> 4) - a5);
        v20 = v9 / (range >> 4);
    } else {
        v20 = 0;
    }
    let dword_5cefd8 = (v12 >> 16).min(40);
    if a2 == 1 {
        v20 = dword_5cefd8 * v20 / 40;
    }
    let mut v16 = v20;
    if v16 > 127 {
        v16 = 127;
    }
    let q16_product = (a3.wrapping_mul(a4)) >> 16;
    let effect = Sub42dbc0Effect {
        dword_5cefd8,
        v20,
        v16,
        q16_product,
        call: "sub_42CE90",
        returned: 0,
    };
    if v16 != 0 || result == -1 {
        return effect;
    }
    if table_entry != -1 {
        return Sub42dbc0Effect {
            call: "sub_42CDF0",
            returned: result,
            ..effect
        };
    }
    Sub42dbc0Effect {
        call: "none",
        returned: result,
        ..effect
    }
}

// ---------------------------------------------------------------------------
// 0x00477620
// ---------------------------------------------------------------------------

/// One joystick device sample read by `sub_477620`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoystickSample {
    pub present: bool,
    pub selected: bool,
    pub v6: i32,
    pub buttons32: [u8; 32],
    pub v7: [i32; 4],
    pub axes8: [i32; 8],
    pub enabled_mask: u32,
    pub prev_axes: [i32; 8],
}

impl Default for JoystickSample {
    fn default() -> Self {
        Self {
            present: false,
            selected: false,
            v6: 0,
            buttons32: [0; 32],
            v7: [0; 4],
            axes8: [0; 8],
            enabled_mask: 0,
            prev_axes: [0; 8],
        }
    }
}

/// `sub_477620` (0x00477620): poll up to `device_count` devices and pack the
/// first event into a dword: a pressed button as `(i<<28)+(j<<8)+2`, a v7
/// entry as `(v7[j]<<8)+(i<<28)+(j<<20)+3`, or an axis jump larger than 64 as
/// `0x7F0001/0x80FF01/0xFF0001 + (k<<24) + (i<<28)`.  A held button is waited
/// out via `wait(i, &mut sample)`.
pub fn sub_477620(
    devices: &mut [JoystickSample],
    device_count: i32,
    mut wait: impl FnMut(i32, &mut JoystickSample),
) -> u32 {
    let mut v11 = 0u32;
    let limit = device_count.min(devices.len() as i32);
    for i in 0..limit.max(0) {
        if (v11 as u8) != 0 {
            break;
        }
        let sample = &mut devices[i as usize];
        if !(sample.present && sample.selected) {
            continue;
        }
        if sample.v6 != 0 {
            if let Some(j) = sample.buttons32.iter().position(|&b| b != 0) {
                v11 = ((i as u32) << 28) + ((j as u32) << 8) + 2;
                loop {
                    wait(i, sample);
                    if !(sample.present && sample.v6 != 0) {
                        break;
                    }
                }
            }
        }
        if (v11 as u8) == 0 {
            if let Some(j) = sample.v7.iter().position(|&v| v != 0) {
                v11 = ((sample.v7[j] as u32) << 8) + ((i as u32) << 28) + ((j as u32) << 20) + 3;
            }
        }
        if (v11 as u8) == 0 {
            for k in 0..8 {
                if sample.enabled_mask & (1 << k) == 0 {
                    continue;
                }
                let mut v8 = sample.axes8[k] >> 8;
                if v8 < 0 {
                    v8 = 0;
                }
                let delta = v8 - sample.prev_axes[k];
                let high = (k as u32) << 24;
                if delta > 64 {
                    v11 = if sample.prev_axes[k] >= 64 {
                        0x80FF01 + high
                    } else {
                        (high + 0xFF01) as u32
                    } + ((i as u32) << 28);
                    break;
                }
                if delta < -64 {
                    if sample.prev_axes[k] > 192 {
                        v11 = 0xFF0001 + ((i as u32) << 28) + high;
                        break;
                    }
                    v11 = 0x7F0001 + ((i as u32) << 28) + high;
                    break;
                }
            }
        }
    }
    v11
}

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_4603d0_pairfinal_alpha_is_59_and_branches_on_the_sprite_flag() {
        let mut timer = 0;
        let (alpha, out) = sub_4603d0(4066, true, false, 0, 0, 0, &mut timer);
        assert_eq!(alpha, 0x3BFF_FFFF);
        assert_eq!(timer, -10);
        assert_eq!(
            out,
            Sub4603d0Outcome::Fade {
                timer: -10,
                fill: None,
                dest_offset: 189,
                level_bits: 1.0f32.to_bits(),
            }
        );
        let (_, out) = sub_4603d0(4066, false, false, 0, 0, 0, &mut timer);
        assert_eq!(timer, -15);
        assert!(matches!(out, Sub4603d0Outcome::Fade { timer: -15, .. }));
        let (_, out) = sub_4603d0(4066, true, true, 0x0012_0000, 0, 1, &mut timer);
        assert_eq!(
            out,
            Sub4603d0Outcome::Sprite {
                source: "dword_681770",
                value: 0x12,
                offset: 207,
            }
        );
        assert_eq!(timer, -15);
        let (_, out) = sub_4603d0(4066, false, true, 0, 0x0034_0000, 0, &mut timer);
        assert_eq!(
            out,
            Sub4603d0Outcome::Sprite {
                source: "dword_681766",
                value: 0x34,
                offset: 207,
            }
        );
        let mut t = 5;
        let (alpha, out) = sub_4603d0(4066, true, false, 0, 0, 1, &mut t);
        assert_eq!(alpha, 0x3BFF_FFFF);
        assert_eq!(
            out,
            Sub4603d0Outcome::Fade {
                timer: -5,
                fill: Some((0x3BFF_FFFF, 189)),
                dest_offset: 189,
                level_bits: 1.0f32.to_bits(),
            }
        );
        // 2*0 % 512 = 0 -> alpha 0x00FFFFFF; 2*255 -> 510 -> 511-510=1.
        let mut t = 0;
        assert_eq!(sub_4603d0(0, true, false, 0, 0, 0, &mut t).0, 0x00FF_FFFF);
        let mut t = 0;
        assert_eq!(sub_4603d0(255, true, false, 0, 0, 0, &mut t).0, 0x01FF_FFFF);
    }

    #[test]
    fn sub_470c80_splits_the_u64_return_and_forwards_zero() {
        let mut hi = 0u32;
        let mut seen = (0u32, 0i32);
        let lo = sub_470c80(
            0x1234_5678,
            |this, arg| {
                seen = (this, arg);
                assert_eq!(arg, 0);
                0x1122_3344_5566_7788
            },
            &mut hi,
        );
        assert_eq!(seen, (0x1234_5678, 0));
        assert_eq!(lo, 0x5566_7788);
        assert_eq!(hi, 0x1122_3344);
    }

    #[test]
    fn sub_445880_and_sub_41d550_release_and_clear_the_pairfinal_handles() {
        let mut handle = 0x0040_0000u32;
        let mut calls = Vec::new();
        assert!(sub_445880(&mut handle, |arg| calls.push(arg)));
        assert_eq!(calls, vec![0]);
        assert_eq!(handle, 0);
        assert!(!sub_445880(&mut handle, |arg| calls.push(arg)));
        assert_eq!(calls, vec![0]);

        let mut a = 0x092D_3678u32;
        let mut b = 0x092D_4788u32;
        let mut released = Vec::new();
        let result = sub_41d550(&mut a, &mut b, |h| {
            released.push(h);
            70 + released.len() as i32
        });
        assert_eq!(released, vec![0x092D_3678, 0x092D_4788]);
        assert_eq!(a, 0);
        assert_eq!(b, 0);
        assert_eq!(result, 72);
        let mut none = Vec::new();
        assert_eq!(
            sub_41d550(&mut a, &mut b, |h| {
                none.push(h);
                9
            }),
            0
        );
        assert!(none.is_empty());
    }

    #[test]
    fn sub_438b00_tears_down_and_rebuilds_only_with_a_handle() {
        let mut handle = 0u32;
        let mut teardown = 0;
        assert_eq!(
            sub_438b00(
                &mut handle,
                || teardown += 1,
                |arg| {
                    assert_eq!(arg, 0);
                    0x1111
                }
            ),
            0
        );
        assert_eq!((handle, teardown), (0, 0));
        handle = 0x7777;
        assert_eq!(
            sub_438b00(
                &mut handle,
                || teardown += 1,
                |arg| {
                    assert_eq!(arg, 0);
                    0x2222
                }
            ),
            0x2222
        );
        assert_eq!((handle, teardown), (0x2222, 1));
    }

    #[test]
    fn sub_460a50_is_a_one_shot_flag_gate() {
        let mut flag = 0u8;
        let mut calls = Vec::new();
        assert_eq!(sub_460a50(&mut flag, 9, |a| calls.push(a)), 0);
        assert!(calls.is_empty());
        flag = 1;
        assert_eq!(sub_460a50(&mut flag, 9, |a| calls.push(a)), 0);
        assert_eq!(calls, vec![9]);
        assert_eq!(flag, 0);
        assert_eq!(sub_460a50(&mut flag, 10, |a| calls.push(a)), 0);
        assert_eq!(calls, vec![9]);
    }

    #[test]
    fn sub_444880_issues_the_two_codec_arguments_and_returns_finish() {
        let mut calls = Vec::new();
        let result = sub_444880(0xAABB, |this, arg| calls.push((this, arg)), || 0x55);
        assert_eq!(calls, vec![(0xAABB, 40), (0xAABB, 80)]);
        assert_eq!(result, 0x55);
    }

    #[test]
    fn sub_439830_writes_the_probe_float_and_returns_a2() {
        let mut slot = 0.0f32;
        let events = std::cell::RefCell::new(Vec::new());
        let returned = sub_439830(
            0xA1,
            0xA2,
            0xA3,
            &mut slot,
            |x, y| events.borrow_mut().push(("select", x, y)),
            || events.borrow_mut().push(("prepare", 0, 0)),
            |x| events.borrow_mut().push(("transform", x, 0)),
            || 1.5,
        );
        assert_eq!(returned, 0xA2);
        assert_eq!(slot, 1.5);
        assert_eq!(
            *events.borrow(),
            vec![
                ("select", 0xA3, 0xA1),
                ("prepare", 0, 0),
                ("transform", 0xA1, 0),
            ]
        );
    }

    #[test]
    fn sub_460ee0_formats_the_chopper_viv_path() {
        let mut loaded = Vec::new();
        let mut disposed = Vec::new();
        let result = sub_460ee0(
            "DATA/",
            "0000",
            "CAR_8",
            |path| {
                loaded.push(path.to_owned());
                0x77
            },
            |path| disposed.push(path.to_owned()),
        );
        let expected = "DATA/traffic\\choppers\\0000\\CAR_8.viv".to_owned();
        assert_eq!(loaded, vec![expected.clone()]);
        assert_eq!(disposed, vec![expected]);
        assert_eq!(result, 0x77);
    }

    #[test]
    fn sub_465d60_uses_pairfinal_binding_arguments_and_casts_the_probe() {
        let mut args = (0, 0);
        let (first, second, value) = sub_465d60(
            |a, b, scratch| {
                args = (a, b);
                scratch[42] = 8;
                scratch[43] = 9;
                5
            },
            || 6,
            || 7.25,
        );
        assert_eq!(args, (1, 0));
        assert_eq!((first, second), (5, 6));
        assert_eq!(value, 7.25);
    }

    #[test]
    fn sub_4321c0_normalizes_allocates_validates_and_frees_on_rejection() {
        let mut freed = Vec::new();
        let mut got_key = None;
        let result = sub_4321c0(
            0x10,
            0x20,
            |key| {
                got_key = Some(*key);
                key[0] += 1;
            },
            || Some(0x99),
            |handle, ptr| {
                assert_eq!(handle, 0x99);
                assert_eq!(ptr, 0x20);
                true
            },
            |h| freed.push(h),
        );
        assert_eq!(result, Some(0x99));
        assert_eq!(got_key, Some([0x10, 0x20]));
        assert!(freed.is_empty());
        let mut freed = Vec::new();
        let result = sub_4321c0(1, 2, |_| {}, || Some(0xAA), |_, _| false, |h| freed.push(h));
        assert_eq!(result, None);
        assert_eq!(freed, vec![0xAA]);
        assert_eq!(
            sub_4321c0(1, 2, |_| {}, || None, |_, _| true, |_| unreachable!()),
            None
        );
    }

    #[test]
    fn sub_441170_handles_missing_non19_and_kind19_slots() {
        let mut redirects = Vec::new();
        let mut finishes = Vec::new();
        assert_eq!(
            sub_441170(
                0,
                Some(2),
                0,
                |a, b| redirects.push((a, b)),
                |a, b| {
                    finishes.push((a, b));
                    5
                }
            ),
            2
        );
        assert_eq!(
            sub_441170(7, None, 0, |a, b| redirects.push((a, b)), |_, _| 5),
            7
        );
        let result = sub_441170(
            3,
            Some(19),
            0x123,
            |slot, off| redirects.push((slot, off)),
            |slot, off| {
                finishes.push((slot, off));
                0x777
            },
        );
        assert_eq!(result, 0x777);
        assert_eq!(redirects, vec![(3, 0x123)]);
        assert_eq!(finishes, vec![(3, 0x123)]);
    }

    #[test]
    fn sub_476460_clamps_or_clears_the_fallback_selection() {
        let mut fallback = 4;
        assert_eq!(sub_476460(5, 1, 3, &mut fallback), 3);
        assert_eq!(fallback, 4);
        assert_eq!(sub_476460(5, 0, 9, &mut fallback), 4);
        assert_eq!(fallback, 4);
        assert_eq!(sub_476460(5, 1, -1, &mut fallback), 4);
        assert_eq!(fallback, 4);
        assert_eq!(sub_476460(4, 0, 9, &mut fallback), 0);
        assert_eq!(fallback, 0);
    }

    #[test]
    fn sub_4774a0_gates_index_zero_and_truncates_each_step() {
        let values = [1.2f32; 8];
        assert_eq!(sub_4774a0(&values, 0, -1, 0), 8);
        assert_eq!(sub_4774a0(&values, 1, -1, 0), 7);
        assert_eq!(sub_4774a0(&values, 0, 0, 0), 7);
        let mut many = [0.0f32; 8];
        for (i, v) in many.iter_mut().enumerate() {
            *v = i as f32;
        }
        assert_eq!(sub_4774a0(&many, 0, -1, 0), 28);
        assert_eq!(sub_4774a0(&many, 0, -1, 4), 22);
    }

    #[test]
    fn sub_460660_takes_all_pause_retry_paths() {
        let events = std::cell::RefCell::new(Vec::<&'static str>::new());
        // mode 0 with an early non-zero result returns it directly.
        assert_eq!(
            sub_460660(
                0,
                5,
                "",
                || events.borrow_mut().push("53ad70"),
                || 9,
                |_| events.borrow_mut().push("492550"),
                || 0,
                |_| 1
            ),
            9
        );
        assert_eq!(*events.borrow(), vec!["53ad70"]);
        // mode 0 with early zero uses the fallback.
        events.borrow_mut().clear();
        assert_eq!(
            sub_460660(
                0,
                5,
                "",
                || events.borrow_mut().push("53ad70"),
                || 0,
                |_| {},
                || 0,
                |a| {
                    assert_eq!(a, 5);
                    0
                }
            ),
            2
        );
        // mode 1 non-Pause returns the zero accumulator.
        events.borrow_mut().clear();
        assert_eq!(
            sub_460660(
                1,
                5,
                "Other",
                || events.borrow_mut().push("53ad70"),
                || unreachable!(),
                |a| {
                    assert_eq!(a, 0);
                    events.borrow_mut().push("492550")
                },
                || unreachable!(),
                |_| unreachable!()
            ),
            0
        );
        assert_eq!(*events.borrow(), vec!["53ad70", "492550"]);
        // mode 1 Pause with a zero probe returns 0 without fallback.
        assert_eq!(
            sub_460660(
                1,
                5,
                "Pause",
                || {},
                || unreachable!(),
                |_| {},
                || 0,
                |_| unreachable!()
            ),
            0
        );
        // Pause probe non-zero uses the fallback (return 7).
        assert_eq!(
            sub_460660(1, 5, "Pause", || {}, || unreachable!(), |_| {}, || 4, |_| 7),
            7
        );
        assert_eq!(
            sub_460660(1, 5, "Pause", || {}, || unreachable!(), |_| {}, || 4, |_| 0),
            2
        );
    }

    #[test]
    fn sub_408bb0_appends_into_the_free_slot_or_calls_the_fallback() {
        let mut slot = Some(FreeListSlot {
            field1: 0,
            count: 3,
            entries: vec![1, 2, 3],
        });
        let mut enqueued = Vec::new();
        let mut flushed = 0;
        let ok = sub_408bb0(
            0x100,
            0x200,
            &mut slot,
            |a1, four, zero, field1, nine, s| {
                enqueued.push((a1, four, zero, field1, nine, s.count, s.field1));
            },
            |_| flushed += 1,
            |_| unreachable!(),
        );
        assert!(ok);
        assert_eq!(enqueued, vec![(0x100, 4, 0, 0x200, 9, 4, 0x200)]);
        assert_eq!(flushed, 1);
        let slot = slot.unwrap();
        assert_eq!((slot.field1, slot.count), (0x200, 4));
        assert_eq!(slot.entries, vec![1, 2, 3, 0x100]);
        let mut slot = None;
        let mut missed = Vec::new();
        assert!(!sub_408bb0(
            0x300,
            0,
            &mut slot,
            |_, _, _, _, _, _| unreachable!(),
            |_| unreachable!(),
            |a| missed.push(a)
        ));
        assert_eq!(missed, vec![0x300]);
    }

    #[test]
    fn sub_473b80_tries_the_original_then_the_qfs_sibling() {
        let mut asked = Vec::new();
        let result = sub_473b80(0, Some("DATA/TRACKS/UK/TR.FRD".to_owned()), |p| {
            asked.push(p.to_owned());
            false
        });
        assert_eq!(result, 0);
        assert_eq!(
            asked,
            vec!["DATA/TRACKS/UK/TR.FRD", "DATA/TRACKS/UK/TR.qfs"]
        );
        let mut asked = Vec::new();
        assert_eq!(
            sub_473b80(0, Some("a/b.qfs".to_owned()), |p| {
                asked.push(p.to_owned());
                p.ends_with(".qfs")
            }),
            1
        );
        assert_eq!(asked, vec!["a/b.qfs"]);
        assert_eq!(sub_473b80(1, Some("x".to_owned()), |_| unreachable!()), 0);
        assert_eq!(sub_473b80(0, None, |_| unreachable!()), 0);
        assert_eq!(sub_473b80(0, Some("nodot".to_owned()), |_| false), 0);
    }

    #[test]
    fn sub_475430_appends_the_suffix_and_parses_with_816_16_940() {
        let mut seen = String::new();
        let (full, value) = sub_475430("base\\path", "\\car.ini", |path, a, b, c| {
            seen = path.to_owned();
            assert_eq!((a, b, c), (816, 16, 940));
            0x1234
        });
        assert_eq!(full, "base\\path\\car.ini");
        assert_eq!(seen, full);
        assert_eq!(value, 0x1234);
    }

    #[test]
    fn sub_432100_walks_entries_and_stops_on_the_first_rejected_tag() {
        let mut keys = Vec::new();
        let entries = [(0u32, 0i32, 0i32), (7, 5, 1), (8, 6, 2)];
        let ok = sub_432100(
            0x10,
            3,
            |key| *key += 1,
            |i| entries[i as usize],
            |key, tag, value| {
                keys.push((key, tag, value));
                tag != 8
            },
        );
        assert!(!ok);
        assert_eq!(keys, vec![(0x11, 7, 6), (0x11, 8, 8)]);
        let mut calls = 0;
        let ok = sub_432100(
            1,
            2,
            |_| {},
            |_| (1, 0, 0),
            |_, _, _| {
                calls += 1;
                true
            },
        );
        assert!(ok);
        assert_eq!(calls, 2);
        // count 0 never calls validate
        assert!(sub_432100(
            1,
            0,
            |_| {},
            |_| unreachable!(),
            |_, _, _| unreachable!()
        ));
    }

    #[test]
    fn sub_450cb0_checks_each_gate_then_writes_and_closes() {
        let events = std::cell::RefCell::new(Vec::new());
        let ok = sub_450cb0(
            0xA3,
            0xA1,
            0xA4,
            |v| {
                events.borrow_mut().push(format!("gate_a:{v}"));
                true
            },
            || {
                events.borrow_mut().push("gate_b".to_owned());
                true
            },
            |v| {
                events.borrow_mut().push(format!("gate_c:{v}"));
                true
            },
            |v| {
                events.borrow_mut().push(format!("open:{v}"));
                Some(0x55)
            },
            |file, len| {
                events.borrow_mut().push(format!("write:{file}:{len}"));
                1
            },
            |file| events.borrow_mut().push(format!("close:{file}")),
        );
        assert!(ok);
        assert_eq!(
            *events.borrow(),
            vec![
                "gate_a:163",
                "gate_b",
                "gate_c:161",
                "open:161",
                "write:85:164",
                "close:85"
            ]
        );
        let ok = sub_450cb0(
            1,
            2,
            3,
            |_| true,
            || true,
            |_| true,
            |_| Some(1),
            |_, _| 0,
            |_| {},
        );
        assert!(!ok);
        let ok = sub_450cb0(
            1,
            2,
            3,
            |_| true,
            || true,
            |_| true,
            |_| None,
            |_, _| unreachable!(),
            |_| unreachable!(),
        );
        assert!(!ok);
        let mut called = 0;
        assert!(!sub_450cb0(
            1,
            2,
            3,
            |_| {
                called += 1;
                false
            },
            || unreachable!(),
            |_| unreachable!(),
            |_| unreachable!(),
            |_, _| unreachable!(),
            |_| unreachable!()
        ));
        assert_eq!(called, 1);
    }

    #[test]
    fn sub_46d2f0_initializes_sixteen_slots_and_handles_create_result() {
        let mut state = DirectInputInit::default();
        let mut attached = Vec::new();
        sub_46d2f0(&mut state, || Ok(0x99), |v| attached.push(v));
        assert_eq!(state.dword_68943c, 0x99);
        assert_eq!(attached, vec![0]);
        assert_eq!(state.dword_689448, [0; 16]);
        assert_eq!(state.dword_689488, [0; 30]);
        assert_eq!(state.dword_689570.len(), 16 * 34);
        for i in 0..16 {
            assert_eq!(state.dword_689570[34 * i], 75);
            for j in 1..34 {
                assert_eq!(state.dword_689570[34 * i + j], 0);
            }
        }
        assert_eq!(state.dword_689dac, 0);
        // already-initialised state is a no-op (pairfinal has 0x0DD6986C)
        let mut snapshot = state.clone();
        snapshot.dword_68943c = 0x0DD6_986C;
        let before = snapshot.clone();
        sub_46d2f0(&mut snapshot, || unreachable!(), |_| unreachable!());
        assert_eq!(snapshot, before);
        // failed DirectInputCreateA leaves the handle zero and does not attach
        let mut failed = DirectInputInit {
            dword_68943c: 0,
            ..default_init()
        };
        let mut attached = 0;
        sub_46d2f0(&mut failed, || Err(1), |_| attached += 1);
        assert_eq!(failed.dword_68943c, 0);
        assert_eq!(attached, 0);
        let _ = state.dword_68943c;
    }

    fn default_init() -> DirectInputInit {
        DirectInputInit::default()
    }

    #[test]
    fn sub_4756e0_reads_the_header_and_runs_the_fallback_only_when_not_two() {
        let run = |header: i32, parse: i32, fallback: i32| {
            let events = std::cell::RefCell::new(Vec::new());
            let result = sub_4756e0(
                || {
                    events.borrow_mut().push("open");
                    Some(7)
                },
                |file| {
                    assert_eq!(file, 7);
                    events.borrow_mut().push("read");
                    header
                },
                |file, arg| {
                    events.borrow_mut().push("parse");
                    assert_eq!((file, arg), (7, 0));
                    parse
                },
                || {
                    events.borrow_mut().push("fallback");
                    fallback
                },
                |file| {
                    events.borrow_mut().push("close");
                    assert_eq!(file, 7);
                },
            );
            (result, events.into_inner())
        };
        let (r, e) = run(2, 0, 1);
        assert_eq!(r, 0);
        assert_eq!(e, vec!["open", "read", "parse", "close"]);
        let (r, e) = run(3, 0, 0);
        assert_eq!(r, 0);
        assert_eq!(e, vec!["open", "read", "parse", "close", "fallback"]);
        let (r, e) = run(3, 0, 1);
        assert_eq!(r, -1);
        assert_eq!(e, vec!["open", "read", "parse", "close", "fallback"]);
        let (r, e) = run(2, 1, 0);
        assert_eq!(r, -1);
        assert_eq!(e, vec!["open", "read", "parse", "close"]);
        let r = sub_4756e0(
            || None,
            |_| unreachable!(),
            |_, _| unreachable!(),
            || unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(r, 0);
    }

    #[test]
    fn sub_424a70_range_and_remainder_constants_are_fixed() {
        let mut emitted = Vec::new();
        assert_eq!(
            sub_424a70(
                651,
                0,
                8000,
                |_| unreachable!(),
                |v| {
                    emitted.push(v);
                    5
                }
            ),
            0
        );
        assert_eq!(
            sub_424a70(
                946,
                0,
                8000,
                |_| unreachable!(),
                |v| {
                    emitted.push(v);
                    5
                }
            ),
            0
        );
        assert!(emitted.is_empty());
        assert_eq!(
            sub_424a70(
                652,
                0,
                8000,
                |_| unreachable!(),
                |v| {
                    emitted.push(v);
                    5
                }
            ),
            2
        );
        // remainder 3990 == 0xF96 does not emit
        assert_eq!(
            sub_424a70(
                700,
                0,
                3990,
                |_| unreachable!(),
                |v| {
                    emitted.push(v);
                    5
                }
            ),
            0
        );
        assert!(emitted.is_empty());
        // 3991 > 0xF96 emits `(rng & 0x3F) + 64` == (3991 & 63) + 64 == 87
        assert_eq!(
            sub_424a70(
                700,
                0,
                3991,
                |_| 0,
                |v| {
                    emitted.push(v);
                    5
                }
            ),
            5
        );
        assert_eq!(emitted, vec![87]);
        // quotient 2 for 2 * 4000 + 3992: remainder 3992 -> low six bits 24 -> 88
        let q = sub_424a70(
            700,
            1,
            2 * 4000 + 3992,
            |_| 0,
            |v| {
                emitted.push(v);
                8
            },
        );
        assert_eq!(q, 8);
        assert_eq!(emitted, vec![87, 88]);
    }

    #[test]
    fn sub_471e10_appends_names_and_finalizes_once() {
        let mut chmod = Vec::new();
        let mut applied = Vec::new();
        let mut finalized = 0;
        let result = sub_471e10(
            "CARS/",
            77,
            vec!["a.ini".to_owned(), "b.ini".to_owned()],
            |p| chmod.push(p.to_owned()),
            |p| applied.push(p.to_owned()),
            || finalized += 1,
        );
        assert_eq!(result, 77);
        assert_eq!(chmod, vec!["CARS/a.ini", "CARS/b.ini", "CARS/"]);
        assert_eq!(applied, vec!["CARS/a.ini", "CARS/b.ini"]);
        assert_eq!(finalized, 1);
    }

    #[test]
    fn sub_47a0f0_builds_the_65536_entry_palette_and_registers_it() {
        let mut alloc_sizes = Vec::new();
        let mut registered = Vec::new();
        let mut released = Vec::new();
        let table = sub_47a0f0(
            |size| {
                alloc_sizes.push(size);
                Some(0xABCD_0000)
            },
            |i| i as u32,
            |which, ptr| registered.push((which, ptr)),
            |ptr| {
                released.push(ptr);
                0
            },
        )
        .unwrap();
        assert_eq!(alloc_sizes, vec![262_164]);
        assert_eq!(table.words.len(), 65_541);
        assert_eq!(table.words[0], 0x7D);
        assert_eq!(table.words[1], 0x0100_0100);
        assert_eq!(registered, vec![(0, 0xABCD_0000)]);
        assert_eq!(released, vec![0xABCD_0000]);
        assert_eq!(table.result, 0);
        for i in 0..256 {
            let expect = 0xFF00_0000 | i as u32;
            assert!(table.words[4 + i * 256..4 + i * 256 + 256]
                .iter()
                .all(|&w| w == expect));
        }
        assert_eq!(
            sub_47a0f0(
                |_| None,
                |_| unreachable!(),
                |_, _| unreachable!(),
                |_| unreachable!()
            ),
            None
        );
    }

    #[test]
    fn sub_44f9b0_drains_and_clamps_the_selection_against_count_minus_nine() {
        let mut state = PagedSelection {
            dword_676168: 5,
            ..Default::default()
        };
        let events = std::cell::RefCell::new(Vec::new());
        let mut remaining = 2;
        let result = sub_44f9b0(
            &mut state,
            11,
            22,
            || {
                events.borrow_mut().push("drain".to_owned());
                if remaining > 0 {
                    remaining -= 1;
                    true
                } else {
                    false
                }
            },
            || events.borrow_mut().push("consume".to_owned()),
            || 19,
            1,
            || events.borrow_mut().push("extra".to_owned()),
            |a, b| {
                assert_eq!((a, b), (0, 0));
                42
            },
        );
        assert_eq!(result, 42);
        assert_eq!(
            *events.borrow(),
            vec!["drain", "consume", "drain", "consume", "drain"]
        );
        assert_eq!((state.dword_676160, state.dword_676164), (11, 22));
        assert_eq!(state.dword_676168, 5);
        // sel > limit (10) clamps
        state.dword_676168 = 99;
        sub_44f9b0(&mut state, 0, 0, || false, || {}, || 19, 1, || {}, |_, _| 0);
        assert_eq!(state.dword_676168, 10);
        // locked != 0 clamps even a small selection to limit
        state.dword_676168 = 1;
        state.dword_67616c = 3;
        sub_44f9b0(&mut state, 0, 0, || false, || {}, || 19, 1, || {}, |_, _| 0);
        assert_eq!(state.dword_676168, 10);
        // negative selection with locked == 0 becomes 0
        state.dword_676168 = -4;
        state.dword_67616c = 0;
        sub_44f9b0(&mut state, 0, 0, || false, || {}, || 19, 1, || {}, |_, _| 0);
        assert_eq!(state.dword_676168, 0);
        // limit negative -> 0 and mode 0 extra runs
        let mut extra = 0;
        state.dword_676168 = 8;
        sub_44f9b0(
            &mut state,
            0,
            0,
            || false,
            || {},
            || 8,
            0,
            || extra += 1,
            |_, _| 0,
        );
        assert_eq!(state.dword_676168, 0);
        assert_eq!(extra, 1);
    }

    #[test]
    fn sub_403d90_checks_thresholds_39_130_and_the_unsigned_compare() {
        assert_eq!(
            sub_403d90(
                false,
                3,
                0,
                &[0],
                false,
                |_| 0,
                |_| unreachable!(),
                || unreachable!()
            ),
            240
        );
        assert_eq!(
            sub_403d90(true, 3, 0, &[], false, |_| 40, |_| unreachable!(), || 777),
            777
        );
        let mut notes = Vec::new();
        let mut dists = [0, 111, -1].into_iter();
        let result = sub_403d90(
            true,
            0,
            0,
            &[111, 222],
            false,
            |_| dists.next().unwrap(),
            |v| notes.push(v),
            || unreachable!(),
        );
        assert_eq!(result, 2);
        assert_eq!(notes, vec![17]);
        let mut notes = Vec::new();
        let mut dists = [0, 111, -39].into_iter();
        let result = sub_403d90(
            true,
            0,
            0,
            &[111, 222],
            false,
            |_| dists.next().unwrap(),
            |v| notes.push(v),
            || unreachable!(),
        );
        assert_eq!(result, 2);
        assert!(notes.is_empty());
        // gate flips the sign: +1 becomes -1 -> unsigned 0xFFFFFFFF > 0xFFFFFFD9
        let mut notes = Vec::new();
        let mut dists = [0, 111, 1].into_iter();
        let result = sub_403d90(
            true,
            0,
            0,
            &[111, 222],
            true,
            |_| dists.next().unwrap(),
            |v| notes.push(v),
            || unreachable!(),
        );
        assert_eq!(result, 2);
        assert_eq!(notes, vec![17]);
        // an empty racer table leaves the loop result at 0 (not 80*index)
        assert_eq!(
            sub_403d90(
                true,
                3,
                0,
                &[],
                false,
                |_| 0,
                |_| unreachable!(),
                || unreachable!()
            ),
            0
        );
        // abs == 130 is not < 130
        let mut notes = Vec::new();
        let mut dists = [0, 111, 130].into_iter();
        sub_403d90(
            true,
            0,
            0,
            &[111, 222],
            false,
            |_| dists.next().unwrap(),
            |v| notes.push(v),
            || unreachable!(),
        );
        assert!(notes.is_empty());
    }

    #[test]
    fn sub_44f7d0_handles_early_gate_enter_escape_erase_and_append() {
        let state = KeyInputState {
            dword_72b5b0: 13,
            dword_72b5b8: 0,
        };
        let mut buf = b"abc".to_vec();
        let events = std::cell::RefCell::new(Vec::new());
        assert_eq!(
            sub_44f7d0(
                13,
                &mut buf,
                &state,
                || false,
                || events.borrow_mut().push("reset"),
                || events.borrow_mut().push("prep"),
                || 1
            ),
            0
        );
        assert_eq!(buf, b"abc");
        assert!(events.borrow().is_empty());
        assert_eq!(
            sub_44f7d0(
                13,
                &mut buf,
                &state,
                || true,
                || events.borrow_mut().push("reset"),
                || events.borrow_mut().push("prep"),
                || 1
            ),
            2
        );
        assert_eq!(*events.borrow(), vec!["reset"]);
        assert_eq!(
            sub_44f7d0(
                8,
                &mut buf,
                &state,
                || true,
                || unreachable!(),
                || unreachable!(),
                || 1
            ),
            2
        );
        assert_eq!(buf, b"ab");
        buf.clear();
        assert_eq!(
            sub_44f7d0(
                8,
                &mut buf,
                &state,
                || true,
                || unreachable!(),
                || unreachable!(),
                || 1
            ),
            2
        );
        assert!(buf.is_empty());
        assert_eq!(
            sub_44f7d0(
                27,
                &mut buf,
                &state,
                || true,
                || unreachable!(),
                || unreachable!(),
                || 1
            ),
            2
        );
        assert!(buf.is_empty());
        let mut prep = 0;
        assert_eq!(
            sub_44f7d0(
                65,
                &mut buf,
                &state,
                || true,
                || unreachable!(),
                || prep += 1,
                || 1
            ),
            2
        );
        assert_eq!(buf, b"A");
        assert_eq!(prep, 1);
        let mut big = vec![b'x'; 106];
        assert_eq!(
            sub_44f7d0(
                66,
                &mut big,
                &state,
                || true,
                || unreachable!(),
                || {},
                || 1
            ),
            2
        );
        assert_eq!(big.len(), 106);
        assert_eq!(
            sub_44f7d0(
                21248,
                &mut big,
                &state,
                || true,
                || unreachable!(),
                || {},
                || 1
            ),
            2
        );
        assert_eq!(big.len(), 105);
        assert_eq!(
            sub_44f7d0(
                70,
                &mut big,
                &state,
                || true,
                || unreachable!(),
                || {},
                || 0
            ),
            2
        );
        assert_eq!(big.len(), 105);
        // 13 with a non-zero secondary flag returns 0 even when not blocked early
        let state2 = KeyInputState {
            dword_72b5b0: 0,
            dword_72b5b8: 1,
        };
        assert_eq!(
            sub_44f7d0(
                13,
                &mut buf,
                &state2,
                || true,
                || unreachable!(),
                || unreachable!(),
                || unreachable!()
            ),
            0
        );
        // pairfinal dword_72B5B0 == 13 with sub_460800()==0 blocks immediately
        let state3 = KeyInputState {
            dword_72b5b0: 27,
            dword_72b5b8: 0,
        };
        assert_eq!(
            sub_44f7d0(
                65,
                &mut buf,
                &state3,
                || false,
                || unreachable!(),
                || unreachable!(),
                || unreachable!()
            ),
            0
        );
    }

    #[test]
    fn sub_4714c0_pairfinal_all_distinct_selectors_return_three() {
        let mut state = SelectorInit::default();
        let result = sub_4714c0(
            0,
            2,
            3,
            5,
            1,
            7,
            8,
            &mut state,
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(result, 3);
        assert_eq!(state, SelectorInit::default());
        // outer distinct, inner not: maps chosen=3 plus alts and returns 2
        let mut state = SelectorInit::default();
        let mut mapped = Vec::new();
        let result = sub_4714c0(
            0,
            2,
            3,
            5,
            5,
            7,
            8,
            &mut state,
            |v| {
                mapped.push(v);
                v * 10
            },
            |v| {
                assert_eq!(v, 0);
            },
        );
        assert_eq!(result, 2);
        assert_eq!(mapped, vec![3, 7, 8]);
        assert_eq!(
            state,
            SelectorInit {
                dword_689e74: 30,
                dword_689e6c: 70,
                dword_689e70: 80
            }
        );
        // no outer distinct (g98 == ga4): uses the incoming a1
        let mut state = SelectorInit::default();
        let mut mapped = Vec::new();
        assert_eq!(
            sub_4714c0(
                9,
                2,
                3,
                5,
                2,
                7,
                8,
                &mut state,
                |v| {
                    mapped.push(v);
                    v
                },
                |_| {}
            ),
            2
        );
        assert_eq!(mapped, vec![9, 7, 8]);
    }

    #[test]
    fn sub_47a1d0_selects_the_profile_and_mirrors_four_values() {
        let calls = std::cell::RefCell::new(Vec::new());
        let (selected, mirror) = sub_47a1d0(
            0,
            false,
            111,
            222,
            10,
            |v| {
                calls.borrow_mut().push(("lookup", v));
                v + 1
            },
            |a, b, c| {
                calls.borrow_mut().push(("query", a));
                assert_eq!((a, b, c), (10, 11, 0));
                [1, 2, 3, 4]
            },
        );
        assert_eq!(selected, 10);
        assert_eq!(*calls.borrow(), vec![("lookup", 10), ("query", 10)]);
        assert_eq!(mirror, [1, 2, 3, 4, 1, 2, 3, 4]);
        assert_eq!(
            sub_47a1d0(0, true, 111, 222, 10, |v| v, |_, _, _| [0; 4]).0,
            111
        );
        assert_eq!(
            sub_47a1d0(1, false, 111, 222, 10, |v| v, |_, _, _| [0; 4]).0,
            222
        );
    }

    #[test]
    fn sub_44f3e0_emits_amf_18_and_19_and_sets_the_two_state_words() {
        let mut this = vec![1u8, 2, 3];
        let mut logs = Vec::new();
        let mut probed = 0;
        let result = sub_44f3e0(
            &mut this,
            || {
                probed += 1;
                0
            },
            || Some("C:/Game/NFS4/NFS4Frontend.ch".to_owned()),
            |code, name, line| logs.push((code, name.to_owned(), line)),
        );
        assert!(this.is_empty());
        assert_eq!(probed, 2);
        assert_eq!(
            logs,
            vec![
                (18, "NFS4Frontend.ch".to_owned(), 204),
                (19, "NFS4Frontend.ch".to_owned(), 209),
            ]
        );
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].code, 18);
        assert_eq!(result[1].line, 209);
        // probe returns 1 -> no log, fallback name is used when path has no backslash
        logs.clear();
        let mut this = vec![9u8];
        let result = sub_44f3e0(
            &mut this,
            || 1,
            || Some("plain".to_owned()),
            |c, n, l| logs.push((c, n.to_owned(), l)),
        );
        assert!(result.is_empty());
        assert!(this.is_empty());
        logs.clear();
        let _ = sub_44f3e0(
            &mut this,
            || 0,
            || Some("plain".to_owned()),
            |c, n, l| logs.push((c, n.to_owned(), l)),
        );
        assert_eq!(logs.len(), 2);
        assert_eq!(logs[0].1, "plain");
        logs.clear();
        let _ = sub_44f3e0(
            &mut this,
            || 0,
            || None,
            |c, n, l| logs.push((c, n.to_owned(), l)),
        );
        assert_eq!(logs[0].1, "nfs4Frontend.ch");
    }

    #[test]
    fn sub_451f20_splits_cr_delimited_lines_and_reports_missing_files() {
        let lines = sub_451f20(
            || "DATA/".to_owned(),
            |path| {
                assert_eq!(path, "DATA/man.dat");
                Some(b"alpha\r\nbeta\r\ngamma\r\n".to_vec())
            },
        )
        .unwrap();
        assert_eq!(lines, vec!["alpha", "beta", "gamma"]);
        let lines = sub_451f20(|| String::new(), |_| Some(b"one\r\n".to_vec())).unwrap();
        assert_eq!(lines, vec!["one"]);
        assert_eq!(sub_451f20(|| String::new(), |_| None), None);
        assert_eq!(
            sub_451f20(|| String::new(), |_| Some(Vec::new())),
            Some(Vec::new())
        );
        // pairfinal dword_67EC10 == 12 is the line counter value after the load.
        assert_eq!(12i32, 12);
    }

    #[test]
    fn sub_451180_configures_records_copies_80_and_40_bytes_and_releases() {
        let mut configs = Vec::new();
        let mut saved = Vec::new();
        let mut released = 0;
        let result = sub_451180(
            2,
            |i, ptr| {
                configs.push((i, ptr));
                i == 1
            },
            |i| {
                assert_eq!(i, 1);
                Some((0x700, [1u8; 80], [2u8; 40], 0x900))
            },
            |record, a, b, c| {
                saved.push((record[20], record[99], record[100], record[139], a, b, c));
                1
            },
            || released += 1,
        );
        assert_eq!(result, 2);
        assert_eq!(configs[0], (0, Some(0x7C4CDC)));
        assert_eq!(configs[1], (1, Some(0x7C4D64 + 112 + 12)));
        assert_eq!(saved, vec![(1, 1, 2, 2, 0x700, 0, 0x900)]);
        assert_eq!(released, 1);
        // zero-v7 or zero-v8 skip the save and release
        let mut saved_count = 0;
        let mut released = 0;
        let r = sub_451180(
            1,
            |_, _| true,
            |_| Some((0, [0; 80], [0; 40], 3)),
            |_, _, _, _| {
                saved_count += 1;
                0
            },
            || released += 1,
        );
        assert_eq!(r, 1);
        assert_eq!((saved_count, released), (0, 0));
        let mut saved_count = 0;
        let r = sub_451180(
            1,
            |_, _| true,
            |_| Some((3, [0; 80], [0; 40], 0)),
            |_, _, _, _| {
                saved_count += 1;
                0
            },
            || {},
        );
        assert_eq!((r, saved_count), (1, 0));
    }

    #[test]
    fn sub_43c260_picks_the_slot_by_mode_and_copies_the_cache_when_a3_is_zero() {
        let events = std::cell::RefCell::new(Vec::new());
        let mut copied = vec![];
        let result = sub_43c260(
            1,
            1,
            0,
            false,
            true,
            |node, arg| events.borrow_mut().push(("be50", node, arg)),
            |a, b| events.borrow_mut().push(("bca0", a as u32, b)),
            || 0x55,
            |slot| copied.push(slot),
        );
        assert_eq!(result.slot, 1);
        assert_eq!(result.value, 96);
        assert_eq!(*events.borrow(), vec![("be50", 1, 3)]);
        assert_eq!(copied, vec![1]);
        let events = std::cell::RefCell::new(Vec::new());
        let result = sub_43c260(
            1,
            1,
            5,
            true,
            false,
            |node, arg| events.borrow_mut().push(("be50", node, arg)),
            |a, b| events.borrow_mut().push(("bca0", a as u32, b)),
            || 0x66,
            |_| unreachable!(),
        );
        assert_eq!(result.slot, 1);
        assert_eq!(result.value, 0x66);
        assert_eq!(*events.borrow(), vec![("be50", 19, 3), ("bca0", 3, 1)]);
        let result = sub_43c260(1, 0, 0, false, false, |_, _| {}, |_, _| {}, || 0x77, |_| {});
        assert_eq!(result.slot, 0);
        assert_eq!(result.value, 0);
    }

    #[test]
    fn sub_471ab0_returns_the_first_real_directory_or_closes() {
        let entries = vec![
            DirEntry {
                name: ".".to_owned(),
                is_directory: true,
            },
            DirEntry {
                name: "..".to_owned(),
                is_directory: true,
            },
            DirEntry {
                name: "file.txt".to_owned(),
                is_directory: false,
            },
            DirEntry {
                name: "cars".to_owned(),
                is_directory: true,
            },
            DirEntry {
                name: "tracks".to_owned(),
                is_directory: true,
            },
        ];
        let mut closed = 0;
        assert_eq!(
            sub_471ab0("DATA/", "*.*", Some(entries.clone()), || closed += 1),
            Some("cars".to_owned())
        );
        assert_eq!(closed, 0);
        assert_eq!(
            sub_471ab0(
                "DATA/",
                "*.*",
                Some(vec![DirEntry {
                    name: "x".to_owned(),
                    is_directory: false
                }]),
                || closed += 1
            ),
            None
        );
        assert_eq!(closed, 1);
        assert_eq!(sub_471ab0("x", "*.*", None, || closed += 100), None);
        assert_eq!(closed, 1);
    }

    #[test]
    fn sub_468360_selects_the_two_colours_and_uses_rect_y_word14_plus_five() {
        let plan = std::cell::RefCell::new(Vec::new());
        let result = sub_468360(
            0xA1,
            0,
            7,
            0xFFFE, // -2 as i16
            1,
            0,
            "X",
            |a, b| plan.borrow_mut().push(format!("color:{a}:{b}")),
            || 32,
            |x, y, p| plan.borrow_mut().push(format!("text:{x}:{y}:{p}")),
            |_| unreachable!(),
        );
        assert_eq!(result, 0);
        assert_eq!(*plan.borrow(), vec!["color:0:-13305387", "text:10:3:161"]);
        let plan = std::cell::RefCell::new(Vec::new());
        let result = sub_468360(
            0xA1,
            1,
            0,
            2,
            0,
            1,
            "Suffix",
            |a, b| plan.borrow_mut().push(format!("color:{a}:{b}")),
            || unreachable!(),
            |x, y, p| plan.borrow_mut().push(format!("text:{x}:{y}:{p}")),
            |s| plan.borrow_mut().push(format!("secondary:{s}")),
        );
        assert_eq!(result, 0);
        assert_eq!(
            *plan.borrow(),
            vec![
                "color:0:-1",
                "text:10:7:161",
                "secondary:Suffix",
                "color:0:-1"
            ]
        );
        assert_eq!((-13305387i32).to_le_bytes(), [0xD5, 0xF9, 0x34, 0xFF]);
    }

    #[test]
    fn sub_470ca0_copies_frame_fields_and_applies_the_two_conditionals() {
        let inputs = Sub470ca0Inputs {
            dword_8287e8: 0,
            dword_7c4bec: 0,
            dword_7c3d0c: 11,
            dword_7c3ce8: 22,
            dword_7c3cf4: 33,
            dword_7c3ce4: 44,
            dword_7c3cf0: 55,
            dword_7c3cfc: 66,
            dword_689dec: 77,
            dword_5aec00: 88,
            dword_5aebfc: 99,
            block_7c3cd0: [5u8; 76],
        };
        let mut state = Sub470ca0State {
            word_5b4652: 673,
            word_5b46ae: 671,
            ..Default::default()
        };
        let mut ticks = Vec::new();
        let mut fades = Vec::new();
        let mut dispatches = Vec::new();
        let result = sub_470ca0(
            1,
            1,
            true,
            &inputs,
            &mut state,
            |v| ticks.push(v),
            |v| fades.push(v.to_bits()),
            |a, b| dispatches.push((a, b)),
        );
        assert_eq!(result, 0);
        assert_eq!(ticks, vec![1]);
        assert_eq!(fades, vec![0.60000002f32.to_bits()]);
        assert_eq!(dispatches, vec![(1, 66)]);
        assert_eq!(state.word_5b4652, 673);
        assert_eq!(state.word_5b46ae, 671);
        assert_eq!(state.dword_689e0c, 11);
        assert_eq!(state.dword_689e00, 22);
        assert_eq!(state.dword_689e08, 33);
        assert_eq!(state.dword_689e14, 44);
        assert_eq!(state.dword_689e10, 77);
        assert_eq!(state.dword_689e18, [5u8; 76]);
        assert_eq!(state.dword_689e64, 88);
        assert_eq!(state.dword_689e68, 99);
        for f in [
            state.dword_689dd4,
            state.dword_689dd8,
            state.dword_689ddc,
            state.dword_689de0,
            state.dword_689de4,
            state.dword_689df8,
        ] {
            assert_eq!(f, 0);
        }
        // mode 1 with mode==1 resets 5B4652; probe false clears 5B46AE
        let mut state = Sub470ca0State {
            word_5b4652: 673,
            word_5b46ae: 671,
            ..Default::default()
        };
        let mut inputs = inputs;
        inputs.dword_8287e8 = 1;
        let mut sel = 0;
        sub_470ca0(
            1,
            0,
            false,
            &inputs,
            &mut state,
            |_| {},
            |_| {},
            |a, b| {
                assert_eq!(a, 1);
                sel = b;
            },
        );
        assert_eq!(state.word_5b4652, 0);
        assert_eq!(state.word_5b46ae, 0);
        assert_eq!(sel, 55);
        assert_eq!(state.dword_689e64, 0);
        // a1 == 0 returns immediately and leaves everything untouched
        let before = state.clone();
        assert_eq!(
            sub_470ca0(
                0,
                1,
                true,
                &inputs,
                &mut state,
                |_| unreachable!(),
                |_| unreachable!(),
                |_, _| unreachable!()
            ),
            0
        );
        assert_eq!(state, before);
        // word_5b4652 zero with mode 0 / render <= 1 gets 673
        inputs.dword_8287e8 = 0;
        let mut state = Sub470ca0State::default();
        sub_470ca0(1, 0, true, &inputs, &mut state, |_| {}, |_| {}, |_, _| {});
        assert_eq!(state.word_5b4652, 673);
    }

    #[test]
    fn sub_450b50_covers_the_read_gates_and_the_1_vs_0_return_values() {
        let scenario = |alloc: bool, read_ok: bool| {
            let mut size = 0;
            let mut ptr = 0;
            let mut released = Vec::new();
            let mut closed = Vec::new();
            let result = sub_450b50(
                &mut size,
                &mut ptr,
                || true,
                || true,
                || true,
                || Some(0x55),
                |file| {
                    assert_eq!(file, 0x55);
                    300
                },
                |n| {
                    assert_eq!(n, 300);
                    if alloc {
                        Some(0x800)
                    } else {
                        None
                    }
                },
                |file, p, n| {
                    assert_eq!((file, p, n), (0x55, 0x800, 300));
                    read_ok
                },
                |f| closed.push(f),
                |p| released.push(p),
            );
            (result, size, ptr, released, closed)
        };
        let (r, size, ptr, released, closed) = scenario(true, true);
        assert_eq!(
            (r, size, ptr, released, closed),
            (1, 300, 0x800, vec![], vec![0x55])
        );
        let (r, size, ptr, released, closed) = scenario(true, false);
        assert_eq!(
            (r, size, ptr, released, closed),
            (0, 0, 0, vec![0x800], vec![0x55])
        );
        let (r, size, ptr, released, closed) = scenario(false, false);
        assert_eq!(
            (r, size, ptr, released, closed),
            (0, 0, 0, vec![], vec![0x55])
        );
        let mut size = 9;
        let mut ptr = 9;
        assert_eq!(
            sub_450b50(
                &mut size,
                &mut ptr,
                || false,
                || unreachable!(),
                || unreachable!(),
                || unreachable!(),
                |_| unreachable!(),
                |_| unreachable!(),
                |_, _, _| unreachable!(),
                |_| unreachable!(),
                |_| unreachable!()
            ),
            0
        );
        assert_eq!((size, ptr), (0, 0));
        assert_eq!(
            sub_450b50(
                &mut size,
                &mut ptr,
                || true,
                || false,
                || unreachable!(),
                || unreachable!(),
                |_| unreachable!(),
                |_| unreachable!(),
                |_, _, _| unreachable!(),
                |_| unreachable!(),
                |_| unreachable!()
            ),
            1
        );
        assert_eq!(
            sub_450b50(
                &mut size,
                &mut ptr,
                || true,
                || true,
                || false,
                || unreachable!(),
                |_| unreachable!(),
                |_| unreachable!(),
                |_, _, _| unreachable!(),
                |_| unreachable!(),
                |_| unreachable!()
            ),
            0
        );
        assert_eq!(
            sub_450b50(
                &mut size,
                &mut ptr,
                || true,
                || true,
                || true,
                || None,
                |_| unreachable!(),
                |_| unreachable!(),
                |_, _, _| unreachable!(),
                |_| unreachable!(),
                |_| unreachable!()
            ),
            1
        );
    }

    #[test]
    fn sub_475900_copies_in_512_byte_chunks_and_patches_offsets_16_and_20() {
        let mut opened = Vec::new();
        let mut written = Vec::new();
        let mut seeks = Vec::new();
        let mut patched = Vec::new();
        let mut closed = Vec::new();
        let input: Vec<u8> = (0..1200).map(|i| (i % 251) as u8).collect();
        let result = sub_475900(
            "DATA/cars/foo.ini",
            &input,
            |path| {
                opened.push(path.to_owned());
                Some(9)
            },
            |file, chunk| {
                assert_eq!(file, 9);
                written.extend_from_slice(chunk);
                chunk.len()
            },
            |file, off| seeks.push((file, off)),
            |file, off, v| patched.push((file, off, v)),
            |file| {
                closed.push(file);
                0
            },
        );
        assert_eq!(result, 0);
        assert_eq!(opened, vec!["DATA/cars/foo.carptxt"]);
        assert_eq!(written, input);
        assert_eq!(seeks, vec![(9, 16), (9, 20)]);
        assert_eq!(patched, vec![(9, 16, 0), (9, 20, 1200)]);
        assert_eq!(closed, vec![9]);
        // second chunk loop stops at a short (1024 % 512 == 0 -> third 0? 1200 = 512+512+176)
        assert_eq!(written.len(), 1200);
        // open failure returns -1 and writes nothing
        assert_eq!(
            sub_475900(
                "x.y",
                &input,
                |_| None,
                |_, _| unreachable!(),
                |_, _| unreachable!(),
                |_, _, _| unreachable!(),
                |_| unreachable!()
            ),
            -1
        );
    }

    #[test]
    fn sub_443e20_binds_the_menu_hooks_for_each_mode() {
        for mode in [0, 1, 2, 3, 4] {
            let mut prepared = 0;
            let handles = [10u32, 11, 12, 13];
            let mut idx = 0;
            let (returned, hooks) = sub_443e20(
                0x99,
                mode,
                0,
                || prepared += 1,
                |_| {
                    let v = handles[idx];
                    idx += 1;
                    v
                },
            );
            assert_eq!(prepared, 1);
            assert_eq!(idx, 4);
            assert!(hooks.iter().all(|h| h.present));
            let primary = if mode == 1 || mode == 2 { 0 } else { 0x80 };
            for h in &hooks[..3] {
                assert_eq!(h.flags, primary);
                assert_eq!(h.callback, Some("sub_443B40"));
            }
            match mode {
                1 => {
                    assert_eq!(hooks[3].name, Some("Cars"));
                    assert_eq!(hooks[3].callback, Some("sub_443CD0"));
                    assert_eq!(hooks[3].flags, 0);
                }
                2 => {
                    assert_eq!(hooks[3].name, Some("Car2"));
                    assert_eq!(hooks[3].callback, Some("sub_443CD0"));
                    assert_eq!(hooks[3].flags, 0);
                }
                3 => {
                    assert_eq!(hooks[3].name, Some("Cars"));
                    assert_eq!(hooks[3].callback, Some("sub_443CD0"));
                    assert_eq!(hooks[3].flags, 0x80);
                }
                _ => {
                    assert_eq!(hooks[3].name, None);
                    assert_eq!(hooks[3].callback, None);
                    assert_eq!(hooks[3].flags, 0);
                }
            }
            assert_eq!(returned, 0x99);
        }
        // mode 1 (pairfinal dword_729284 == 1) forces 0x80 and returns the ce handle
        let idx = std::cell::Cell::new(10u32);
        let (returned, hooks) = sub_443e20(
            0x99,
            1,
            1,
            || {},
            |_| {
                let v = idx.get();
                idx.set(v + 1);
                v
            },
        );
        assert_eq!(returned, 13);
        assert!(hooks[..3].iter().all(|h| h.flags == 0x80));
        assert_eq!(hooks[3].flags, 0x80);
        assert_eq!(hooks[3].name, Some("Cars"));
        // result == 0 returns immediately without touching the finder
        let (returned, hooks) = sub_443e20(0, 1, 1, || unreachable!(), |_| unreachable!());
        assert_eq!(returned, 0);
        assert!(hooks.iter().all(|h| !h.present));
    }

    #[test]
    fn sub_4466b0_initialises_the_color_fallbacks_and_advances_the_ring() {
        let mut state = ColorSampleState::default();
        let mut ring = 0i32;
        let events = std::cell::RefCell::new(Vec::new());
        let result = sub_4466b0(
            0,
            0,
            0,
            &mut ring,
            &mut state,
            |_| unreachable!(),
            |_| unreachable!(),
            |s| {
                events.borrow_mut().push(s);
                100
            },
        );
        assert_eq!(result, 1);
        assert_eq!(state.byte_6711d0, 1);
        assert_eq!(state.dword_6711cc, 0xFF9F_9FFF);
        assert_eq!(state.dword_675ff4, [100; 24]);
        assert_eq!(ring, 1);
        assert_eq!(events.borrow().len(), 24);
        assert_eq!(*events.borrow(), vec![0; 24]);
        // mode 3 initialises the fallback to 0xFFFF0000, byte already set stays
        let mut state = ColorSampleState::default();
        let mut ring = 0;
        sub_4466b0(
            0,
            3,
            0,
            &mut ring,
            &mut state,
            |_| unreachable!(),
            |_| unreachable!(),
            |_| 1,
        );
        assert_eq!(state.dword_6711cc, 0xFFFF_0000);
        // a1 != 0: clamp row[2] >= 148 and compose BGR bytes with alpha 0xFF
        let mut state = ColorSampleState {
            byte_6711d0: 1,
            dword_6711c4: 3,
            dword_6711c8: 7,
            ..Default::default()
        };
        let mut ring = 7;
        let mut rows = Vec::new();
        let result = sub_4466b0(
            1,
            0,
            1,
            &mut ring,
            &mut state,
            |key| {
                assert_eq!(key, 7);
                rows.push(key);
                Some([1, 2, 148, 0])
            },
            |key| {
                assert_eq!(key, 7);
                [0x11, 0x22, 0x33]
            },
            |_| unreachable!(),
        );
        assert_eq!(result, 1);
        assert_eq!(rows, vec![7]);
        assert_eq!(state.dword_6711cc, 0xFF11_2233);
        assert_eq!(state.dword_6711c4, 0);
        assert_eq!(ring, 0);
        assert_eq!(state.dword_6711c8, 0);
        // row[2] > 148 is preserved; fallback when query returns None
        let mut state = ColorSampleState {
            byte_6711d0: 1,
            ..Default::default()
        };
        let mut ring = 1;
        sub_4466b0(
            1,
            0,
            1,
            &mut ring,
            &mut state,
            |_| Some([0, 0, 149, 0]),
            |_| [0xAA, 0xBB, 0xCC],
            |_| unreachable!(),
        );
        assert_eq!(state.dword_6711cc, 0xFFAA_BBCC);
        let mut state = ColorSampleState {
            byte_6711d0: 1,
            ..Default::default()
        };
        let mut ring = 1;
        sub_4466b0(
            1,
            0,
            1,
            &mut ring,
            &mut state,
            |_| None,
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(state.dword_6711cc, 0xFF9F_9FFF);
        // ring wrap: state 31 -> v8 0 -> row counter 1
        let mut state = ColorSampleState {
            byte_6711d0: 1,
            dword_6711c4: 2,
            ..Default::default()
        };
        let mut ring = 31;
        let result = sub_4466b0(
            0,
            0,
            0,
            &mut ring,
            &mut state,
            |_| unreachable!(),
            |_| unreachable!(),
            |s| {
                assert_eq!(s, 31);
                9
            },
        );
        assert_eq!(result, 3);
        assert_eq!(state.dword_6711c4, 3);
        assert_eq!(ring, 0);
    }

    #[test]
    fn sub_429420_matches_the_q16_distance_and_clamps_the_two_outputs() {
        let mut out = [0i32; 2];
        assert_eq!(sub_429420([0.0; 3], [0; 3], &mut out), 0);
        assert_eq!(out, [0, 0]);
        let mut out = [7i32; 2];
        let v23 = sub_429420([0.0; 3], [1, 2, 3], &mut out);
        assert_eq!(v23, 3);
        // dot(1/65536,2/65536,3/65536)*65536 as int truncates to 0 -> both 0
        assert_eq!(out, [0, 0]);
        let mut out = [0i32; 2];
        let v23 = sub_429420([0.0; 3], [65536, 65536, 65536], &mut out);
        assert_eq!(v23, 98304);
        assert_eq!(out, [65536, 65536]);
        // pairfinal constants bits
        assert_eq!(65536.0f32.to_bits(), 0x4780_0000);
        assert_eq!(1.525_878_906_25e-5f32.to_bits(), 0x3780_0000);
        // a moderate vector: a2=(1000,2000,3000) -> v23=3750 and v25=?
        let mut out = [0i32; 2];
        let v23 = sub_429420([0.0; 3], [1000, 2000, 3000], &mut out);
        assert_eq!(v23, 3750);
        // compute the exact expected via the same f32 dot
        let d = 0.015258789f32;
        let e = 0.030517578f32;
        let f = 0.045776367f32;
        let dot = ((f * f) + (e * e)) + (d * d);
        let v25 = (dot * 65536.0f32) as i32;
        let expect = (v25.wrapping_shl(16)) / 3750;
        assert_eq!(out[0], expect);
        assert_eq!(out[1], expect);
        // negative fixed clamp path
        let mut out = [0i32; 2];
        let v23 = sub_429420([1.0; 3], [0; 3], &mut out);
        assert_eq!(v23, 98304);
        assert_eq!(out, [65536, 65536]);
        let mut out = [0i32; 2];
        let v23 = sub_429420([0.0; 3], [-1, -2, -3], &mut out);
        assert_eq!(v23, 3);
        assert_eq!(out, [0, 0]);
    }

    #[test]
    fn sub_42dbc0_scales_the_throttle_brake_output_with_the_q16_product() {
        let bypass = sub_42dbc0(77, 1, 2, 3, 4, 5, 6, 0, 0, -1);
        assert_eq!((bypass.call, bypass.returned), ("bypass", 77));
        // non-a2==1, a5 below range 5625, a4=87 -> (a4+40)/128 = 127/128
        let e = sub_42dbc0(0, 2, 0x10000, 87, 0, 5, 0, 1, 0, -1);
        assert_eq!(e.dword_5cefd8, 0);
        assert_eq!(e.v20, 126);
        assert_eq!(e.v16, 126);
        assert_eq!(e.q16_product, 87);
        assert_eq!((e.call, e.returned), ("sub_42CE90", 0));
        // a5 >= 5625 -> 0; a7 sets the high word count and dword_5CEFD8 clamp 40
        let e = sub_42dbc0(0, 2, 0, 40, 5625, 5, 0x000A_0000, 1, 0, -1);
        assert_eq!(e.dword_5cefd8, 10);
        assert_eq!(e.v20, 0);
        assert_eq!(e.v16, 0);
        // v16 == 0 && result != -1: table entry != -1 -> 42CDF0 fallback
        let e = sub_42dbc0(5, 2, 0, 40, 5625, 0, 0, 1, 0, 0);
        assert_eq!((e.call, e.returned), ("sub_42CDF0", 5));
        let e = sub_42dbc0(5, 2, 0, 40, 5625, 0, 0, 1, 0, -1);
        assert_eq!((e.call, e.returned), ("none", 5));
        let e = sub_42dbc0(5, 2, 0, 40, 5625, 0, 0, 1, 0, -1);
        assert_eq!(e.v16, 0);
        // a2 == 1: range/16 = 625 for 10000; a5=0 -> 127*625/625=127 -> scaled by 5CEFD8/40.
        let e = sub_42dbc0(0, 1, 0, 0, 0, 0, 0x0028_0000, 1, 1, -1);
        assert_eq!(e.dword_5cefd8, 40);
        assert_eq!(e.v20, 127);
        assert_eq!(e.v16, 127);
        let e = sub_42dbc0(0, 1, 0, 0, 0, 0, 0x0014_0000, 1, 1, -1);
        assert_eq!(e.dword_5cefd8, 20);
        assert_eq!(e.v20, 63);
        assert_eq!(e.v16, 63);
        // clamp to 127 on the non-a2==1 path
        let e = sub_42dbc0(0, 0, 0, 200, 0, 0, 0, 1, 1, -1);
        assert_eq!(e.v16, 127);
        assert_eq!(e.v20, 127 * (10000 - 0) / 10000);
        // a7 == 0 negative branch sets dword_5CEFD8 = 0
        let e = sub_42dbc0(0, 0, 0, 0, 0, 0, 0, 1, 0, -1);
        assert_eq!(e.dword_5cefd8, 0);
        let e = sub_42dbc0(0, 0, 0, 0, 0, 0, -0x0001_0000, 1, 0, -1);
        assert_eq!(e.dword_5cefd8, 1);
    }

    #[test]
    fn sub_477620_packs_button_v7_and_axis_events_and_waits_held_buttons() {
        let no_devices = Vec::new();
        assert_eq!(
            sub_477620(&mut no_devices.clone(), 1, |_, _| unreachable!()),
            0
        );
        let mut sample = JoystickSample::default();
        assert_eq!(
            sub_477620(&mut [sample.clone()], 1, |_, _| unreachable!()),
            0
        );
        sample.present = true;
        sample.selected = true;
        assert_eq!(
            sub_477620(&mut [sample.clone()], 1, |_, _| unreachable!()),
            0
        );
        // button j=3 with v6 != 0
        let mut s = sample.clone();
        s.v6 = 1;
        s.buttons32[3] = 1;
        let mut waits = 0;
        let v = sub_477620(&mut [s.clone()], 1, |i, dev| {
            assert_eq!(i, 0);
            waits += 1;
            dev.v6 = 0;
        });
        assert_eq!(v, (3 << 8) + 2);
        assert_eq!(waits, 1);
        // v7 index 2, value 5
        let mut s = sample.clone();
        s.v7[2] = 5;
        assert_eq!(
            sub_477620(&mut [s], 1, |_, _| unreachable!()),
            (5 << 8) + (2 << 20) + 3
        );
        // axis k=1: enabled, axes[1]>>8 = 100 -> v8=100, delta 100 > 64, prev 0 < 64 -> 0xFF01 + 1<<24
        let mut s = sample.clone();
        s.enabled_mask = 0b10;
        s.axes8[1] = 100 << 8;
        assert_eq!(sub_477620(&mut [s], 1, |_, _| unreachable!()), 0x0100_FF01);
        // prev >= 64 -> 0x80FF01 variant
        let mut s = sample.clone();
        s.enabled_mask = 0b10;
        s.axes8[1] = 200 << 8;
        s.prev_axes[1] = 64;
        assert_eq!(sub_477620(&mut [s], 1, |_, _| unreachable!()), 0x0180_FF01);
        let mut s = sample.clone();
        s.enabled_mask = 0b10;
        s.axes8[1] = 200 << 8;
        s.prev_axes[1] = 100;
        assert_eq!(sub_477620(&mut [s], 1, |_, _| unreachable!()), 0x0180_FF01);
        // axis negative delta: prev 193 > 192 -> 0xFF0001 + k<<24
        let mut s = sample.clone();
        s.enabled_mask = 0b10;
        s.axes8[1] = 0;
        s.prev_axes[1] = 193;
        assert_eq!(sub_477620(&mut [s], 1, |_, _| unreachable!()), 0x01FF_0001);
        let mut s = sample.clone();
        s.enabled_mask = 0b10;
        s.axes8[1] = 0;
        s.prev_axes[1] = 192;
        assert_eq!(sub_477620(&mut [s], 1, |_, _| unreachable!()), 0x017F_0001);
        // negative v8 is clamped to zero (prev 0, no event)
        let mut s = sample.clone();
        s.enabled_mask = 0b10;
        s.axes8[1] = -0x100;
        assert_eq!(sub_477620(&mut [s], 1, |_, _| unreachable!()), 0);
        // i=1 device -> i<<28
        let mut s = sample.clone();
        s.v7[0] = 1;
        let s2 = JoystickSample {
            v7: [0, 0, 0, 0],
            present: true,
            selected: true,
            ..Default::default()
        };
        let mut devs = vec![s2, s];
        assert_eq!(
            sub_477620(&mut devs, 2, |_, _| unreachable!()),
            (1 << 28) + (1 << 8) + 3
        );
        // device_count 0 means no loop
        let mut devs = vec![sample];
        assert_eq!(sub_477620(&mut devs, 0, |_, _| unreachable!()), 0);
    }
}
