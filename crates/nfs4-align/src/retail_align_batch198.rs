//! Retail 4.50 alignment batch 198 (`0x00480000..0x00500000`).
//!
//! Every entry below corresponds to a Hex-Rays output in `re/decompiled/all/`
//! for a function that was still `untouched` in
//! `docs/data/function_inventory.json` when this batch was written (non-library,
//! non-thunk, `decompiled_ok`, no ledger row and no identifier in `crates/`).
//!
//! External callees are represented by closures, so the tests can pin down
//! argument order, state writes and return-value selection with integer or
//! bit-level assertions.  Functions whose decompilation leaves a register
//! undefined at a call site are marked `partial` in the accompanying ledger
//! snippet and return `Option` so the undefined edge cannot be mistaken for a
//! proven value.  No screenshot, MAE or SSIM signal is involved anywhere.

#[inline]
fn read_u16_le(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

#[inline]
fn write_u16_le(buf: &mut [u8], off: usize, value: u16) {
    buf[off..off + 2].copy_from_slice(&value.to_le_bytes());
}

#[inline]
fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

#[inline]
fn write_u32_le(buf: &mut [u8], off: usize, value: u32) {
    buf[off..off + 4].copy_from_slice(&value.to_le_bytes());
}

/// Decompiler expression `*(int *)((char *)&dword_X[2 * idx] + 2) >> 16`.
///
/// On the little-endian x86 target this reads the 32-bit word at byte offset
/// `8 * idx + 2` and arithmetic-shifts it right by 16 bits (the high half of
/// the pair of dwords).
#[inline]
fn read_shifted_word(table: &[u8], idx: usize) -> i32 {
    let off = idx * 8 + 2;
    (read_u32_le(table, off) as i32) >> 16
}

// ---------------------------------------------------------------------------
// One-line wrappers / ordered call fragments
// ---------------------------------------------------------------------------

/// `sub_492620` (0x00492620):
/// `return sub_4925B0(dword_72939C, this);`
pub fn sub_492620(this: i32, dispatch: impl FnOnce(i32, i32) -> i32) -> i32 {
    dispatch(0x72939c, this)
}

/// `sub_497DD0` (0x00497DD0):
/// `return sub_547C8C(this, 104);`
pub fn sub_497dd0(this: i32, dispatch: impl FnOnce(i32, i32) -> i32) -> i32 {
    dispatch(this, 104)
}

/// `sub_49F1F0` (0x0049F1F0): forwards six arguments to `sub_49EE90` with
/// `0, 0, 0` inserted after `a2` and the constant tail `1, 1024, 0`.
pub fn sub_49f1f0(args: [i32; 6], dispatch: impl FnOnce([i32; 12])) {
    let [a1, a2, a3, a4, a5, a6] = args;
    dispatch([a1, a2, 0, 0, 0, a4, a3, a5, a6, 1, 1024, 0]);
}

/// `sub_49F1A0` (0x0049F1A0): forwards its ten arguments to `sub_49EE90`
/// followed by the constant tail `1024, 0`.
pub fn sub_49f1a0(args: [i32; 10], dispatch: impl FnOnce([i32; 12])) {
    let mut out = [0i32; 12];
    out[..10].copy_from_slice(&args);
    out[10] = 1024;
    out[11] = 0;
    dispatch(out);
}

/// `sub_4870E0` (0x004870E0): `sub_46E4D0(0, dword_7C3ECC, this); return 0;`
pub fn sub_4870e0(this: i32, dword_7c3ecc: i32, call: impl FnOnce(i32, i32, i32)) -> i32 {
    call(0, dword_7c3ecc, this);
    0
}

/// `sub_48B4D0` (0x0048B4D0): calls `sub_487C70` then `sub_4894F0` with the
/// same `dword_5B7B2C` and returns 0.
pub fn sub_48b4d0(global: i32, first: impl FnOnce(i32), second: impl FnOnce(i32)) -> i32 {
    first(global);
    second(global);
    0
}

/// `sub_4974D0` (0x004974D0): when `dword_5B82F4 != -1`, call
/// `sub_4514A0(dword_7C4B80, dword_5B82F8)` and then `sub_497480()`.
pub fn sub_4974d0(
    gate: i32,
    dword_7c4b80: i32,
    dword_5b82f8: i32,
    first: impl FnOnce(i32, i32),
    second: impl FnOnce(),
) {
    if gate != -1 {
        first(dword_7c4b80, dword_5b82f8);
        second();
    }
}

/// `sub_4F8000` (0x004F8000, `__noreturn`):
/// `MessageBoxA(nullptr, a1, aNeedForSpeed4, 0x51010); sub_55989D();`
pub fn sub_4f8000(
    message: &str,
    title: &str,
    message_box: impl FnOnce(&str, &str, u32),
    terminate: impl FnOnce(),
) {
    message_box(message, title, 0x51010);
    terminate();
}

/// `sub_48E300` (0x0048E300): zeroes `dword_728CD4`/`dword_728CD8`, then calls
/// `sub_52AD90`, `sub_526130`, `sub_5261D0`, `sub_526160(dword_7C3C10,
/// dword_7C4CE4)`, `sub_540C10` in that order and returns `a1`.
pub fn sub_48e300(
    a1: i32,
    dword_7c3c10: i32,
    dword_7c4ce4: i32,
    dword_728cd4: &mut i32,
    dword_728cd8: &mut i32,
    first: impl FnOnce(),
    second: impl FnOnce(),
    third: impl FnOnce(),
    fourth: impl FnOnce(i32, i32),
    fifth: impl FnOnce(),
) -> i32 {
    *dword_728cd4 = 0;
    *dword_728cd8 = 0;
    first();
    second();
    third();
    fourth(dword_7c3c10, dword_7c4ce4);
    fifth();
    a1
}

// ---------------------------------------------------------------------------
// A small ordered table / dispatch model shared by sub_4EBE00/4EBE80/4EBF10
// ---------------------------------------------------------------------------

/// One 28-byte dispatch entry (the two function-pointer slots the decompiler
/// reads at `+12` and `+24`).  The address of the entry is
/// `table + 28 * index`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DispatchSlot {
    pub fn_at_12: Option<u32>,
    pub fn_at_24: Option<u32>,
}

/// `sub_4EBE00` (0x0048... 0x004EBE00): resolve `sub_4917C0(a1)`, index it
/// through `sub_4EBB00(a1, table)`; `-1` returns 0.  Otherwise the function
/// pointer at entry offset `+24` is invoked as `(entry_address, a2)`.  A null
/// slot also returns 0.
pub fn sub_4ebe00(
    a1: i32,
    a2: i32,
    resolve_table: impl FnOnce(i32) -> i32,
    find_index: impl FnOnce(i32, i32) -> i32,
    slots: &[DispatchSlot],
    invoke: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    let table = resolve_table(a1);
    let index = find_index(a1, table);
    if index == -1 {
        return 0;
    }
    let entry = table.wrapping_add(28 * index);
    if slots[index as usize].fn_at_24.is_some() {
        invoke(entry, a2)
    } else {
        0
    }
}

/// `sub_4EBE80` (0x004EBE80): same dispatch as `sub_4EBE00` but the slot is at
/// entry offset `+12` and the callback receives `(a3, a2)`.
pub fn sub_4ebe80(
    a1: i32,
    a2: i32,
    a3: i32,
    resolve_table: impl FnOnce(i32) -> i32,
    find_index: impl FnOnce(i32, i32) -> i32,
    slots: &[DispatchSlot],
    invoke: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    let table = resolve_table(a1);
    let index = find_index(a1, table);
    if index == -1 {
        return 0;
    }
    if slots[index as usize].fn_at_12.is_some() {
        invoke(a3, a2)
    } else {
        0
    }
}

/// `sub_4EBF10` (0x004EBF10): resolve the table and index; call the `+12`
/// function pointer when present.  Otherwise:
///
/// * `*(dword *)(a1 + 96) != 0` -> 5
/// * name at `a1 + 24` equals the "exit program" needle -> 10
/// * name equals the "escape" needle -> 3
/// * otherwise -> 0
///
/// The needle strings are passed in by the caller instead of relying on IDA's
/// de-duplicated label names.
pub fn sub_4ebf10(
    a1: i32,
    flag_96: i32,
    name: &str,
    needle_exit: &str,
    needle_escape: &str,
    resolve_table: impl FnOnce(i32) -> i32,
    find_index: impl FnOnce(i32, i32) -> i32,
    slots: &[DispatchSlot],
    invoke: impl FnOnce(i32) -> i32,
    mut eq: impl FnMut(&str, &str) -> bool,
) -> i32 {
    let table = resolve_table(a1);
    let index = find_index(a1, table);
    if index == -1 {
        return 0;
    }
    let entry = table.wrapping_add(28 * index);
    if slots[index as usize].fn_at_12.is_some() {
        return invoke(entry);
    }
    if flag_96 != 0 {
        return 5;
    }
    if eq(name, needle_exit) {
        return 10;
    }
    if eq(name, needle_escape) {
        return 3;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004876D0 / 0x00487A00 -- 76-byte snapshot save / restore
// ---------------------------------------------------------------------------

/// `sub_4876D0` (0x004876D0): copies 76 bytes from `unk_728AB8` to
/// `dword_7C3D1C`, calls `sub_492550(a1)` and `sub_487B60()`, stores
/// `dword_7C3D60` into `dword_7274F4` and returns 3.
pub fn sub_4876d0(
    a1: i32,
    src_728ab8: &[u8; 76],
    dst_7c3d1c: &mut [u8; 76],
    dword_7c3d60: i32,
    dword_7274f4: &mut i32,
    call_492550: impl FnOnce(i32),
    call_487b60: impl FnOnce(),
) -> i32 {
    dst_7c3d1c.copy_from_slice(src_728ab8);
    call_492550(a1);
    call_487b60();
    *dword_7274f4 = dword_7c3d60;
    3
}

/// `sub_487A00` (0x00487A00): `sub_487810(this)` updates the counter
/// `dword_7C3D20`; the model takes the post-call value from `advance`.  When
/// the value is `>= dword_727524` the counter is wrapped to 0.  The 76-byte
/// snapshot is copied from the dword block to `unk_728AB8`; returns 0.
pub fn sub_487a00(
    this: i32,
    advance_487810: impl FnOnce(i32) -> i32,
    dword_7c3d20: &mut i32,
    dword_727524: i32,
    src_7c3d1c: &[u8; 76],
    dst_728ab8: &mut [u8; 76],
) -> i32 {
    *dword_7c3d20 = advance_487810(this);
    if *dword_7c3d20 >= dword_727524 {
        *dword_7c3d20 = 0;
    }
    dst_728ab8.copy_from_slice(src_7c3d1c);
    0
}

// ---------------------------------------------------------------------------
// 0x00492630 -- keyed table probe
// ---------------------------------------------------------------------------

/// `sub_492630` (0x00492630): walks `a1[i]` until the first zero dword.  Each
/// iteration calls `sub_492490(a2)`; a non-null answer is stored into the
/// parallel `dword_7293A0[i]` slot (`None` leaves the slot untouched).  The
/// result is `sub_492560()`.
pub fn sub_492630(
    keys: &[i32],
    a2: i32,
    mut lookup_492490: impl FnMut(i32) -> Option<i32>,
    dword_7293a0: &mut [i32],
    finish_492560: impl FnOnce() -> i32,
) -> i32 {
    for (i, &key) in keys.iter().enumerate() {
        if key == 0 {
            break;
        }
        if let Some(value) = lookup_492490(a2) {
            dword_7293a0[i] = value;
        }
    }
    finish_492560()
}

// ---------------------------------------------------------------------------
// 0x004C27C0 -- ordered render-state reset
// ---------------------------------------------------------------------------

/// `sub_4C27C0` (0x004C27C0): ordered sequence
/// `sub_4694D0(); sub_469170(3, 0); sub_534510();`
/// then `dword_741D74 = dword_5C3930; dword_5C3930 = 16; sub_552100();`
/// then `dword_741D78 = dword_5C3934; LOBYTE(dword_5C3934) |= 4;`
/// then `sub_42A990(); sub_5388D0();` and tail `sub_4EC8E0()`.
///
/// `record` receives `(tag, arg)` for each of the six void calls; the tag is
/// 1..6 in decompiled order and `arg` is 3 for `sub_469170`, 0 otherwise.
pub fn sub_4c27c0(
    dword_5c3930: &mut u32,
    dword_5c3934: &mut u32,
    dword_741d74: &mut u32,
    dword_741d78: &mut u32,
    mut record: impl FnMut(i32, u32),
    tail_4ec8e0: impl FnOnce() -> i32,
) -> i32 {
    record(1, 0);
    record(2, 3);
    record(3, 0);
    *dword_741d74 = *dword_5c3930;
    *dword_5c3930 = 16;
    record(4, 0);
    *dword_741d78 = *dword_5c3934;
    *dword_5c3934 |= 4;
    record(5, 0);
    record(6, 0);
    tail_4ec8e0()
}

// ---------------------------------------------------------------------------
// 0x004CD120 -- conditional re-order step
// ---------------------------------------------------------------------------

/// `sub_4CD120` (0x004CD120):
///
/// ```text
/// if (dword_7C8AA0 == 0) sub_4CCCF0(a1);
/// if (dword_7C3D40 != 1 && *a1 != 1) {
///     sub_4CE1A0(a1);
///     if (dword_7C85E0 != 0) sub_4E6F80();
/// }
/// if (dword_7C8AA0 != 0) sub_4CCCF0(a1);
/// return sub_4CBCF0(a1);
/// ```
pub fn sub_4cd120(
    a1_ptr: i32,
    a1_value: i32,
    dword_7c8aa0: i32,
    dword_7c3d40: i32,
    dword_7c85e0: i32,
    mut on_4cccf0: impl FnMut(i32),
    mut on_4ce1a0: impl FnMut(i32),
    mut on_4e6f80: impl FnMut(),
    tail_4cbcf0: impl FnOnce(i32) -> i32,
) -> i32 {
    if dword_7c8aa0 == 0 {
        on_4cccf0(a1_ptr);
    }
    if dword_7c3d40 != 1 && a1_value != 1 {
        on_4ce1a0(a1_ptr);
        if dword_7c85e0 != 0 {
            on_4e6f80();
        }
    }
    if dword_7c8aa0 != 0 {
        on_4cccf0(a1_ptr);
    }
    tail_4cbcf0(a1_ptr)
}

// ---------------------------------------------------------------------------
// 0x0049DB30 -- save / overwrite / restore a 16-byte scratch window
// ---------------------------------------------------------------------------

/// `sub_49DB30` (0x0049DB30): saves `dword_5C3998`, sets it to 16, and either
/// writes `a1` into `dword_5C09A0` (`dword_729284 != 0`) or calls
/// `sub_49DA90(&a1, 0)` plus `sub_552550()`.  Always restores the saved value
/// and returns it.
pub fn sub_49db30(
    a1: i32,
    dword_5c3998: &mut i32,
    dword_729284: i32,
    dword_5c09a0: &mut i32,
    on_zero: impl FnOnce(&mut i32, i32),
    after_zero: impl FnOnce(),
) -> i32 {
    let saved = *dword_5c3998;
    *dword_5c3998 = 16;
    if dword_729284 != 0 {
        *dword_5c09a0 = a1;
    } else {
        let mut local = a1;
        on_zero(&mut local, 0);
        after_zero();
    }
    *dword_5c3998 = saved;
    saved
}

// ---------------------------------------------------------------------------
// 0x004C0210 -- driver-name switch
// ---------------------------------------------------------------------------

/// `sub_4C0210` (0x004C0210): only when `dword_741CC4 != -1`.  If `strstr(this,
/// needle)` matches, call `sub_46E450(0x10)`; otherwise call `sub_4C0410()` and
/// `sub_46E9D0` with the two shifted dwords at `dword_741CD4` and
/// `dword_741CD0` (`*(int *)((char *)&dword[2 * idx] + 2) >> 16`).
pub fn sub_4c0210(
    idx: i32,
    this_name: &str,
    needle: &str,
    mut strstr_: impl FnMut(&str, &str) -> bool,
    mut on_match: impl FnMut(u32),
    mut reset: impl FnMut(),
    mut on_driver: impl FnMut(i32),
    table_cd4: &[u8],
    table_cd0: &[u8],
) {
    if idx == -1 {
        return;
    }
    if strstr_(this_name, needle) {
        on_match(0x10);
    } else {
        reset();
        on_driver(read_shifted_word(table_cd4, idx as usize));
        on_driver(read_shifted_word(table_cd0, idx as usize));
    }
}

// ---------------------------------------------------------------------------
// 0x004C2740 -- capped polling loop
// ---------------------------------------------------------------------------

/// `sub_4C2740` (0x004C2740): `dword_7274F4 = dword_7C3D60;`; if
/// `dword_7C3C18 == 0` call `sub_4C2670()`; then `sub_552150(); sub_49EA00(0);`
/// and repeat: `result = sub_49EA40(1)` (non-zero exits), if `v1 >= 384` exit,
/// `sub_526460()`, `result = sub_552150()`, `v1 += result`, while `v1 <= 384`.
pub fn sub_4c2740(
    dword_7c3c18: i32,
    dword_7c3d60: i32,
    dword_7274f4: &mut i32,
    on_init_4c2670: impl FnOnce(),
    mut advance_552150: impl FnMut() -> i32,
    begin_49ea00: impl FnOnce(i32),
    mut poll_49ea40: impl FnMut(i32) -> i32,
    mut between_526460: impl FnMut(),
) -> i32 {
    *dword_7274f4 = dword_7c3d60;
    if dword_7c3c18 == 0 {
        on_init_4c2670();
    }
    let mut v1 = 0i32;
    advance_552150();
    begin_49ea00(0);
    loop {
        let result = poll_49ea40(1);
        if result != 0 {
            return result;
        }
        if v1 >= 384 {
            return result;
        }
        between_526460();
        let step = advance_552150();
        v1 += step;
        if v1 > 384 {
            return step;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004EEC50 -- packet builder wrapper (12 forwarded arguments)
// ---------------------------------------------------------------------------

/// `sub_4EEC50` (0x004EEC50):
///
/// ```text
/// v15 = a1 + 2;                    // pointer to the word buffer after a1
/// a1[1] = sub_4EEBA0(a4, a7);
/// *a1   = a1[1];
/// return sub_4EE620(v15, a2, a3, a4, *a1, a1[1], a5, a6, a8, a9, a10, a11);
/// ```
///
/// `forward` receives the tail buffer and the eleven scalar arguments in the
/// decompiled order; the duplicated `value` is `*a1 == a1[1]`.
pub fn sub_4eec50(
    header: &mut [i32; 2],
    tail: &mut [i16],
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    a9: i32,
    a10: i32,
    a11: i32,
    compute_4eeba0: impl FnOnce(i32, i32) -> i32,
    forward_4ee620: impl FnOnce(&mut [i16], [i32; 11]) -> i32,
) -> i32 {
    let value = compute_4eeba0(a4, a7);
    header[1] = value;
    header[0] = header[1];
    forward_4ee620(tail, [a2, a3, a4, value, value, a5, a6, a8, a9, a10, a11])
}

// ---------------------------------------------------------------------------
// 0x0048E350 -- audio state toggle
// ---------------------------------------------------------------------------

/// State touched by `sub_48E350`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ToggleState48e350 {
    pub dword_728cd4: i32,
    pub dword_728cd8: i32,
    pub dword_728ce4: i32,
}

/// `sub_48E350` (0x0048E350): `dword_728CD4 = 0`; when `dword_728CD8 == 1`
/// clear it and call `sub_52AD90`, `sub_526130`, `sub_540AC0`; otherwise set
/// it to 1, clear `dword_728CE4` and call `sub_540E30(this, 51)` then
/// `sub_526230()`.  Always returns 0.
///
/// `record(tag, arg)` uses tag 1..5 in call order; only tag 4 carries the
/// argument 51.
pub fn sub_48e350(
    this: i32,
    state: &mut ToggleState48e350,
    mut record: impl FnMut(i32, i32),
) -> i32 {
    state.dword_728cd4 = 0;
    if state.dword_728cd8 == 1 {
        state.dword_728cd8 = 0;
        record(1, 0);
        record(2, 0);
        record(3, 0);
    } else {
        state.dword_728cd8 = 1;
        state.dword_728ce4 = 0;
        let _ = this;
        record(4, 51);
        record(5, 0);
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00485FD0 -- ten-entry loop
// ---------------------------------------------------------------------------

/// `sub_485FD0` (0x00485FD0): the initial `*(int *)(a1 + 12) >> 16` and the
/// `v3 += 20` accumulator are dead (overwritten before use); the observable
/// behaviour is the ten-iteration loop `i = 0..10`: when
/// `byte_726EF0[120 * i] != 0`, call `sub_49F990(3, -13305387)`; each
/// iteration overwrites `result = i`, so 9 is returned.
pub fn sub_485fd0(flags: &[u8], mut on_hit: impl FnMut(i32, i32)) -> i32 {
    let mut result = 0i32;
    for i in 0..10 {
        if flags[120 * i] != 0 {
            on_hit(3, -13305387);
        }
        result = i as i32;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004EB050 / 0x004EB100 -- switch-connection packet decode (mirror pair)
// ---------------------------------------------------------------------------

/// Globals written by `sub_4EB050` / `sub_4EB100`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwitchGlobals4eb {
    pub dword_5bcfb0: i32,
    pub dword_8219e4: u32,
    pub dword_821b14: u32,
    pub dword_821b18: u32,
    pub dword_821b1c: u32,
}

/// `sub_4EB050` (0x004EB050): returns `a2` (the record address) when
/// `word_82650C == 0` after setting `dword_5BCFB0 = 1`.  Otherwise decode
/// `u8@+1`, `u32@+4`, `u8@+2`, `u8@+3`, call `sub_473410(dword_8219E4)`:
/// `-1` falls back to `sub_4EB210(&dword_5BCFB0, 0, u32@+8)`, any other answer
/// sets `dword_5BCFB0 = 1` and is returned.
pub fn sub_4eb050(
    record_addr: i32,
    record: &[u8],
    word_82650c: i32,
    state: &mut SwitchGlobals4eb,
    lookup_473410: impl FnOnce(u32) -> i32,
    missing_4eb210: impl FnOnce(&mut i32, i32, i32) -> i32,
) -> i32 {
    let mut result = record_addr;
    state.dword_5bcfb0 = 0;
    if word_82650c != 0 {
        state.dword_8219e4 = u32::from(record[1]);
        state.dword_821b14 = read_u32_le(record, 4);
        state.dword_821b18 = u32::from(record[2]);
        state.dword_821b1c = u32::from(record[3]);
        result = lookup_473410(state.dword_8219e4);
        if result == -1 {
            let tail = read_u32_le(record, 8) as i32;
            return missing_4eb210(&mut state.dword_5bcfb0, 0, tail);
        }
        state.dword_5bcfb0 = 1;
    } else {
        state.dword_5bcfb0 = 1;
    }
    result
}

/// `sub_4EB100` (0x004EB100): the mirrored gate of `sub_4EB050`.  When
/// `word_82650C != 0` it only sets `dword_5BCFB0 = 1` and returns the record
/// address; otherwise it performs the same decode / `sub_473410` /
/// `sub_4EB210` fallback.
pub fn sub_4eb100(
    record_addr: i32,
    record: &[u8],
    word_82650c: i32,
    state: &mut SwitchGlobals4eb,
    lookup_473410: impl FnOnce(u32) -> i32,
    missing_4eb210: impl FnOnce(&mut i32, i32, i32) -> i32,
) -> i32 {
    let mut result = record_addr;
    state.dword_5bcfb0 = 0;
    if word_82650c != 0 {
        state.dword_5bcfb0 = 1;
    } else {
        state.dword_8219e4 = u32::from(record[1]);
        state.dword_821b14 = read_u32_le(record, 4);
        state.dword_821b18 = u32::from(record[2]);
        state.dword_821b1c = u32::from(record[3]);
        result = lookup_473410(state.dword_8219e4);
        if result == -1 {
            let tail = read_u32_le(record, 8) as i32;
            return missing_4eb210(&mut state.dword_5bcfb0, 0, tail);
        }
        state.dword_5bcfb0 = 1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004FB8E0 -- network mode switch
// ---------------------------------------------------------------------------

/// Globals written by `sub_4FB8E0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct State4fb8e0 {
    pub word_8264c2: i16,
    pub word_82650e: i16,
    pub word_826512: i16,
}

/// `sub_4FB8E0` (0x004FB8E0): sets `word_8264C2 = 1`.  When
/// `dword_826518 == 3 && word_82650C != 0` it fetches `(__int16)sub_4FBB50()`,
/// applies `sub_4F21A0(v3)` when `v3 > -1`, and clears `*(dword *)(a1 + 40)`
/// when `dword_82651C == 2 && a1 != 0`.  Otherwise it sets `word_82650E = 1`
/// and `word_826512 = 1`.  Always returns 0.
pub fn sub_4fb8e0(
    a1_field40: Option<&mut i32>,
    state: &mut State4fb8e0,
    dword_826518: i32,
    word_82650c: i16,
    dword_82651c: i32,
    get_4fbb50: impl FnOnce() -> i16,
    apply_4f21a0: impl FnOnce(i32),
) -> i32 {
    state.word_8264c2 = 1;
    if dword_826518 == 3 && word_82650c != 0 {
        let v3 = i32::from(get_4fbb50());
        if v3 > -1 {
            apply_4f21a0(v3);
        }
        if dword_82651c == 2 {
            if let Some(field) = a1_field40 {
                *field = 0;
            }
        }
    } else {
        state.word_82650e = 1;
        state.word_826512 = 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004BF300 -- result-row initialisation
// ---------------------------------------------------------------------------

/// `sub_4BF300` (0x004BF300): seven consecutive `sub_534620()` results are
/// written to word offsets 218, 220, 226, 222, 224, 228, 230; words 234, 232
/// and 88 are cleared; dword 116 receives `sub_4BEB20` (0x004BEB20).  When
/// word 238 is zero it is seeded from word 12 and word 236 is cleared.  Always
/// returns `a1`.
pub fn sub_4bf300(a1: i32, object: &mut [u8], mut get_534620: impl FnMut() -> i32) -> i32 {
    for offset in [218usize, 220, 226, 222, 224, 228, 230] {
        let value = get_534620() as u16;
        write_u16_le(object, offset, value);
    }
    write_u16_le(object, 234, 0);
    write_u16_le(object, 232, 0);
    write_u16_le(object, 88, 0);
    write_u32_le(object, 116, 0x004B_EB20);
    if read_u16_le(object, 238) == 0 {
        let word12 = read_u16_le(object, 12);
        write_u16_le(object, 238, word12);
        write_u16_le(object, 236, 0);
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x004C6540 -- button rectangle composition
// ---------------------------------------------------------------------------

/// `sub_4C6540` (0x004C6540):
///
/// ```text
/// sub_4C6380(a1, v7);          // output into v7[3]
/// sub_4C6380(a2, v6);          // output into v6[3]
/// sub_506490(a4, v8, a3);      // encode (a4, a3) into an 8-byte block
/// return sub_506720(v6[0], v6[1]);
/// ```
pub fn sub_4c6540(
    first: &[i32],
    second: &[i32],
    a3: i32,
    a4: i32,
    mut first_4c6380: impl FnMut(&[i32]) -> [i32; 3],
    mut second_4c6380: impl FnMut(&[i32]) -> [i32; 3],
    encode_506490: impl FnOnce(i32, i32) -> [u8; 8],
    combine_506720: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    let _v7 = first_4c6380(first);
    let v6 = second_4c6380(second);
    let _v8 = encode_506490(a4, a3);
    combine_506720(v6[0], v6[1])
}

// ---------------------------------------------------------------------------
// 0x004BC880 -- mode-dependent button dispatch
// ---------------------------------------------------------------------------

/// `sub_4BC880` (0x004BC880): when `dword_825D6C != 0` and `(byte[a1+36] & 1)
/// == 0`, sets bit 0 of `byte[a1+8]`.  Reads `word[a1+94]`: mode 2 prepares
/// with `sub_4BC240` (when `a2 != 0`) and dispatches to `sub_4BB410` /
/// `sub_4BBC50` depending on `dword_729284`; every other mode prepares with
/// `sub_4BA4B0` and dispatches to `sub_4B9540` / `sub_4B9DF0`.
///
/// `prep` receives the called pre-function code; `tail` receives
/// (function code, this, a2) and its result is returned.
pub fn sub_4bc880(
    a1: i32,
    object: &mut [u8],
    a2: i32,
    dword_825d6c: i32,
    dword_729284: i32,
    mut prep: impl FnMut(i32),
    tail: impl FnOnce(i32, i32, i32) -> i32,
) -> i32 {
    if dword_825d6c != 0 && (object[36] & 1) == 0 {
        object[8] |= 1;
    }
    let mode = read_u16_le(object, 94);
    if mode == 2 {
        if a2 != 0 {
            prep(0x004B_C240);
        }
        if dword_729284 != 0 {
            tail(0x004B_B410, a1, a2)
        } else {
            tail(0x004B_BC50, a1, a2)
        }
    } else {
        if a2 != 0 {
            prep(0x004B_A4B0);
        }
        if dword_729284 != 0 {
            tail(0x004B_9540, a1, a2)
        } else {
            tail(0x004B_9DF0, a1, a2)
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0048B0E0 -- grid-cursor validation
// ---------------------------------------------------------------------------

/// Cursor fields touched by `sub_48B0E0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GridCursor48b0e0 {
    /// `*(int *)(a1 + 96) >> 16` (the base column).
    pub field_96_hi: i32,
    pub word_100: u16,
    pub word_102: u16,
    pub has_callback: bool,
}

/// `sub_48B0E0` (0x0048B0E0): `v10 = sub_489D20(a1, a4)`, `v11 =
/// sub_489C70(a1, a3)`; negative answers return 0.  `v12 = word96_hi + v11`;
/// when `sub_487C50(a1) - 1 < v12` returns 0 without writes.  Otherwise word
/// 100 = v12, word 102 = v10 and, when the callback pointer at a1+128 is
/// non-zero, returns `callback(v12 + (v10 << 16), a2)`; else 0.
pub fn sub_48b0e0(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    cursor: &mut GridCursor48b0e0,
    index_489d20: impl FnOnce(i32, i32) -> i32,
    column_489c70: impl FnOnce(i32, i32) -> i32,
    capacity_487c50: impl FnOnce(i32) -> i32,
    callback: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    let v10 = index_489d20(a1, a4);
    if v10 < 0 {
        return 0;
    }
    let v11 = column_489c70(a1, a3);
    if v11 < 0 {
        return 0;
    }
    let v12 = cursor.field_96_hi + v11;
    if capacity_487c50(a1) - 1 < v12 {
        return 0;
    }
    cursor.word_100 = v12 as u16;
    cursor.word_102 = v10 as u16;
    if cursor.has_callback {
        callback(v12.wrapping_add(v10 << 16), a2)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x004AE780 -- score-row field initialisation
// ---------------------------------------------------------------------------

/// `sub_4AE780` (0x004AE780): an indexed table pair (`word_5B9258` plus 140
/// into word 12, `word_5B926E` into word 14), default word 120 = 2000, three
/// zeroed words, word 126 = word 120 - 1, ten `sub_534620()` results written
/// to word offsets 104, 106, 110, 112, 108, 114, 116, 128, 130, 132 (132 is
/// also the returned value).  With `dword_8287C0 & 1` two more calls fill
/// `dword_7419E8` low then high word (the second call is returned).
pub fn sub_4ae780(
    object: &mut [u8],
    table_5b9258: &[i16],
    table_5b926e: &[i16],
    dword_8287c0: i32,
    dword_7419e8: &mut u32,
    mut get_534620: impl FnMut() -> i32,
) -> i32 {
    let index = read_u16_le(object, 96) as usize;
    let word12 = table_5b9258[index].wrapping_add(140) as u16;
    write_u16_le(object, 12, word12);
    write_u16_le(object, 14, table_5b926e[index] as u16);
    if read_u16_le(object, 120) == 0 {
        write_u16_le(object, 120, 2000);
    }
    write_u16_le(object, 100, 0);
    write_u16_le(object, 118, 0);
    write_u16_le(object, 124, 0);
    let word120 = read_u16_le(object, 120);
    write_u16_le(object, 126, word120.wrapping_sub(1));
    for offset in [104usize, 106, 110, 112, 108, 114, 116, 128, 130, 132] {
        let value = get_534620() as u16;
        write_u16_le(object, offset, value);
    }
    let mut result = i32::from(read_u16_le(object, 132));
    if dword_8287c0 & 1 != 0 {
        let lo = get_534620() as u16;
        let hi = get_534620() as i32;
        *dword_7419e8 = u32::from(lo) | (u32::from(hi as u16) << 16);
        result = hi;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00490CA0 -- Escape-kind node record scan
// ---------------------------------------------------------------------------

/// One 70-dword (`0x118`-byte) UI node record; only the fields read by
/// `sub_490CA0` are modelled.
#[derive(Debug, Clone, Copy)]
pub struct NodeRecord70<'a> {
    /// `record[0]`; zero terminates the table.
    pub kind: i32,
    /// `record[2]`.
    pub flags2: i32,
    /// `record[6]` interpreted as the NUL-terminated label.
    pub name: &'a str,
}

/// `sub_490CA0` (0x00490CA0): clears `*a2`, then (when `a1 != 0`) scans
/// records from `*(int *)(a1 + 22) >> 16` while `record[0] != 0`.  A record
/// with `kind == 6`, `flags2 & 1 == 0` and `sub_47ED80(name, needle, a3) != 0`
/// writes `i - start` into `*a2` and is returned (as its index).  Otherwise
/// `(0, None)`.
pub fn sub_490ca0<'a>(
    a1_present: bool,
    start: usize,
    records: &[NodeRecord70<'a>],
    needle: &str,
    mut equals_47ed80: impl FnMut(&str, &str) -> bool,
) -> (i32, Option<usize>) {
    let mut out = 0i32;
    if a1_present {
        let mut i = start;
        while i < records.len() && records[i].kind != 0 {
            let record = &records[i];
            if record.kind == 6 && (record.flags2 & 1) == 0 && equals_47ed80(record.name, needle) {
                out = (i - start) as i32;
                return (out, Some(i));
            }
            i += 1;
        }
    }
    (out, None)
}

// ---------------------------------------------------------------------------
// 0x0048ABA0 -- list-toggle handler
// ---------------------------------------------------------------------------

/// State touched by `sub_48ABA0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiListState48aba0 {
    /// Flags byte at `a1 + 11`: bit 1 (`0x02`) disables, bit 4 (`0x10`) skips
    /// the entry update.
    pub flags11: u8,
    /// `*(dword *)(a1 + 140)`.
    pub selected_140: i32,
    /// `*(dword *)(a1 + 128) != 0`.
    pub has_callback: bool,
}

/// `sub_48ABA0` (0x0048ABA0):
///
/// ```text
/// if (flags11 & 2) return 0;
/// if (sub_488C00(a1) <= a3) return 0;
/// v6 = sub_489D20(a1, a2);
/// if (v6 == -1) return 0;
/// if ((flags11 & 0x10) == 0) {
///     v7 = sub_4884E0(a1, v6);
///     if (v6 == selected_140) v7[6] = (v7[6] == 0);
///     sub_489910(a1, v6, v7[6]);
/// }
/// if (*(a1 + 128) == 0) return 1;
/// sub_4917C0(v6);
/// return callback();
/// ```
///
/// `entries[i]` models `v7[6]` of the entry selected by `entry_4884e0`.
pub fn sub_48aba0(
    a1: i32,
    a2: i32,
    a3: i32,
    state: &mut UiListState48aba0,
    count_488c00: impl FnOnce(i32) -> i32,
    find_489d20: impl FnOnce(i32, i32) -> i32,
    entry_4884e0: impl FnOnce(i32, i32) -> usize,
    entries: &mut [i32],
    select_489910: impl FnOnce(i32, i32, i32),
    prepare_4917c0: impl FnOnce(i32),
    callback: impl FnOnce() -> i32,
) -> i32 {
    if state.flags11 & 2 != 0 {
        return 0;
    }
    if count_488c00(a1) <= a3 {
        return 0;
    }
    let v6 = find_489d20(a1, a2);
    if v6 == -1 {
        return 0;
    }
    if state.flags11 & 0x10 == 0 {
        let entry_index = entry_4884e0(a1, v6);
        if v6 == state.selected_140 {
            entries[entry_index] = i32::from(entries[entry_index] == 0);
        }
        select_489910(a1, v6, entries[entry_index]);
    }
    if !state.has_callback {
        return 1;
    }
    prepare_4917c0(v6);
    callback()
}

// ---------------------------------------------------------------------------
// 0x004B0EA0 -- track-selector field initialisation
// ---------------------------------------------------------------------------

/// `sub_4B0EA0` (0x004B0EA0): default word 120 = 2000; clear word 96; call
/// `sub_47F320(*(dword *)(a1 + 28), &v5, a2)` and, on non-zero result with a
/// non-null output, write `*v5` into word 118.  Then word 124 = word 118,
/// word 126 = word 120 - 1, word 102 = 0, and twelve `sub_534620()` results
/// fill word offsets 98, 100, 104, 102, 106, 116, 108, 110, 112, 114, 128, 130
/// (the last call is returned).  With `dword_8287C0 & 1` two further calls
/// fill `dword_7419E8` low/high word (high word returned).
///
/// `probe_47f320` returns `(v6, Some(*v5) | None when v5 is null)`.
pub fn sub_4b0ea0(
    a2: i32,
    object: &mut [u8],
    dword_8287c0: i32,
    dword_7419e8: &mut u32,
    probe_47f320: impl FnOnce(i32, i32) -> (i32, Option<i16>),
    mut get_534620: impl FnMut() -> i32,
) -> i32 {
    if read_u16_le(object, 120) == 0 {
        write_u16_le(object, 120, 2000);
    }
    write_u16_le(object, 96, 0);
    let field_28 = read_u32_le(object, 28) as i32;
    let (v6, v5) = probe_47f320(field_28, a2);
    if v6 != 0 {
        if let Some(value) = v5 {
            write_u16_le(object, 118, value as u16);
        }
    }
    let word118 = read_u16_le(object, 118);
    write_u16_le(object, 124, word118);
    let word120 = read_u16_le(object, 120);
    write_u16_le(object, 126, word120.wrapping_sub(1));
    write_u16_le(object, 102, 0);
    for offset in [
        98usize, 100, 104, 102, 106, 116, 108, 110, 112, 114, 128, 130,
    ] {
        let value = get_534620() as u16;
        write_u16_le(object, offset, value);
    }
    let mut result = i32::from(read_u16_le(object, 130));
    if dword_8287c0 & 1 != 0 {
        let lo = get_534620() as u16;
        let hi = get_534620() as i32;
        *dword_7419e8 = u32::from(lo) | (u32::from(hi as u16) << 16);
        result = hi;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00493CE0 -- track result object teardown
// ---------------------------------------------------------------------------

/// Secondary object pointed to by `*(dword *)(a1 + 120)`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Panel493ce0 {
    pub word_26: u16,
    pub word_28: u16,
    /// The dword at `panel + 8`, modelled as an opaque tag when non-zero.
    pub callback: Option<u32>,
}

/// Parent fields touched by `sub_493CE0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Object493ce0 {
    /// Flags byte at `a1 + 8`: bit 0 skips the teardown path.
    pub flags_8: u8,
    pub word_12: u16,
    pub word_14: u16,
    pub word_88: u16,
}

/// `sub_493CE0` (0x00493CE0): writes `100` to panel words 26 and 28.  When
/// `(object.flags_8 & 1) == 0` it calls `sub_492020(panel)`,
/// `sub_491CB0(panel, 0)`, invokes the panel callback (if any) with `a1`,
/// copies `word_5BE930`/`word_5BE932` into object words 12/14 when
/// `object.word_88 == 1`, calls `sub_4EBB60()` and returns
/// `sub_491A00(panel)`.  Otherwise it returns `a1`.
#[allow(clippy::too_many_arguments)]
pub fn sub_493ce0(
    a1: i32,
    object: &mut Object493ce0,
    panel: &mut Panel493ce0,
    word_5be930: u16,
    word_5be932: u16,
    first_492020: impl FnOnce(),
    second_491cb0: impl FnOnce(),
    panel_callback: impl FnOnce(i32),
    middle_4ebb60: impl FnOnce(),
    tail_491a00: impl FnOnce() -> i32,
) -> i32 {
    panel.word_26 = 100;
    panel.word_28 = panel.word_26;
    if object.flags_8 & 1 != 0 {
        return a1;
    }
    first_492020();
    second_491cb0();
    if panel.callback.is_some() {
        panel_callback(a1);
    }
    if object.word_88 == 1 {
        object.word_12 = word_5be930;
        object.word_14 = word_5be932;
    }
    middle_4ebb60();
    tail_491a00()
}

// ---------------------------------------------------------------------------
// 0x00497440 / 0x00496080 -- argument capture helpers
// ---------------------------------------------------------------------------

/// `sub_497440` (0x00497440): `dword_72AE00 = low32(sub_530080(this));
/// return sub_481E40(1, &dword_72AE00, 1, 1024, 0);`
///
/// Returns `(sub_481E40 result, stored dword)`.  The second argument of
/// `sub_481E40` is the address of the global `dword_72AE00` (0x0072AE00).
pub fn sub_497440(
    this: i32,
    make_530080: impl FnOnce(i32) -> i64,
    register_481e40: impl FnOnce(i32, i32, i32, i32, i32) -> i16,
) -> (i16, i32) {
    let handle = make_530080(this);
    let stored = handle as u32 as i32;
    let result = register_481e40(1, 0x0072_AE00, 1, 1024, 0);
    (result, stored)
}

/// `sub_496080` (0x00496080): `sub_49DD00(0.6f)`; look up `a1`/label through
/// `sub_47EE80`; when `dword_7C3C18 != 0` set bit 0 of the byte at `+8` of
/// that node; returns 0.
pub fn sub_496080(
    a1: i32,
    dword_7c3c18: i32,
    audio_label: &str,
    set_sound_49dd00: impl FnOnce(f32),
    mut find_47ee80: impl FnMut(i32, &str) -> usize,
    node_flags_plus8: &mut [u8],
) -> i32 {
    set_sound_49dd00(0.6);
    let index = find_47ee80(a1, audio_label);
    if dword_7c3c18 != 0 {
        node_flags_plus8[index] |= 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004A4E90 -- label copy from the 112-byte table
// ---------------------------------------------------------------------------

/// `sub_4A4E90` (0x004A4E90): `*a2 = 0`; when `a1 != 0`, copies the
/// NUL-terminated label at `&unk_7C4D64 + 112 * *(dword *)(a1 + 488)` two
/// bytes per iteration into `a2` (including the terminator).  The returned
/// `char` is the last byte copied (always 0 for a terminated label); when
/// `a1 == 0` it is the low byte of the `a2` pointer (`result = (char)a2`),
/// supplied by the caller as `a2_ptr_low_byte`.
pub fn sub_4a4e90(
    a1_present: bool,
    index: usize,
    table_7c4d64: &[u8],
    out: &mut [u8],
    a2_ptr_low_byte: u8,
) -> i8 {
    let mut result = a2_ptr_low_byte as i8;
    out[0] = 0;
    if a1_present {
        let mut v3 = 112 * index;
        let mut v4 = 0usize;
        loop {
            result = table_7c4d64[v3] as i8;
            out[v4] = table_7c4d64[v3];
            if result == 0 {
                break;
            }
            let second = table_7c4d64[v3 + 1] as i8;
            v3 += 2;
            out[v4 + 1] = second as u8;
            v4 += 2;
            result = second;
            if result == 0 {
                break;
            }
        }
    }
    result
}

// ---------------------------------------------------------------------------
// Partial functions (undefined register in the Hex-Rays output)
// ---------------------------------------------------------------------------

/// `sub_4C00B0` / `sub_4C00F0` / `sub_4C0130` share one body:
///
/// ```text
/// if (dword_741CC4 != -1) {
///     sub_4C0410();
///     sub_46E9D0(*(int *)((char *)&dword_741CD4[2 * idx] + 2) >> 16);
///     return sub_46E9D0(*(int *)((char *)&dword_741CD0[2 * idx] + 2) >> 16);
/// }
/// return result;                 // result undefined on this path
/// ```
///
/// The `idx == -1` path is `None` (the decompiler never assigns `result`).
fn display_word_pair(
    idx: i32,
    table_cd4: &[u8],
    table_cd0: &[u8],
    mut reset: impl FnMut(),
    mut apply: impl FnMut(i32) -> i32,
) -> Option<i32> {
    if idx == -1 {
        return None;
    }
    reset();
    apply(read_shifted_word(table_cd4, idx as usize));
    Some(apply(read_shifted_word(table_cd0, idx as usize)))
}

/// `sub_4C00B0` (0x004C00B0) -- see [`display_word_pair`].  Partial: the
/// `idx == -1` return value is undefined in the decompilation.
pub fn sub_4c00b0(
    idx: i32,
    table_cd4: &[u8],
    table_cd0: &[u8],
    reset: impl FnMut(),
    apply: impl FnMut(i32) -> i32,
) -> Option<i32> {
    display_word_pair(idx, table_cd4, table_cd0, reset, apply)
}

/// `sub_4C00F0` (0x004C00F0) -- same body; partial for `idx == -1`.
pub fn sub_4c00f0(
    idx: i32,
    table_cd4: &[u8],
    table_cd0: &[u8],
    reset: impl FnMut(),
    apply: impl FnMut(i32) -> i32,
) -> Option<i32> {
    display_word_pair(idx, table_cd4, table_cd0, reset, apply)
}

/// `sub_4C0130` (0x004C0130) -- same body; partial for `idx == -1`.
pub fn sub_4c0130(
    idx: i32,
    table_cd4: &[u8],
    table_cd0: &[u8],
    reset: impl FnMut(),
    apply: impl FnMut(i32) -> i32,
) -> Option<i32> {
    display_word_pair(idx, table_cd4, table_cd0, reset, apply)
}

/// `sub_4BFDC0` (0x004BFDC0): when `dword_741CC4 != -1` calls
/// `sub_46EAF0(dword_741CD4[2 * idx] >> 16)` and returns
/// `sub_46EB20(HIWORD(...), 0, 0, 0, 0, 0, &v1, 0)` with `v1 = -1` on entry.
/// Note the first argument is the *arithmetic* shift (may be negative), while
/// the second is the zero-extended `HIWORD`.  Partial: `idx == -1` returns an
/// undefined value, represented by `None`.
pub fn sub_4bfdc0(
    idx: i32,
    table_cd4: &[u32],
    mut first_46eaf0: impl FnMut(i32),
    second_46eb20: impl FnOnce(i32, i32, &mut i32) -> i32,
) -> Option<i32> {
    if idx == -1 {
        return None;
    }
    let value = table_cd4[2 * idx as usize];
    let shifted = (value as i32) >> 16;
    let hiword = ((value >> 16) & 0xFFFF) as i32;
    first_46eaf0(shifted);
    let mut v1 = -1i32;
    Some(second_46eb20(hiword, 0, &mut v1))
}

/// `sub_4B34E0` (0x004B34E0): `if (dword_741BCC != 0) { sub_545B30(0);
/// dword_741BCC = v1; } return a1;`
///
/// Partial: `v1` (the value stored back into the gate) is undefined in the
/// decompilation, so the replacement is supplied by the caller.
pub fn sub_4b34e0(
    a1: i32,
    dword_741bcc: &mut i32,
    replacement: impl FnOnce() -> i32,
    close_545b30: impl FnOnce(i32),
) -> i32 {
    if *dword_741bcc != 0 {
        close_545b30(0);
        *dword_741bcc = replacement();
    }
    a1
}

/// `sub_49D550` (0x0049D550): zeroes `dword_72B584` and `dword_72B580`; when
/// `dword_72B448 != 0`, calls `sub_545B30(this)` and stores the undefined `v1`
/// back into the gate; returns 0.  Partial: replacement value caller-supplied.
pub fn sub_49d550(
    this: i32,
    dword_72b448: &mut i32,
    dword_72b584: &mut i32,
    dword_72b580: &mut i32,
    replacement: impl FnOnce() -> i32,
    close_545b30: impl FnOnce(i32),
) -> i32 {
    *dword_72b584 = 0;
    *dword_72b580 = 0;
    if *dword_72b448 != 0 {
        close_545b30(this);
        *dword_72b448 = replacement();
    }
    0
}

/// `sub_4979C0` (0x004979C0): gated by `dword_7C4BEC > 1 && dword_826518 != 0
/// && word_82650E == 0`.  With `word_82650C != 0` calls `sub_4FBF90(this, 33)`
/// and returns that result unless `dword_82651C == 2` (then the decompiler
/// calls `sub_517360(v2, 0)` with undefined `v2`).  With `word_82650C == 0`
/// and `dword_82651C == 2` sets `word_82650E = 1` and returns
/// `sub_517360(this, 0)`; otherwise saves `dword_7C4D40`, calls `sub_4FBAE0()`,
/// restores it and returns the saved value.  `None` marks the two undefined
/// paths (outer gate false; `v2` call).
#[allow(clippy::too_many_arguments)]
pub fn sub_4979c0(
    this: i32,
    dword_7c4bec: i32,
    dword_826518: i32,
    word_82650e: &mut i16,
    word_82650c: i16,
    dword_82651c: i32,
    dword_7c4d40: &mut i32,
    call_4fbf90: impl FnOnce(i32, i32) -> i32,
    call_517360: impl FnOnce(i32, i32) -> i32,
    on_4fbae0: impl FnOnce(&mut i32),
) -> Option<i32> {
    if !(dword_7c4bec > 1 && dword_826518 != 0 && *word_82650e == 0) {
        return None;
    }
    if word_82650c != 0 {
        let result = call_4fbf90(this, 33);
        if dword_82651c == 2 {
            return None;
        }
        return Some(result);
    }
    if dword_82651c == 2 {
        *word_82650e = 1;
        return Some(call_517360(this, 0));
    }
    let saved = *dword_7c4d40;
    on_4fbae0(dword_7c4d40);
    *dword_7c4d40 = saved;
    Some(saved)
}

/// `sub_4ECA90` (0x004ECA90): `if (dword_821C4C != 0) { result =
/// sub_545B30(0); dword_821C4C = v1; } return result;`
///
/// Partial: both the return value on the zero-gate path and `v1` are
/// undefined in the decompilation (`None` for the former, caller-supplied
/// replacement for the latter).
pub fn sub_4eca90(
    dword_821c4c: &mut i32,
    close_545b30: impl FnOnce(i32) -> i32,
    replacement: impl FnOnce() -> i32,
) -> Option<i32> {
    if *dword_821c4c == 0 {
        return None;
    }
    let result = close_545b30(0);
    *dword_821c4c = replacement();
    Some(result)
}

/// Globals written by `sub_4C03B0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct State4c03b0 {
    pub dword_741cc8: i32,
    pub dword_741ccc: i32,
    pub dword_741cd0_0: i32,
    pub dword_741d68: i32,
}

/// `sub_4C03B0` (0x004C03B0): only when `dword_741CC4 != -1 &&
/// dword_7C4BE4 == 0`: `dword_741CC8 = sub_4C0290();`
/// `dword_741CCC = v0; dword_741CD0[0] = v0; dword_741D68 = 1;`
/// `sub_519300(10, sub_4C1570); sub_4C0410();`
///
/// Partial: `v0` is an undefined register.  When `unknown_v0` is `None` the
/// two dependent stores are left untouched instead of inventing a value.
/// Returns whether the gated body ran.
pub fn sub_4c03b0(
    idx: i32,
    dword_7c4be4: i32,
    state: &mut State4c03b0,
    get_4c0290: impl FnOnce() -> i32,
    unknown_v0: Option<i32>,
    schedule_519300: impl FnOnce(i32, u32),
    reset_4c0410: impl FnOnce(),
) -> bool {
    if idx == -1 || dword_7c4be4 != 0 {
        return false;
    }
    state.dword_741cc8 = get_4c0290();
    if let Some(v0) = unknown_v0 {
        state.dword_741ccc = v0;
        state.dword_741cd0_0 = v0;
    }
    state.dword_741d68 = 1;
    schedule_519300(10, 0x004C_1570);
    reset_4c0410();
    true
}

/// A menu node touched by `sub_48DF60`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiNode48df60 {
    /// Flags byte at node `+8`.
    pub flags_8: u8,
    /// Dword at node `+88` (`v7[22]`).
    pub field_22: i32,
}

/// `sub_48DF60` (0x0048DF60): looks up seven nodes through `sub_47EE80(a2,
/// label)` and applies the decompiled flag masks:
///
/// * `PresetButton_5`: `&= !0x80`
/// * (when `a1 != 2`) `MenuTitle_0`: `field_22 = sub_530080(v2)` -- `v2` is
///   undefined in the decompilation, so the port accepts `make_530080` as an
///   optional caller-supplied source and is marked partial
/// * `MirrorButton_0`: `&= !0x80`
/// * `OpponentListButton_8`: `&= 0x7E`
/// * `CopRadarListButton_6`: `|= 0x80; &= !1`
/// * `SplitTimeButton_3`: `&= !1`
/// * `DamageListButton_1`: `&= !1` (its lookup result is returned)
///
/// The label names are the IDA label names, not claimed game string contents.
pub fn sub_48df60(
    a1: i32,
    a2: i32,
    nodes: &mut [UiNode48df60],
    mut find_47ee80: impl FnMut(i32, &str) -> Option<usize>,
    make_530080: Option<impl FnOnce() -> i32>,
) -> Option<usize> {
    let mut make_530080 = make_530080;
    let mut last = find_47ee80(a2, "PresetButton_5");
    if let Some(index) = last {
        nodes[index].flags_8 &= !0x80;
    }
    if a1 != 2 {
        if let Some(index) = find_47ee80(a2, "MenuTitle_0") {
            if let Some(make) = make_530080.take() {
                nodes[index].field_22 = make();
            }
        }
    }
    if let Some(index) = find_47ee80(a2, "MirrorButton_0") {
        nodes[index].flags_8 &= !0x80;
    }
    if let Some(index) = find_47ee80(a2, "OpponentListButton_8") {
        nodes[index].flags_8 &= 0x7E;
    }
    if let Some(index) = find_47ee80(a2, "CopRadarListButton_6") {
        nodes[index].flags_8 |= 0x80;
        nodes[index].flags_8 &= !1;
    }
    if let Some(index) = find_47ee80(a2, "SplitTimeButton_3") {
        nodes[index].flags_8 &= !1;
    }
    last = find_47ee80(a2, "DamageListButton_1");
    if let Some(index) = last {
        nodes[index].flags_8 &= !1;
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    // ---- helpers ----------------------------------------------------------

    fn table_with_shifted_word(idx: usize, value: u16) -> Vec<u8> {
        let mut table = vec![0u8; (idx + 1) * 8];
        let off = idx * 8 + 2;
        let shifted = u32::from(value) << 16;
        table[off..off + 4].copy_from_slice(&shifted.to_le_bytes());
        table
    }

    #[test]
    fn sub_492620_forwards_global_and_this() {
        let seen = RefCell::new((0, 0));
        let result = sub_492620(0x1234, |global, this| {
            *seen.borrow_mut() = (global, this);
            0x77
        });
        assert_eq!(*seen.borrow(), (0x72939c, 0x1234));
        assert_eq!(result, 0x77);
    }

    #[test]
    fn sub_497dd0_forwards_this_and_104() {
        assert_eq!(sub_497dd0(0x55, |this, arg| this + arg), 0x55 + 104);
    }

    #[test]
    fn sub_49f1f0_inserts_three_zero_words_and_tail() {
        let captured = RefCell::new([0i32; 12]);
        sub_49f1f0([1, 2, 3, 4, 5, 6], |args| {
            *captured.borrow_mut() = args;
        });
        assert_eq!(*captured.borrow(), [1, 2, 0, 0, 0, 4, 3, 5, 6, 1, 1024, 0]);
    }

    #[test]
    fn sub_49f1a0_appends_1024_and_zero() {
        let captured = RefCell::new([0i32; 12]);
        sub_49f1a0([10, 20, 30, 40, 50, 60, 70, 80, 90, 100], |args| {
            *captured.borrow_mut() = args;
        });
        assert_eq!(
            *captured.borrow(),
            [10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 1024, 0]
        );
    }

    #[test]
    fn sub_4870e0_passes_zero_global_and_this() {
        let seen = RefCell::new((0, 0, 0));
        let result = sub_4870e0(0x44, 0x7c3ecc, |a, b, c| {
            *seen.borrow_mut() = (a, b, c);
        });
        assert_eq!(*seen.borrow(), (0, 0x7c3ecc, 0x44));
        assert_eq!(result, 0);
    }

    #[test]
    fn sub_48b4d0_calls_both_helpers_with_the_same_global() {
        let log = RefCell::new(Vec::new());
        let result = sub_48b4d0(
            0x5b7b2c,
            |v| log.borrow_mut().push(100 + v),
            |v| log.borrow_mut().push(200 + v),
        );
        assert_eq!(result, 0);
        assert_eq!(*log.borrow(), [100 + 0x5b7b2c, 200 + 0x5b7b2c]);
    }

    #[test]
    fn sub_4974d0_runs_only_when_gate_differs_from_minus_one() {
        let log = RefCell::new(Vec::new());
        sub_4974d0(
            0,
            0x7c4b80,
            0x5b82f8,
            |a, b| {
                log.borrow_mut().push(a + b);
            },
            || log.borrow_mut().push(7),
        );
        assert_eq!(*log.borrow(), [0x7c4b80 + 0x5b82f8, 7]);

        log.borrow_mut().clear();
        sub_4974d0(
            -1,
            1,
            2,
            |_, _| log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
        );
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn sub_4f8000_shows_box_with_flags_and_terminates() {
        let log = RefCell::new(Vec::new());
        sub_4f8000(
            "cannot start",
            "Need for Speed 4",
            |message, title, flags| {
                log.borrow_mut()
                    .push((message.to_string(), title.to_string(), flags));
            },
            || {
                log.borrow_mut()
                    .push(("terminate".to_string(), String::new(), 0))
            },
        );
        let log = log.borrow();
        assert_eq!(log[0].0, "cannot start");
        assert_eq!(log[0].1, "Need for Speed 4");
        assert_eq!(log[0].2, 0x51010);
        assert_eq!(log[1].0, "terminate");
    }

    #[test]
    fn sub_48e300_clears_state_and_keeps_call_order() {
        let log = RefCell::new(Vec::new());
        let mut cd4 = 9;
        let mut cd8 = 8;
        let result = sub_48e300(
            0x99,
            0x7c3c10,
            0x7c4ce4,
            &mut cd4,
            &mut cd8,
            || log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
            || log.borrow_mut().push(3),
            |a, b| log.borrow_mut().push(400 + a + b),
            || log.borrow_mut().push(5),
        );
        assert_eq!(result, 0x99);
        assert_eq!((cd4, cd8), (0, 0));
        assert_eq!(*log.borrow(), [1, 2, 3, 400 + 0x7c3c10 + 0x7c4ce4, 5]);
    }

    #[test]
    fn sub_492630_stops_at_zero_sentinel_and_skips_none() {
        let lookups = RefCell::new(Vec::new());
        let mut table = vec![0xAA, 0xBB, 0xCC, 0xDD];
        let mut answers = vec![Some(100), None, Some(200)].into_iter();
        let result = sub_492630(
            &[11, 22, 0, 33],
            5,
            |a2| {
                lookups.borrow_mut().push(a2);
                answers.next().unwrap_or(None)
            },
            &mut table,
            || 0x4321,
        );
        assert_eq!(result, 0x4321);
        assert_eq!(*lookups.borrow(), [5, 5]);
        assert_eq!(table, [100, 0xBB, 0xCC, 0xDD]);
    }

    #[test]
    fn sub_4c27c0_orders_calls_and_snapshots_globals() {
        let log = RefCell::new(Vec::new());
        let mut v5c3930 = 7u32;
        let mut v5c3934 = 0x1001u32;
        let mut v741d74 = 0u32;
        let mut v741d78 = 0u32;
        let result = sub_4c27c0(
            &mut v5c3930,
            &mut v5c3934,
            &mut v741d74,
            &mut v741d78,
            |tag, arg| log.borrow_mut().push((tag, arg)),
            || 0x1234,
        );
        assert_eq!(result, 0x1234);
        assert_eq!(
            *log.borrow(),
            [(1, 0), (2, 3), (3, 0), (4, 0), (5, 0), (6, 0)]
        );
        assert_eq!(v741d74, 7);
        assert_eq!(v5c3930, 16);
        assert_eq!(v741d78, 0x1001);
        assert_eq!(v5c3934, 0x1005);
    }

    #[test]
    fn sub_4cd120_checks_all_three_gates() {
        let log = RefCell::new(Vec::new());
        let tail = |ptr: i32| {
            log.borrow_mut().push(900 + ptr);
            55
        };
        // gate 7C8AA0 == 0, *a1 == 1: pre only, middle skipped, tail.
        let r = sub_4cd120(
            1,
            1,
            0,
            0,
            1,
            |p| log.borrow_mut().push(100 + p),
            |p| log.borrow_mut().push(200 + p),
            || log.borrow_mut().push(300),
            tail,
        );
        assert_eq!(r, 55);
        assert_eq!(*log.borrow(), [101, 901]);

        log.borrow_mut().clear();
        // gate != 0, a1 value 2, 7C3D40 != 1, 7C85E0 != 0: post + middle + extra.
        let r = sub_4cd120(
            2,
            2,
            7,
            0,
            1,
            |p| log.borrow_mut().push(100 + p),
            |p| log.borrow_mut().push(200 + p),
            || log.borrow_mut().push(300),
            tail,
        );
        assert_eq!(r, 55);
        assert_eq!(*log.borrow(), [202, 300, 102, 902]);

        log.borrow_mut().clear();
        // gate != 0, 7C3D40 == 1: middle skipped even though *a1 != 1.
        let r = sub_4cd120(
            2,
            2,
            7,
            1,
            1,
            |p| log.borrow_mut().push(100 + p),
            |p| log.borrow_mut().push(200 + p),
            || log.borrow_mut().push(300),
            tail,
        );
        assert_eq!(r, 55);
        assert_eq!(*log.borrow(), [102, 902]);
    }

    #[test]
    fn sub_49db30_saves_and_restores_the_scratch_window() {
        let mut window = 0x55;
        let mut slot = 0x10;
        let zero_log = RefCell::new(Vec::new());
        let saved = sub_49db30(
            0xABCD,
            &mut window,
            1,
            &mut slot,
            |local, flag| zero_log.borrow_mut().push((*local, flag)),
            || zero_log.borrow_mut().push((-1, -1)),
        );
        assert_eq!(saved, 0x55);
        assert_eq!(window, 0x55);
        assert_eq!(slot, 0xABCD);
        assert!(zero_log.borrow().is_empty());

        zero_log.borrow_mut().clear();
        let saved = sub_49db30(
            0x1234,
            &mut window,
            0,
            &mut slot,
            |local, flag| {
                zero_log.borrow_mut().push((*local, flag));
                *local = 0;
            },
            || zero_log.borrow_mut().push((99, 99)),
        );
        assert_eq!(saved, 0x55);
        assert_eq!(window, 0x55);
        assert_eq!(slot, 0xABCD);
        assert_eq!(*zero_log.borrow(), [(0x1234, 0), (99, 99)]);
    }

    #[test]
    fn sub_4c0210_dispatches_on_strstr_and_reads_shifted_words() {
        let table_cd4 = table_with_shifted_word(1, 0x1234);
        let table_cd0 = table_with_shifted_word(1, 0x5678);
        let log = RefCell::new(Vec::new());
        let mut hit = false;
        sub_4c0210(
            1,
            "Intel(R) something",
            "Microsoft",
            |haystack, needle| {
                assert_eq!((haystack, needle), ("Intel(R) something", "Microsoft"));
                hit
            },
            |v| log.borrow_mut().push(100 + v as i32),
            || log.borrow_mut().push(200),
            |v| log.borrow_mut().push(300 + v),
            &table_cd4,
            &table_cd0,
        );
        assert_eq!(*log.borrow(), [200, 0x1234 + 300, 0x5678 + 300]);

        log.borrow_mut().clear();
        hit = true;
        sub_4c0210(
            1,
            "x",
            "Microsoft",
            |_, _| hit,
            |v| log.borrow_mut().push(100 + v as i32),
            || log.borrow_mut().push(200),
            |v| log.borrow_mut().push(300 + v),
            &table_cd4,
            &table_cd0,
        );
        assert_eq!(*log.borrow(), [116]);

        log.borrow_mut().clear();
        hit = true;
        sub_4c0210(
            -1,
            "x",
            "Microsoft",
            |_, _| hit,
            |v| log.borrow_mut().push(100 + v as i32),
            || log.borrow_mut().push(200),
            |v| log.borrow_mut().push(300 + v),
            &table_cd4,
            &table_cd0,
        );
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn sub_4c2740_polling_loop_caps_at_384() {
        // Non-zero poll returns immediately.
        let log = RefCell::new(Vec::new());
        let mut out = 0;
        let r = sub_4c2740(
            0,
            0x7c3d60,
            &mut out,
            || log.borrow_mut().push(1),
            || {
                log.borrow_mut().push(2);
                10
            },
            |v| log.borrow_mut().push(300 + v),
            |v| {
                log.borrow_mut().push(400 + v);
                7
            },
            || log.borrow_mut().push(5),
        );
        assert_eq!(r, 7);
        assert_eq!(out, 0x7c3d60);
        assert_eq!(*log.borrow(), [1, 2, 300, 401]);

        // 200 + 200 crosses 384: the loop returns the second advance value.
        let log = RefCell::new(Vec::new());
        let mut out = 0;
        let r = sub_4c2740(
            1,
            9,
            &mut out,
            || log.borrow_mut().push(1),
            || 200,
            |v| log.borrow_mut().push(300 + v),
            |_| {
                log.borrow_mut().push(400);
                0
            },
            || {
                log.borrow_mut().push(500);
            },
        );
        assert_eq!(r, 200);
        assert_eq!(out, 9);
        // flag != 0: no init; first advance before poll; then 2 iterations.
        assert_eq!(*log.borrow(), [300, 400, 500, 400, 500]);
    }

    #[test]
    fn sub_4eec50_stores_duplicate_fields_and_forwards_twelve_args() {
        let mut header = [0i32; 2];
        let mut tail = [0i16; 4];
        let captured = RefCell::new([0i32; 11]);
        let r = sub_4eec50(
            &mut header,
            &mut tail,
            1,
            2,
            3,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            |a4, a7| {
                assert_eq!((a4, a7), (3, 7));
                0x99
            },
            |tail_slice, args| {
                assert_eq!(tail_slice.len(), 4);
                *captured.borrow_mut() = args;
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(header, [0x99, 0x99]);
        assert_eq!(
            *captured.borrow(),
            [1, 2, 3, 0x99, 0x99, 5, 6, 8, 9, 10, 11]
        );
    }

    #[test]
    fn sub_48e350_toggles_between_two_branches() {
        let mut state = ToggleState48e350 {
            dword_728cd4: 9,
            dword_728cd8: 1,
            dword_728ce4: 5,
        };
        let log = RefCell::new(Vec::new());
        let r = sub_48e350(0x77, &mut state, |tag, arg| {
            log.borrow_mut().push((tag, arg));
        });
        assert_eq!(r, 0);
        assert_eq!(state.dword_728cd4, 0);
        assert_eq!(state.dword_728cd8, 0);
        assert_eq!(state.dword_728ce4, 5);
        assert_eq!(*log.borrow(), [(1, 0), (2, 0), (3, 0)]);

        log.borrow_mut().clear();
        let r = sub_48e350(0x77, &mut state, |tag, arg| {
            log.borrow_mut().push((tag, arg));
        });
        assert_eq!(r, 0);
        assert_eq!(state.dword_728cd4, 0);
        assert_eq!(state.dword_728cd8, 1);
        assert_eq!(state.dword_728ce4, 0);
        assert_eq!(*log.borrow(), [(4, 51), (5, 0)]);
    }

    #[test]
    fn sub_485fd0_loops_ten_times_and_returns_nine() {
        let mut flags = vec![0u8; 1200];
        flags[0] = 1;
        flags[120 * 7] = 0x80;
        flags[120 * 9] = 1;
        let hits = RefCell::new(Vec::new());
        let r = sub_485fd0(&flags, |a, b| hits.borrow_mut().push((a, b)));
        assert_eq!(r, 9);
        assert_eq!(
            *hits.borrow(),
            [(3, -13305387), (3, -13305387), (3, -13305387)]
        );

        let empty = vec![0u8; 1200];
        hits.borrow_mut().clear();
        assert_eq!(sub_485fd0(&empty, |a, b| hits.borrow_mut().push((a, b))), 9);
        assert!(hits.borrow().is_empty());
    }

    fn switch_record() -> [u8; 12] {
        let mut record = [0u8; 12];
        record[1] = 7;
        record[2] = 8;
        record[3] = 9;
        record[4..8].copy_from_slice(&0x1122_3344u32.to_le_bytes());
        record[8..12].copy_from_slice(&0x5566_7788u32.to_le_bytes());
        record
    }

    #[test]
    fn sub_4eb050_and_sub_4eb100_have_mirrored_gates() {
        let record = switch_record();

        // sub_4EB050 with word=0: return record address, no decode.
        let mut state = SwitchGlobals4eb::default();
        let r = sub_4eb050(0x1000, &record, 0, &mut state, |_| 55, |_, _, _| 66);
        assert_eq!(r, 0x1000);
        assert_eq!(state.dword_5bcfb0, 1);
        assert_eq!(state.dword_8219e4, 0);

        // sub_4EB050 with word!=0: decode and lookup.
        let mut state = SwitchGlobals4eb::default();
        let seen_key = RefCell::new(0u32);
        let r = sub_4eb050(
            0x1000,
            &record,
            1,
            &mut state,
            |key| {
                *seen_key.borrow_mut() = key;
                42
            },
            |_, _, _| 66,
        );
        assert_eq!(r, 42);
        assert_eq!(*seen_key.borrow(), 7);
        assert_eq!(state.dword_5bcfb0, 1);
        assert_eq!(state.dword_8219e4, 7);
        assert_eq!(state.dword_821b14, 0x1122_3344);
        assert_eq!(state.dword_821b18, 8);
        assert_eq!(state.dword_821b1c, 9);

        // sub_4EB050 missing id -> fallback with args (flag, 0, u32@+8).
        let mut state = SwitchGlobals4eb::default();
        let fallback = RefCell::new((0, 0, 0));
        let r = sub_4eb050(
            0x1000,
            &record,
            1,
            &mut state,
            |_| -1,
            |gate, zero, tail| {
                *fallback.borrow_mut() = (*gate, zero, tail);
                123
            },
        );
        assert_eq!(r, 123);
        assert_eq!(*fallback.borrow(), (0, 0, 0x5566_7788u32 as i32));
        assert_eq!(state.dword_5bcfb0, 0);

        // sub_4EB100 with word!=0: only gate set, no decode.
        let mut state = SwitchGlobals4eb::default();
        let r = sub_4eb100(0x2000, &record, 1, &mut state, |_| 55, |_, _, _| 66);
        assert_eq!(r, 0x2000);
        assert_eq!(state.dword_5bcfb0, 1);
        assert_eq!(state.dword_8219e4, 0);

        // sub_4EB100 with word==0: decode path.
        let mut state = SwitchGlobals4eb::default();
        let r = sub_4eb100(
            0x2000,
            &record,
            0,
            &mut state,
            |key| {
                assert_eq!(key, 7);
                0x77
            },
            |_, _, _| 66,
        );
        assert_eq!(r, 0x77);
        assert_eq!(state.dword_5bcfb0, 1);
        assert_eq!(state.dword_821b14, 0x1122_3344);
    }

    #[test]
    fn sub_4fb8e0_takes_the_network_branch_or_sets_fallback_words() {
        let mut state = State4fb8e0::default();
        let applied = RefCell::new(Vec::new());
        let mut field = 0x1234;
        let r = sub_4fb8e0(
            Some(&mut field),
            &mut state,
            3,
            1,
            2,
            || 5,
            |v| applied.borrow_mut().push(v),
        );
        assert_eq!(r, 0);
        assert_eq!(state.word_8264c2, 1);
        assert_eq!(state.word_82650e, 0);
        assert_eq!(state.word_826512, 0);
        assert_eq!(*applied.borrow(), [5]);
        assert_eq!(field, 0);

        // -1 is not applied, field still cleared when dword_82651C == 2.
        let mut state = State4fb8e0::default();
        let applied = RefCell::new(Vec::new());
        let mut field = 0x1234;
        sub_4fb8e0(
            Some(&mut field),
            &mut state,
            3,
            1,
            2,
            || -1,
            |v| applied.borrow_mut().push(v),
        );
        assert!(applied.borrow().is_empty());
        assert_eq!(field, 0);

        // dword_82651C != 2 leaves the field alone.
        let mut state = State4fb8e0::default();
        let mut field = 0x1234;
        sub_4fb8e0(Some(&mut field), &mut state, 3, 1, 3, || 1, |_| {});
        assert_eq!(field, 0x1234);

        // Fallback branch.
        let mut state = State4fb8e0::default();
        let applied = RefCell::new(Vec::new());
        sub_4fb8e0(
            None,
            &mut state,
            0,
            1,
            2,
            || 5,
            |v| applied.borrow_mut().push(v),
        );
        assert_eq!(state.word_8264c2, 1);
        assert_eq!(state.word_82650e, 1);
        assert_eq!(state.word_826512, 1);
        assert!(applied.borrow().is_empty());
    }

    #[test]
    fn sub_4bf300_writes_field_order_and_conditional_seed() {
        let mut object = vec![0u8; 240];
        write_u16_le(&mut object, 12, 0x1234);
        let mut next = 100i32;
        let r = sub_4bf300(0xABC, &mut object, || {
            let v = next;
            next += 1;
            v
        });
        assert_eq!(r, 0xABC);
        assert_eq!(read_u16_le(&object, 218), 100);
        assert_eq!(read_u16_le(&object, 220), 101);
        assert_eq!(read_u16_le(&object, 226), 102);
        assert_eq!(read_u16_le(&object, 222), 103);
        assert_eq!(read_u16_le(&object, 224), 104);
        assert_eq!(read_u16_le(&object, 228), 105);
        assert_eq!(read_u16_le(&object, 230), 106);
        assert_eq!(next, 107);
        assert_eq!(read_u16_le(&object, 234), 0);
        assert_eq!(read_u16_le(&object, 232), 0);
        assert_eq!(read_u16_le(&object, 88), 0);
        assert_eq!(read_u32_le(&object, 116), 0x004B_EB20);
        assert_eq!(read_u16_le(&object, 238), 0x1234);
        assert_eq!(read_u16_le(&object, 236), 0);

        // Already seeded: word 238 and 236 are not touched.
        write_u16_le(&mut object, 238, 0x7777);
        write_u16_le(&mut object, 236, 0x5555);
        let mut n = 0;
        sub_4bf300(1, &mut object, || {
            n += 1;
            n
        });
        assert_eq!(read_u16_le(&object, 238), 0x7777);
        assert_eq!(read_u16_le(&object, 236), 0x5555);
    }

    #[test]
    fn sub_4c6540_calls_converters_then_combines_v6_words() {
        let log = RefCell::new(Vec::new());
        let r = sub_4c6540(
            &[1, 2],
            &[3, 4],
            5,
            6,
            |input| {
                log.borrow_mut().push(1);
                assert_eq!(input, [1, 2]);
                [10, 20, 30]
            },
            |input| {
                log.borrow_mut().push(2);
                assert_eq!(input, [3, 4]);
                [40, 50, 60]
            },
            |a4, a3| {
                log.borrow_mut().push(3);
                assert_eq!((a4, a3), (6, 5));
                [1, 2, 3, 4, 5, 6, 7, 8]
            },
            |x, y| {
                log.borrow_mut().push(4);
                assert_eq!((x, y), (40, 50));
                0x55AA
            },
        );
        assert_eq!(r, 0x55AA);
        assert_eq!(*log.borrow(), [1, 2, 3, 4]);
    }

    #[test]
    fn sub_4bc880_dispatches_on_mode_word_and_two_globals() {
        let mut object = vec![0u8; 96];
        object[8] = 0x80;
        object[36] = 0;
        write_u16_le(&mut object, 94, 2);
        let prep = RefCell::new(Vec::new());
        let r = sub_4bc880(
            0xAAAA,
            &mut object,
            1,
            1,
            1,
            |code| prep.borrow_mut().push(code),
            |code, this, a2| code + this as i32 + a2,
        );
        assert_eq!(r, 0x004B_B410 + 0xAAAA + 1);
        assert_eq!(*prep.borrow(), [0x004B_C240]);
        assert_eq!(object[8], 0x81);

        // flag already set in byte 36 -> no extra flag set.
        let mut object = vec![0u8; 96];
        object[36] = 1;
        write_u16_le(&mut object, 94, 2);
        let r = sub_4bc880(
            2,
            &mut object,
            0,
            1,
            0,
            |_| panic!("a2 == 0 must not prep"),
            |code, this, a2| code + this + a2,
        );
        assert_eq!(r, 0x004B_BC50 + 2);
        assert_eq!(object[8], 0);

        // Other mode, a2 != 0, dword_729284 == 0.
        let mut object = vec![0u8; 96];
        write_u16_le(&mut object, 94, 5);
        let prep = RefCell::new(Vec::new());
        let r = sub_4bc880(
            3,
            &mut object,
            4,
            0,
            0,
            |code| prep.borrow_mut().push(code),
            |code, this, a2| code + this + a2,
        );
        assert_eq!(r, 0x004B_9DF0 + 3 + 4);
        assert_eq!(*prep.borrow(), [0x004B_A4B0]);

        // Other mode, dword_729284 != 0.
        let mut object = vec![0u8; 96];
        write_u16_le(&mut object, 94, 5);
        let r = sub_4bc880(
            3,
            &mut object,
            0,
            0,
            1,
            |_| {},
            |code, this, a2| code + this + a2,
        );
        assert_eq!(r, 0x004B_9540 + 3);
    }

    #[test]
    fn sub_48b0e0_validates_and_packs_cursor_words() {
        let mut cursor = GridCursor48b0e0 {
            field_96_hi: 10,
            word_100: 0,
            word_102: 0,
            has_callback: false,
        };
        // Negative index returns 0 without writes.
        let r = sub_48b0e0(
            1,
            2,
            3,
            4,
            &mut cursor,
            |_, _| -1,
            |_, _| 4,
            |_| 100,
            |_, _| 9,
        );
        assert_eq!(r, 0);
        assert_eq!(cursor.word_100, 0);

        // Negative column returns 0.
        let r = sub_48b0e0(
            1,
            2,
            3,
            4,
            &mut cursor,
            |_, _| 3,
            |_, _| -1,
            |_| 100,
            |_, _| 9,
        );
        assert_eq!(r, 0);

        // Capacity too small: capacity - 1 < v12 -> 0, no writes.
        let r = sub_48b0e0(
            1,
            2,
            3,
            4,
            &mut cursor,
            |_, _| 3,
            |_, _| 4,
            |_| 14,
            |_, _| 9,
        );
        assert_eq!(r, 0);
        assert_eq!(cursor.word_100, 0);

        // Success without callback.
        let r = sub_48b0e0(
            1,
            2,
            3,
            4,
            &mut cursor,
            |_, _| 3,
            |_, _| 4,
            |_| 15,
            |_, _| 9,
        );
        assert_eq!(r, 0);
        assert_eq!(cursor.word_100, 14);
        assert_eq!(cursor.word_102, 3);

        // Success with callback receives packed words + a2.
        cursor.has_callback = true;
        let seen = RefCell::new((0, 0));
        let r = sub_48b0e0(
            1,
            0x77,
            3,
            4,
            &mut cursor,
            |_, _| 3,
            |_, _| 4,
            |_| 100,
            |packed, a2| {
                *seen.borrow_mut() = (packed, a2);
                0x99
            },
        );
        assert_eq!(r, 0x99);
        assert_eq!(*seen.borrow(), ((3 << 16) + 14, 0x77));
    }

    #[test]
    fn sub_4ae780_reads_tables_and_fills_words_in_order() {
        let mut object = vec![0u8; 136];
        write_u16_le(&mut object, 96, 1); // high word of the dword at +94
        let mut next = 1000i32;
        let mut packed = 0u32;
        let r = sub_4ae780(&mut object, &[10, 20], &[30, 40], 1, &mut packed, || {
            let v = next;
            next += 1;
            v
        });
        assert_eq!(r, 1011);
        assert_eq!(next, 1012);
        assert_eq!(read_u16_le(&object, 12), 20 + 140);
        assert_eq!(read_u16_le(&object, 14), 40);
        assert_eq!(read_u16_le(&object, 120), 2000);
        assert_eq!(read_u16_le(&object, 126), 1999);
        assert_eq!(read_u16_le(&object, 100), 0);
        assert_eq!(read_u16_le(&object, 118), 0);
        assert_eq!(read_u16_le(&object, 124), 0);
        assert_eq!(read_u16_le(&object, 104), 1000);
        assert_eq!(read_u16_le(&object, 106), 1001);
        assert_eq!(read_u16_le(&object, 110), 1002);
        assert_eq!(read_u16_le(&object, 112), 1003);
        assert_eq!(read_u16_le(&object, 108), 1004);
        assert_eq!(read_u16_le(&object, 114), 1005);
        assert_eq!(read_u16_le(&object, 116), 1006);
        assert_eq!(read_u16_le(&object, 128), 1007);
        assert_eq!(read_u16_le(&object, 130), 1008);
        assert_eq!(read_u16_le(&object, 132), 1009);
        assert_eq!(packed, 1010 | (1011u32 << 16));
    }

    #[test]
    fn sub_4ae780_keeps_nonzero_limit_and_skips_optional_pair() {
        let mut object = vec![0u8; 136];
        write_u16_le(&mut object, 96, 0);
        write_u16_le(&mut object, 120, 500);
        let mut packed = 0xDEAD_BEEF;
        let mut n = 0;
        let r = sub_4ae780(&mut object, &[10], &[30], 0, &mut packed, || {
            n += 1;
            n
        });
        assert_eq!(n, 10);
        assert_eq!(r, 10);
        assert_eq!(read_u16_le(&object, 12), 150);
        assert_eq!(read_u16_le(&object, 126), 499);
        assert_eq!(packed, 0xDEAD_BEEF);
    }

    #[test]
    fn sub_490ca0_finds_first_escape_node_from_start() {
        let records = [
            NodeRecord70 {
                kind: 6,
                flags2: 0,
                name: "Escape",
            },
            NodeRecord70 {
                kind: 1,
                flags2: 0,
                name: "Escape",
            },
            NodeRecord70 {
                kind: 6,
                flags2: 1,
                name: "Escape",
            },
            NodeRecord70 {
                kind: 6,
                flags2: 0,
                name: "Escape",
            },
            NodeRecord70 {
                kind: 0,
                flags2: 0,
                name: "",
            },
            NodeRecord70 {
                kind: 6,
                flags2: 0,
                name: "Escape",
            },
        ];
        let mut needle_seen = Vec::new();
        let seen = RefCell::new(Vec::new());
        let (out, found) = sub_490ca0(true, 1, &records, "Escape", |name, needle| {
            needle_seen.push(name.to_string());
            seen.borrow_mut()
                .push((name.to_string(), needle.to_string()));
            (name == needle).then_some(()).is_some()
        });
        assert_eq!(out, 2);
        assert_eq!(found, Some(3));
        assert_eq!(needle_seen, ["Escape".to_string()]);
        assert_eq!(seen.borrow()[0].1, "Escape");

        assert_eq!(
            sub_490ca0(false, 0, &records, "Escape", |_, _| true),
            (0, None)
        );
        // A zero record terminates the scan even though a later match exists.
        let (out, found) = sub_490ca0(true, 4, &records, "Escape", |_, _| true);
        assert_eq!((out, found), (0, None));
        // Non-matching needle never returns a record.
        assert_eq!(
            sub_490ca0(true, 0, &records, "Other", |_, _| false),
            (0, None)
        );
    }

    #[test]
    fn sub_48aba0_toggles_entry_and_uses_callback_gate() {
        let mut entries = [0i32, 1];
        let log = RefCell::new(Vec::new());
        let mut state = UiListState48aba0 {
            flags11: 0,
            selected_140: 2,
            has_callback: false,
        };
        let r = sub_48aba0(
            0x100,
            9,
            1,
            &mut state,
            |a1| {
                assert_eq!(a1, 0x100);
                2
            },
            |a1, a2| {
                assert_eq!((a1, a2), (0x100, 9));
                2
            },
            |_, idx| (idx % 2) as usize,
            &mut entries,
            |a1, idx, val| log.borrow_mut().push((a1, idx, val)),
            |_| panic!("no callback expected"),
            || panic!("no callback expected"),
        );
        assert_eq!(r, 1);
        assert_eq!(entries[0], 1);
        assert_eq!(*log.borrow(), [(0x100, 2, 1)]);

        // flags bit 1 disables immediately.
        state.flags11 = 2;
        let r = sub_48aba0(
            0,
            0,
            0,
            &mut state,
            |_| panic!(),
            |_, _| panic!(),
            |_, _| panic!(),
            &mut entries,
            |_, _, _| panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(r, 0);

        // count <= a3 returns 0.
        state.flags11 = 0;
        let r = sub_48aba0(
            0,
            0,
            2,
            &mut state,
            |_| 2,
            |_, _| panic!(),
            |_, _| panic!(),
            &mut entries,
            |_, _, _| panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(r, 0);

        // find == -1 returns 0.
        let r = sub_48aba0(
            0,
            0,
            0,
            &mut state,
            |_| 5,
            |_, _| -1,
            |_, _| panic!(),
            &mut entries,
            |_, _, _| panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(r, 0);

        // flags bit 4 skips entry update; callback path.
        state.flags11 = 0x10;
        state.has_callback = true;
        let r = sub_48aba0(
            0x100,
            9,
            1,
            &mut state,
            |_| 2,
            |_, _| 2,
            |_, _| panic!("entry must be skipped"),
            &mut entries,
            |_, _, _| panic!("select must be skipped"),
            |idx| log.borrow_mut().push((0, idx, 0)),
            || 0x1234,
        );
        assert_eq!(r, 0x1234);
        assert_eq!(log.borrow().len(), 2);
        assert_eq!(log.borrow()[1], (0, 2, 0));

        // toggles 1 -> 0 when the entry is already set.
        entries[0] = 1;
        state.flags11 = 0;
        state.has_callback = false;
        let mut selected_value = 0;
        let r = sub_48aba0(
            0x100,
            9,
            1,
            &mut state,
            |_| 5,
            |_, _| 2,
            |_, idx| (idx % 2) as usize,
            &mut entries,
            |_, _, val| selected_value = val,
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(r, 1);
        assert_eq!(entries[0], 0);
        assert_eq!(selected_value, 0);
    }

    #[test]
    fn sub_4b0ea0_probes_then_fills_words() {
        let mut object = vec![0u8; 132];
        write_u32_le(&mut object, 28, 0x40);
        let mut packed = 0u32;
        let mut next = 100i32;
        let probe = RefCell::new((0, 0));
        let r = sub_4b0ea0(
            9,
            &mut object,
            1,
            &mut packed,
            |field28, a2| {
                *probe.borrow_mut() = (field28, a2);
                (1, Some(321))
            },
            || {
                let v = next;
                next += 1;
                v
            },
        );
        assert_eq!(r, 113);
        assert_eq!(*probe.borrow(), (0x40, 9));
        assert_eq!(read_u16_le(&object, 118), 321);
        assert_eq!(read_u16_le(&object, 124), 321);
        assert_eq!(read_u16_le(&object, 120), 2000);
        assert_eq!(read_u16_le(&object, 126), 1999);
        assert_eq!(read_u16_le(&object, 96), 0);
        assert_eq!(read_u16_le(&object, 102), 103); // written by the getter list
        assert_eq!(read_u16_le(&object, 98), 100);
        assert_eq!(read_u16_le(&object, 100), 101);
        assert_eq!(read_u16_le(&object, 104), 102);
        assert_eq!(read_u16_le(&object, 106), 104);
        assert_eq!(read_u16_le(&object, 116), 105);
        assert_eq!(read_u16_le(&object, 108), 106);
        assert_eq!(read_u16_le(&object, 110), 107);
        assert_eq!(read_u16_le(&object, 112), 108);
        assert_eq!(read_u16_le(&object, 114), 109);
        assert_eq!(read_u16_le(&object, 128), 110);
        assert_eq!(read_u16_le(&object, 130), 111);
        assert_eq!(packed, 112 | (113u32 << 16));

        // Probe zero result: word 118 stays 0, and limit is kept.
        let mut object = vec![0u8; 132];
        write_u16_le(&mut object, 120, 600);
        write_u16_le(&mut object, 118, 7);
        let mut packed = 0xFFFF_FFFF;
        let mut n = 0;
        let r = sub_4b0ea0(
            0,
            &mut object,
            0,
            &mut packed,
            |_, _| (0, Some(99)),
            || {
                n += 1;
                n
            },
        );
        assert_eq!(r, 12);
        assert_eq!(n, 12);
        assert_eq!(read_u16_le(&object, 118), 7);
        assert_eq!(read_u16_le(&object, 120), 600);
        assert_eq!(read_u16_le(&object, 126), 599);
        assert_eq!(read_u16_le(&object, 124), 7);
        assert_eq!(packed, 0xFFFF_FFFF);
    }

    #[test]
    fn sub_493ce0_sets_panel_words_and_runs_only_without_flag_bit0() {
        let mut object = Object493ce0 {
            flags_8: 0,
            word_12: 1,
            word_14: 2,
            word_88: 1,
        };
        let mut panel = Panel493ce0 {
            word_26: 0,
            word_28: 0,
            callback: Some(0xCAFE),
        };
        let log = RefCell::new(Vec::new());
        let r = sub_493ce0(
            0xABC,
            &mut object,
            &mut panel,
            0x1111,
            0x2222,
            || log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
            |a1| {
                assert_eq!(a1, 0xABC);
                log.borrow_mut().push(3);
            },
            || log.borrow_mut().push(4),
            || {
                log.borrow_mut().push(5);
                0x7777
            },
        );
        assert_eq!(r, 0x7777);
        assert_eq!(panel.word_26, 100);
        assert_eq!(panel.word_28, 100);
        assert_eq!(object.word_12, 0x1111);
        assert_eq!(object.word_14, 0x2222);
        assert_eq!(*log.borrow(), [1, 2, 3, 4, 5]);

        // flags bit 0: only panel words written, returns a1.
        let mut object = Object493ce0 {
            flags_8: 1,
            word_12: 1,
            word_14: 2,
            word_88: 1,
        };
        let mut panel = Panel493ce0::default();
        let r = sub_493ce0(
            0xABC,
            &mut object,
            &mut panel,
            0x1111,
            0x2222,
            || panic!(),
            || panic!(),
            |_| panic!(),
            || panic!(),
            || panic!(),
        );
        assert_eq!(r, 0xABC);
        assert_eq!(panel.word_26, 100);
        assert_eq!(panel.word_28, 100);
        assert_eq!(object.word_12, 1);

        // word_88 != 1: words 12/14 are not overwritten.
        let mut object = Object493ce0 {
            flags_8: 0,
            word_12: 1,
            word_14: 2,
            word_88: 0,
        };
        let mut panel = Panel493ce0 {
            word_26: 0,
            word_28: 0,
            callback: None,
        };
        let r = sub_493ce0(
            0xABC,
            &mut object,
            &mut panel,
            0x1111,
            0x2222,
            || {},
            || {},
            |_| panic!("no panel callback"),
            || {},
            || 9,
        );
        assert_eq!(r, 9);
        assert_eq!(object.word_12, 1);
        assert_eq!(object.word_14, 2);
    }

    #[test]
    fn sub_497440_stores_low_handle_and_registers_global() {
        let reg = RefCell::new((0i32, 0, 0, 0, 0));
        let (result, stored) = sub_497440(
            0x1234,
            |this| {
                assert_eq!(this, 0x1234);
                0x1122_3344_5566_7788
            },
            |a, b, c, d, e| {
                *reg.borrow_mut() = (a, b, c, d, e);
                0x4321
            },
        );
        assert_eq!(result, 0x4321);
        assert_eq!(stored, 0x5566_7788);
        assert_eq!(*reg.borrow(), (1, 0x0072_AE00, 1, 1024, 0));
    }

    #[test]
    fn sub_496080_sets_sound_volume_and_optional_flag() {
        let names = RefCell::new(Vec::new());
        let volumes = RefCell::new(Vec::new());
        let mut flags = [0u8, 0x10];
        let r = sub_496080(
            0x55,
            1,
            "Audiob_0",
            |v| volumes.borrow_mut().push(v.to_bits()),
            |a1, name| {
                names.borrow_mut().push((a1, name.to_string()));
                1
            },
            &mut flags,
        );
        assert_eq!(r, 0);
        assert_eq!(*volumes.borrow(), [0.6f32.to_bits()]);
        assert_eq!(*names.borrow(), [(0x55, "Audiob_0".to_string())]);
        assert_eq!(flags, [0, 0x11]);

        let mut flags = [0u8, 0x10];
        sub_496080(0x55, 0, "Audiob_0", |_| {}, |_, _| 1, &mut flags);
        assert_eq!(flags, [0, 0x10]);
    }

    #[test]
    fn sub_4a4e90_copies_terminated_label_from_112_stride_table() {
        let mut table = vec![0u8; 112 * 3];
        let start = 112 * 2;
        table[start..start + 4].copy_from_slice(b"AB\0Z");
        let mut out = vec![0xFFu8; 8];
        let result = sub_4a4e90(true, 2, &table, &mut out, 0xAB);
        assert_eq!(out, [65, 66, 0, 255, 255, 255, 255, 255]);
        assert_eq!(result, 0);

        // Empty label: only the terminator is copied.
        let mut out = vec![0xFFu8; 8];
        let result = sub_4a4e90(true, 0, &table, &mut out, 0);
        assert_eq!(out[0], 0);
        assert_eq!(result, 0);

        // a1 == 0: first byte zeroed, return is the low pointer byte.
        let mut out = vec![0x55u8; 4];
        let result = sub_4a4e90(false, 2, &table, &mut out, 0xAB);
        assert_eq!(out, [0, 0x55, 0x55, 0x55]);
        assert_eq!(result, 0xABu8 as i8);
    }

    // ---- partial functions -------------------------------------------------

    #[test]
    fn sub_4c00b0_family_and_sub_4bfdc0_share_the_indexed_table_read() {
        let table_cd4 = table_with_shifted_word(0, 0x1234);
        let table_cd0 = table_with_shifted_word(0, 0x5678);
        macro_rules! check {
            ($f:ident) => {{
                let log = RefCell::new(Vec::new());
                let r = $f(
                    0,
                    &table_cd4,
                    &table_cd0,
                    || log.borrow_mut().push(0),
                    |v| {
                        log.borrow_mut().push(v);
                        v
                    },
                );
                assert_eq!(r, Some(0x5678));
                assert_eq!(*log.borrow(), [0, 0x1234, 0x5678]);

                log.borrow_mut().clear();
                let r = $f(
                    -1,
                    &table_cd4,
                    &table_cd0,
                    || log.borrow_mut().push(0),
                    |v| {
                        log.borrow_mut().push(v);
                        v
                    },
                );
                assert_eq!(r, None);
                assert!(log.borrow().is_empty());
            }};
        }
        check!(sub_4c00b0);
        check!(sub_4c00f0);
        check!(sub_4c0130);

        // sub_4BFDC0: arithmetic shift vs HIWORD, and the in/out v1 = -1.
        let table = [0x8001_2345u32, 0];
        let log = RefCell::new(Vec::new());
        let r = sub_4bfdc0(
            0,
            &table,
            |v| log.borrow_mut().push(v),
            |hiword, zero, v1| {
                log.borrow_mut().push(hiword);
                log.borrow_mut().push(*v1);
                assert_eq!(zero, 0);
                *v1 = 5;
                0x99
            },
        );
        assert_eq!(r, Some(0x99));
        assert_eq!(*log.borrow(), [-32767, 32769, -1]);
    }

    #[test]
    fn sub_4b34e0_and_sub_49d550_handle_the_undefined_gate_value() {
        let mut gate = 0;
        let called = RefCell::new(Vec::new());
        let r = sub_4b34e0(
            0x1234,
            &mut gate,
            || 77,
            |arg| called.borrow_mut().push(arg),
        );
        assert_eq!(r, 0x1234);
        assert_eq!(gate, 0);
        assert!(called.borrow().is_empty());

        let mut gate = 5;
        let r = sub_4b34e0(
            0x1234,
            &mut gate,
            || 77,
            |arg| called.borrow_mut().push(arg),
        );
        assert_eq!(r, 0x1234);
        assert_eq!(gate, 77);
        assert_eq!(*called.borrow(), [0]);

        let mut gate = 9;
        let mut g584 = 1;
        let mut g580 = 2;
        called.borrow_mut().clear();
        let r = sub_49d550(
            0x777,
            &mut gate,
            &mut g584,
            &mut g580,
            || 88,
            |arg| called.borrow_mut().push(arg),
        );
        assert_eq!(r, 0);
        assert_eq!((g584, g580), (0, 0));
        assert_eq!(gate, 88);
        assert_eq!(*called.borrow(), [0x777]);

        let mut gate = 0;
        let mut g584 = 3;
        let mut g580 = 4;
        called.borrow_mut().clear();
        let r = sub_49d550(
            0x777,
            &mut gate,
            &mut g584,
            &mut g580,
            || 88,
            |arg| called.borrow_mut().push(arg),
        );
        assert_eq!(r, 0);
        assert_eq!((g584, g580), (0, 0));
        assert_eq!(gate, 0);
        assert!(called.borrow().is_empty());
    }

    #[test]
    fn sub_4979c0_returns_none_on_undefined_paths() {
        let log = RefCell::new(Vec::new());
        let mut word = 0i16;
        let mut d40 = 0x55;
        // Outer gate false.
        assert_eq!(
            sub_4979c0(
                1,
                1,
                1,
                &mut word,
                1,
                0,
                &mut d40,
                |_, _| panic!(),
                |_, _| panic!(),
                |_| panic!(),
            ),
            None
        );

        // word_82650C != 0, dword_82651C != 2 -> return sub_4FBF90's value.
        assert_eq!(
            sub_4979c0(
                1,
                2,
                1,
                &mut word,
                1,
                0,
                &mut d40,
                |this, arg| {
                    log.borrow_mut().push((this, arg));
                    0x31
                },
                |_, _| panic!(),
                |_| panic!(),
            ),
            Some(0x31)
        );
        assert_eq!(*log.borrow(), [(1, 33)]);

        // word_82650C != 0, dword_82651C == 2 -> undefined v2 path.
        assert_eq!(
            sub_4979c0(
                1,
                2,
                1,
                &mut word,
                1,
                2,
                &mut d40,
                |_, _| 0x31,
                |_, _| panic!(),
                |_| panic!(),
            ),
            None
        );

        // word_82650C == 0, dword_82651C == 2 -> set word, call 517360(this, 0).
        assert_eq!(
            sub_4979c0(
                0x123,
                2,
                1,
                &mut word,
                0,
                2,
                &mut d40,
                |_, _| panic!(),
                |this, arg| {
                    log.borrow_mut().push((this, arg));
                    0x44
                },
                |_| panic!(),
            ),
            Some(0x44)
        );
        assert_eq!(word, 1);
        assert_eq!(*log.borrow(), [(1, 33), (0x123, 0)]);

        // word_82650C == 0, dword_82651C != 2 -> save/call/restore, return saved.
        log.borrow_mut().clear();
        word = 0;
        assert_eq!(
            sub_4979c0(
                0x123,
                2,
                1,
                &mut word,
                0,
                0,
                &mut d40,
                |_, _| panic!(),
                |_, _| panic!(),
                |slot| {
                    log.borrow_mut().push((0x4FBAE0, 0));
                    *slot = 0x999;
                },
            ),
            Some(0x55)
        );
        assert_eq!(d40, 0x55);
        assert_eq!(*log.borrow(), [(0x4FBAE0, 0)]);
    }

    #[test]
    fn sub_4eca90_only_runs_when_gate_nonzero() {
        let called = RefCell::new(Vec::new());
        let mut gate = 0;
        let r = sub_4eca90(
            &mut gate,
            |arg| {
                called.borrow_mut().push(arg);
                1
            },
            || 77,
        );
        assert_eq!(r, None);
        assert!(called.borrow().is_empty());

        let mut gate = 3;
        let r = sub_4eca90(
            &mut gate,
            |arg| {
                called.borrow_mut().push(arg);
                0x2525
            },
            || 77,
        );
        assert_eq!(r, Some(0x2525));
        assert_eq!(gate, 77);
        assert_eq!(*called.borrow(), [0]);
    }

    #[test]
    fn sub_4c03b0_takes_only_the_unset_mode_gate() {
        let mut state = State4c03b0 {
            dword_741cc8: 1,
            dword_741ccc: 2,
            dword_741cd0_0: 3,
            dword_741d68: 4,
        };
        let log = RefCell::new(Vec::new());
        assert!(!sub_4c03b0(
            -1,
            0,
            &mut state,
            || 0xAA,
            Some(0x55),
            |_, _| log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
        ));
        assert!(log.borrow().is_empty());
        assert!(!sub_4c03b0(
            0,
            1,
            &mut state,
            || 0xAA,
            Some(0x55),
            |_, _| log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
        ));
        assert_eq!(state.dword_741cc8, 1);

        assert!(sub_4c03b0(
            0,
            0,
            &mut state,
            || 0xAA,
            Some(0x55),
            |a, b| log.borrow_mut().push(1000 + a + b as i32),
            || log.borrow_mut().push(2),
        ));
        assert_eq!(state.dword_741cc8, 0xAA);
        assert_eq!(state.dword_741ccc, 0x55);
        assert_eq!(state.dword_741cd0_0, 0x55);
        assert_eq!(state.dword_741d68, 1);
        assert_eq!(*log.borrow(), [1000 + 10 + 0x4C1570, 2]);

        // unknown_v0 == None leaves the dependent stores untouched.
        let mut state = State4c03b0::default();
        assert!(sub_4c03b0(
            0,
            0,
            &mut state,
            || 0xAA,
            None,
            |_, _| {},
            || {},
        ));
        assert_eq!(state.dword_741cc8, 0xAA);
        assert_eq!(state.dword_741ccc, 0);
        assert_eq!(state.dword_741cd0_0, 0);
        assert_eq!(state.dword_741d68, 1);
    }

    #[test]
    fn sub_48df60_applies_flag_masks_and_returns_last_node() {
        let mut nodes = vec![
            UiNode48df60 {
                flags_8: 0xFF,
                field_22: 0,
            };
            7
        ];
        nodes[4].flags_8 = 0x01;
        let log = RefCell::new(Vec::new());
        let r = sub_48df60(
            2,
            0x500,
            &mut nodes,
            |a2, name| {
                assert_eq!(a2, 0x500);
                log.borrow_mut().push(name.to_string());
                Some(log.borrow().len() - 1)
            },
            None::<fn() -> i32>,
        );
        // a1 == 2 skips the MenuTitle lookup: six labels, indices 0..5.
        assert_eq!(r, Some(5));
        assert_eq!(
            *log.borrow(),
            [
                "PresetButton_5",
                "MirrorButton_0",
                "OpponentListButton_8",
                "CopRadarListButton_6",
                "SplitTimeButton_3",
                "DamageListButton_1"
            ]
        );
        assert_eq!(nodes[0].flags_8, 0x7F);
        assert_eq!(nodes[1].flags_8, 0x7F);
        assert_eq!(nodes[2].flags_8, 0x7E);
        assert_eq!(nodes[3].flags_8, 0xFE);
        assert_eq!(nodes[4].flags_8, 0x00);
        assert_eq!(nodes[5].flags_8, 0xFE);

        // a1 != 2 adds the MenuTitle lookup at position 1 and fills field22.
        let mut nodes = vec![
            UiNode48df60 {
                flags_8: 0xFF,
                field_22: 0,
            };
            7
        ];
        let log = RefCell::new(Vec::new());
        let r = sub_48df60(
            1,
            0x500,
            &mut nodes,
            |_, name| {
                log.borrow_mut().push(name.to_string());
                Some(log.borrow().len() - 1)
            },
            Some(|| 0x4242),
        );
        assert_eq!(r, Some(6));
        assert_eq!(log.borrow()[1], "MenuTitle_0");
        assert_eq!(nodes[1].field_22, 0x4242);
        // Without the make source the lookup still happens but field stays 0.
        let mut nodes = vec![UiNode48df60::default(); 2];
        let _ = sub_48df60(
            1,
            0,
            &mut nodes,
            |_, name| if name == "MenuTitle_0" { Some(1) } else { None },
            None::<fn() -> i32>,
        );
        assert_eq!(nodes[1].field_22, 0);
    }
    #[test]
    fn dispatch_tables_choose_slots_and_fallbacks() {
        let slots = [
            DispatchSlot::default(),
            DispatchSlot {
                fn_at_12: Some(0xAAAA),
                fn_at_24: Some(0xBBBB),
            },
        ];

        // sub_4EBE00 uses the +24 slot and passes (entry_address, a2).
        let calls = RefCell::new(Vec::new());
        let r = sub_4ebe00(
            0x10,
            0x77,
            |a1| {
                assert_eq!(a1, 0x10);
                0x5000
            },
            |a1, table| {
                assert_eq!((a1, table), (0x10, 0x5000));
                1
            },
            &slots,
            |entry, arg| {
                calls.borrow_mut().push((entry, arg));
                0x42
            },
        );
        assert_eq!(r, 0x42);
        assert_eq!(*calls.borrow(), [(0x5000 + 28, 0x77)]);
        assert_eq!(
            sub_4ebe00(0x10, 7, |_| 0x5000, |_, _| 0, &slots, |_, _| panic!()),
            0
        );
        assert_eq!(
            sub_4ebe00(0x10, 7, |_| 0x5000, |_, _| -1, &slots, |_, _| panic!()),
            0
        );

        // sub_4EBE80 uses the +12 slot and passes (a3, a2).
        let calls = RefCell::new(Vec::new());
        let r = sub_4ebe80(
            0x10,
            0x22,
            0x33,
            |_| 0x5000,
            |_, _| 1,
            &slots,
            |a, b| {
                calls.borrow_mut().push((a, b));
                0x43
            },
        );
        assert_eq!(r, 0x43);
        assert_eq!(*calls.borrow(), [(0x33, 0x22)]);
        assert_eq!(
            sub_4ebe80(
                0x10,
                0x22,
                0x33,
                |_| 0x5000,
                |_, _| 0,
                &slots,
                |_, _| panic!()
            ),
            0
        );

        // sub_4EBF10: +12 slot present -> invoke(entry).
        let calls = RefCell::new(Vec::new());
        let r = sub_4ebf10(
            0x10,
            1,
            "Other",
            "ExitProgram",
            "Escape",
            |_| 0x5000,
            |_, _| 1,
            &slots,
            |entry| {
                calls.borrow_mut().push(entry);
                0x44
            },
            |a, b| a == b,
        );
        assert_eq!(r, 0x44);
        assert_eq!(*calls.borrow(), [0x5000 + 28]);

        // Slot absent: flag96 -> 5, exit name -> 10, escape name -> 3, else 0.
        assert_eq!(
            sub_4ebf10(
                0x10,
                1,
                "Other",
                "ExitProgram",
                "Escape",
                |_| 0x5000,
                |_, _| 0,
                &slots,
                |_| panic!(),
                |a, b| a == b
            ),
            5
        );
        assert_eq!(
            sub_4ebf10(
                0x10,
                0,
                "ExitProgram",
                "ExitProgram",
                "Escape",
                |_| 0x5000,
                |_, _| 0,
                &slots,
                |_| panic!(),
                |a, b| a == b
            ),
            10
        );
        assert_eq!(
            sub_4ebf10(
                0x10,
                0,
                "Escape",
                "ExitProgram",
                "Escape",
                |_| 0x5000,
                |_, _| 0,
                &slots,
                |_| panic!(),
                |a, b| a == b
            ),
            3
        );
        assert_eq!(
            sub_4ebf10(
                0x10,
                0,
                "Other",
                "ExitProgram",
                "Escape",
                |_| 0x5000,
                |_, _| 0,
                &slots,
                |_| panic!(),
                |a, b| a == b
            ),
            0
        );
        assert_eq!(
            sub_4ebf10(
                0x10,
                0,
                "Escape",
                "ExitProgram",
                "Escape",
                |_| 0x5000,
                |_, _| -1,
                &slots,
                |_| panic!(),
                |a, b| a == b
            ),
            0
        );
    }

    #[test]
    fn snapshot_helpers_copy_76_bytes_and_update_globals() {
        let mut src = [0u8; 76];
        src[0] = 0x5A;
        src[75] = 0xA5;
        let mut dst = [0u8; 76];
        let mut global_7274f4 = 0i32;
        let log = RefCell::new(Vec::new());
        let r = sub_4876d0(
            0x77,
            &src,
            &mut dst,
            0x1234,
            &mut global_7274f4,
            |a1| log.borrow_mut().push((1, a1)),
            || log.borrow_mut().push((2, 0)),
        );
        assert_eq!(r, 3);
        assert_eq!(dst, src);
        assert_eq!(global_7274f4, 0x1234);
        assert_eq!(*log.borrow(), [(1, 0x77), (2, 0)]);

        let mut count = 0i32;
        let mut dst2 = [0u8; 76];
        let r = sub_487a00(
            0x55,
            |this| {
                assert_eq!(this, 0x55);
                5
            },
            &mut count,
            10,
            &src,
            &mut dst2,
        );
        assert_eq!(r, 0);
        assert_eq!(count, 5);
        assert_eq!(dst2, src);

        let r = sub_487a00(0x55, |_| 10, &mut count, 10, &src, &mut dst2);
        assert_eq!(r, 0);
        assert_eq!(count, 0);

        let r = sub_487a00(0x55, |_| 99, &mut count, 10, &src, &mut dst2);
        assert_eq!(r, 0);
        assert_eq!(count, 0);
    }
}
