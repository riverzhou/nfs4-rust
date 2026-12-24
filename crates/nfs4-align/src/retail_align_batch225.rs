//! Retail 4.50 alignment batch 225.
//!
//! The 42 functions below were selected from `docs/data/function_inventory.json`
//! with `status == "untouched"`, `is_lib == false`, `is_thunk == false` and
//! `decompiled_ok == true`.  A global identifier scan of
//! `docs/FUNCTION_ALIGNMENT.md`, `crates/**/*.rs` and the other pending
//! `build/recon/ledger_snippets/*.md` files found no existing use of these
//! names.  The agreed preferred window `0x00480000..0x00500000` had only
//! eleven clean names left, all of them 2.6 KB or larger, so this batch extends
//! into the adjacent window.  The actual EA span of the 42 entries is
//! `0x005104D0..0x0054E720` (the previous batch reached `0x00549D80` and its
//! names are not reused here).
//!
//! Native Win32 calls and un-modelled external callees are represented by
//! closures, call-ed records or explicit plan values.  Constants, structure
//! offsets, masks, call order and return values come from the Hex-Rays output
//! in `re/decompiled/all/`.  Where the decompiler folded a loop variable into
//! `HIDWORD(v0)` (`sub_54DA50`) the 32-bit disassembly was used to recover the
//! real stride and bounds, and the unit test pins that result down.
//!
//! For `sub_54DA50` the disassembly at `0x0054DA82..0x0054DA9A` shows the
//! loop index `edx` starting at 4, incrementing by 4, being passed as the
//! divisor and stored at `0x009E802C + edx`, ending at `0x1000`.  This is
//! equivalent to `table[0] = 0` and `table[k] = sub_5687A0(0, 1, 4*k) + 1`
//! for `k in 1..1024`.  The second argument of `sub_5687A0` is the starting
//! remainder and high word, so that call divides `2^32` by `4*k`; the table
//! entry is therefore `floor(2^30 / k) + 1` (k=1 gives `0x40000001`).
//! Fixed-point constants read from
//! `build/rdc/pairfinal.full.bin` are noted in the tests (`0x829058 = 0`,
//! `0x7C4D44 = 8`).

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// Small state-machine wrappers: the external effects are logged in order.
// ---------------------------------------------------------------------------

/// `sub_515690` (`0x00515690`): when the `sub_517470(a1)` probe is non-zero,
/// call `sub_517360(context, 0)`; then always call
/// `sub_4E4E70(&dword_852758, context)` and return 3.
pub fn sub_515690(check_517470: bool, context: i32, mut on_call: impl FnMut(String)) -> i32 {
    if check_517470 {
        on_call(format!("517360({context},0)"));
    }
    on_call(format!("4e4e70(852758,{context})"));
    3
}

/// `sub_514230` (`0x00514230`): the same probe/cleanup pair as `sub_515690`,
/// followed by `sub_4FBAE0`; always returns 3.  The `sub_4E4E70` address is
/// `&dword_8526B0`.
pub fn sub_514230(check_517470: bool, context: i32, mut on_call: impl FnMut(String)) -> i32 {
    if check_517470 {
        on_call(format!("517360({context},0)"));
    }
    on_call(format!("4e4e70(8526b0,{context})"));
    on_call("4fbae0".to_owned());
    3
}

/// `sub_5150F0` (`0x005150F0`): notify `sub_4E4E70(&dword_8526B8, a2)`, run
/// the optional `sub_517360(context, 0)`, clear `dword_7C4BEC` and
/// `dword_82651C`, and return 3.  `reset_pair` is `[7C4BEC, 82651C]`.
pub fn sub_5150f0(
    notify_arg: i32,
    check_517470: bool,
    context: i32,
    reset_pair: &mut [i32; 2],
    mut on_call: impl FnMut(String),
) -> i32 {
    on_call(format!("4e4e70(8526b8,{notify_arg})"));
    if check_517470 {
        on_call(format!("517360({context},0)"));
    }
    reset_pair[0] = 0;
    reset_pair[1] = 0;
    3
}

/// `sub_53C8A0` (`0x0053C8A0`): stores `*(u32*)(a1 + 4)` in
/// `dword_85356C`; when `sub_517470(2) != 0` registers command `31` with the
/// global and callback `0x0053C590`; returns 1.
pub fn sub_53c8a0(
    value_at_4: i32,
    check_517470_arg2: bool,
    context: i32,
    stored_85356c: &mut i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    *stored_85356c = value_at_4;
    if check_517470_arg2 {
        on_call(format!("517360(31,85356c,{context},53c590)"));
    }
    1
}

/// `sub_53C910` (`0x0053C910`): for a non-null record, clears its first
/// dword and calls `sub_4E4FC0(dword_8AF2D0, a2)`.  If bit 0 of the byte at
/// record offset 75 (`a1 + 40 + 35`) is set, a second
/// `sub_4E4FC0(dword_8AF090, second_context)` follows.  The compiled caller
/// leaves that second context in `ecx`; it is passed explicitly here.  The
/// record is `[u32; 19]` (76 bytes), so the tested byte is the top byte of
/// `record[18]`.  Returns whether the second call was made.
pub fn sub_53c910(
    record: Option<&mut [u32; 19]>,
    first_context: i32,
    second_context: i32,
    dword_8af2d0: i32,
    dword_8af090: i32,
    mut unregister_4e4fc0: impl FnMut(i32, i32),
) -> bool {
    let Some(record) = record else {
        return false;
    };
    record[0] = 0;
    unregister_4e4fc0(dword_8af2d0, first_context);
    let gate = ((record[18] >> 24) as u8) & 1;
    if gate == 0 {
        return false;
    }
    unregister_4e4fc0(dword_8af090, second_context);
    true
}

/// `sub_517DB0` (`0x00517DB0`): if `dword_8535E8` is non-zero close that
/// handle with `(handle, 0, 0)`, clear `dword_853684`, and if the function
/// pointer in `a1 + 84` exists return its `(a1, 0)` result, otherwise return
/// `a1`.
pub fn sub_517db0(
    a1: i32,
    handle_8535e8: i32,
    flag_853684: &mut i32,
    has_callback_84: bool,
    callback_result: i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    if handle_8535e8 != 0 {
        on_call(format!("825e9c({handle_8535e8},0,0)"));
    }
    *flag_853684 = 0;
    if has_callback_84 {
        on_call(format!("callback84({a1},0)"));
        return callback_result;
    }
    a1
}

/// `sub_5180A0` (`0x005180A0`): when `dword_85368C != 0`, call
/// `dword_825FA0()`; only a zero result calls `dword_82604C()`.  Clears
/// `dword_85368C`, then optionally returns the `a1 + 84` callback result or
/// `a1`.
pub fn sub_5180a0(
    a1: i32,
    flag_85368c: &mut i32,
    poll_825fa0: i32,
    has_callback_84: bool,
    callback_result: i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    if *flag_85368c != 0 {
        on_call("825fa0".to_owned());
        if poll_825fa0 == 0 {
            on_call("82604c".to_owned());
        }
        *flag_85368c = 0;
        if has_callback_84 {
            on_call(format!("callback84({a1},0)"));
            return callback_result;
        }
    }
    a1
}

/// `sub_517300` (`0x00517300`): with `dword_8535D4 != 0`, a non-zero
/// `dword_8535D8` returns 0 without invoking the `sub_4E5530` probe
/// (short-circuit).  Otherwise `sub_4E5530(&dword_8535E0) != 0` also returns
/// 0; success runs `sub_4E4E70`, `sub_546760`, optionally `delay`, and returns
/// 1.  A zero `dword_8535D4` returns 1 immediately.
pub fn sub_517300<F>(
    dword_8535d4: i32,
    dword_8535d8: i32,
    dword_8535bc: i32,
    mut probe_4e5530: F,
    mut on_call: impl FnMut(String),
) -> i32
where
    F: FnMut() -> i32,
{
    if dword_8535d4 != 0 {
        if dword_8535d8 != 0 {
            return 0;
        }
        on_call("4e5530(8535e0)".to_owned());
        if probe_4e5530() != 0 {
            return 0;
        }
        on_call("4e4e70(8535e0)".to_owned());
        on_call("546760".to_owned());
        if dword_8535bc != 0 {
            on_call("delay".to_owned());
        }
    }
    1
}

/// `sub_518990` (`0x00518990`): only when `dword_8535E8 != 0` and
/// `dword_853688 != 0`, call `dword_825EDC(handle, *(u32*)(a1 + 4), 0, 0)`;
/// then optionally return the `(a1, a1 + 4)` callback result.  Otherwise
/// return `a1`.
pub fn sub_518990(
    a1: i32,
    value_at_4: i32,
    handle_8535e8: i32,
    flag_853688: bool,
    has_callback_84: bool,
    callback_result: i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    if handle_8535e8 != 0 && flag_853688 {
        on_call(format!("825edc({handle_8535e8},{value_at_4},0,0)"));
        if has_callback_84 {
            on_call(format!("callback84({a1},{})", a1.wrapping_add(4)));
            return callback_result;
        }
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x54DA50: table initialization, with the loop recovered from disassembly.
// ---------------------------------------------------------------------------

/// `sub_5687A0` (`0x005687A0`) as used by `sub_54DA50`: restoring division
/// where the first argument supplies the low word and the second argument is
/// both the starting remainder and the high word.  The numerator is therefore
/// `(high << 32) | low`; the function returns the low 32 bits of the quotient.
/// `divisor` must be non-zero (the only caller passes `4*k`).
pub fn sub_54da50_divisor_quotient(low: u32, high: u32, divisor: u32) -> u32 {
    let mut quotient = 0u32;
    let mut shifted = low;
    let mut remainder = high;
    for _ in 0..32 {
        quotient = quotient.wrapping_mul(2);
        let carried = remainder.wrapping_mul(2).wrapping_add(shifted >> 31);
        shifted = shifted.wrapping_mul(2);
        remainder = carried;
        if remainder >= divisor {
            quotient = quotient.wrapping_add(1);
            remainder -= divisor;
        }
    }
    quotient
}

/// `sub_54DA50` (`0x0054DA50`): guarded by `dword_5C4314 == 0`.  Clears the
/// first table entry, fills the remaining 1023 entries with
/// `sub_5687A0(0, 1, 4*k) + 1` for `k = 1..1024` and sets `dword_5C4314` to
/// 1.  Returns whether initialization ran.  `on_divisor` observes the
/// sequence `4, 8, ..., 4092`.
pub fn sub_54da50(
    guard_5c4314: &mut i32,
    table_9e8030: &mut [i32; 1024],
    mut on_divisor: impl FnMut(u32),
) -> bool {
    if *guard_5c4314 != 0 {
        return false;
    }
    table_9e8030[0] = 0;
    for (k, slot) in table_9e8030.iter_mut().enumerate().skip(1) {
        let divisor = (k as u32) * 4;
        on_divisor(divisor);
        *slot = sub_54da50_divisor_quotient(0, 1, divisor) as i32 + 1;
    }
    *guard_5c4314 = 1;
    true
}

// ---------------------------------------------------------------------------
// Tables, record layouts and small arithmetic dispatchers.
// ---------------------------------------------------------------------------

/// Fixed record stride of the `aHaybale` table used by `sub_522670`.
pub const SUB_522670_ROW_STRIDE: i32 = 28;

/// `sub_522670` (`0x00522670`): indexes the row at byte offset
/// `28 * a1`, asks `sub_4FC9D0(3)` for the prefix, formats the file name as
/// `prefix + row + ".fce"` and hands it to `sub_548540`.  The row accessor
/// receives the byte offset and returns the NUL-terminated row text.
pub fn sub_522670(
    a1: i32,
    prefix_4fc9d0: &str,
    row_at_byte_offset: impl FnOnce(i32) -> Option<&'static str>,
    mut on_call: impl FnMut(String),
) -> Option<String> {
    let offset = SUB_522670_ROW_STRIDE.checked_mul(a1)?;
    let row = row_at_byte_offset(offset)?;
    on_call("4fc9d0(3)".to_owned());
    let filename = format!("{prefix_4fc9d0}{row}.fce");
    on_call(format!("548540({filename})"));
    Some(filename)
}

/// `sub_5240A0` (`0x005240A0`): looks up
/// `dword_661A88[(u8)a2[1]] + 540` and passes it to
/// `sub_548660(a1, ...)`; when `word_82650C != 0` it also calls
/// `sub_4FB400(0, a2, ..., 0xB2)`.  Returns the observed constant `0xB2`
/// when the second call is planned.
pub fn sub_5240a0(
    a1: i32,
    a2_ptr: i32,
    byte_at_a2_1: u8,
    table_661a88: &[i32],
    word_82650c: bool,
    mut on_call: impl FnMut(String),
) -> Option<i32> {
    let base = *table_661a88.get(usize::from(byte_at_a2_1))?;
    on_call(format!("548660({a1},{})", base.wrapping_add(540)));
    if word_82650c {
        on_call(format!("4fb400(0,{a2_ptr},*,b2)"));
        Some(0xB2)
    } else {
        None
    }
}

/// `sub_54E720` (`0x0054E720`): window-procedure branch that forwards
/// `(0, HIWORD(wparam))` to `sub_55CAA0` only when `a1 != 0` and the window
/// matches `hWnd`; always returns 0.
pub fn sub_54e720(
    a1: i32,
    window_matches_hwnd: bool,
    wparam: u32,
    mut on_command: impl FnMut(u8, u16),
) -> i32 {
    if a1 != 0 && window_matches_hwnd {
        on_command(0, (wparam >> 16) as u16);
    }
    0
}

/// `sub_54E6C0` (`0x0054E6C0`): the same window-procedure branch as
/// `sub_54E720` but with command byte 1.
pub fn sub_54e6c0(
    a1: i32,
    window_matches_hwnd: bool,
    wparam: u32,
    mut on_command: impl FnMut(u8, u16),
) -> i32 {
    if a1 != 0 && window_matches_hwnd {
        on_command(1, (wparam >> 16) as u16);
    }
    0
}

/// `sub_510D30` (`0x00510D30`): dispatches on `dword_8287C8`:
/// non-zero calls `sub_46C970(a1, pair[0], pair[1])`, zero calls
/// `sub_522FF0(pair[0], pair[1], a3)`.  Afterwards the 64-bit global
/// `qword_829058` is copied over the pair and the dispatcher's result is
/// returned.  The pair is little-endian `[low, high]`.
pub fn sub_510d30(
    a1: i32,
    a3: f32,
    pair: &mut [i32; 2],
    dword_8287c8: i32,
    qword_829058: u64,
    mut dispatch: impl FnMut(bool, i32, i32, i32, f32) -> i32,
) -> i32 {
    let result = dispatch(dword_8287c8 != 0, a1, pair[0], pair[1], a3);
    pair[0] = qword_829058 as u32 as i32;
    pair[1] = (qword_829058 >> 32) as u32 as i32;
    result
}

/// `sub_51C4F0` (`0x0051C4F0`): sets `dword_853B28` to
/// `dword_6813B4 + 16` when `dword_7C4BEC < 2`, otherwise `+ 32`; runs
/// `sub_534510`, `sub_42E360`, `sub_4C00B0`, `sub_4DF6E0` and finally
/// `sub_49EA00(27)`.  Returns
/// `(return, dword_853B28, dword_5BF26C, dword_853B24)`; the two middle
/// stores both come from the `sub_42E360` result.
pub fn sub_51c4f0(
    mode_7c4bec: i32,
    base_6813b4: i32,
    sub_42e360: impl FnOnce() -> i32,
    sub_49ea00: impl FnOnce(i32) -> i32,
    mut on_call: impl FnMut(String),
) -> (i32, i32, i32, i32) {
    on_call("534510".to_owned());
    let extra = if mode_7c4bec < 2 { 16 } else { 32 };
    let ptr_853b28 = base_6813b4.wrapping_add(extra);
    on_call("42e360".to_owned());
    let shared = sub_42e360();
    on_call("4c00b0".to_owned());
    on_call("4df6e0".to_owned());
    on_call("49ea00(27)".to_owned());
    let result = sub_49ea00(27);
    (result, ptr_853b28, shared, shared)
}

/// `sub_544FC0` (`0x00544FC0`): with `dword_8C1984 != 2`, returns
/// `sub_544AF0(input)`.  With `dword_8C1984 == 2`, runs
/// `sub_54CA10`, `sub_555C10(dword_8C197C, dword_8C1980)` and returns
/// `sub_54CA30()`.
pub fn sub_544fc0(
    state_8c1984: i32,
    input: i32,
    g_8c197c: i32,
    g_8c1980: i32,
    sub_544af0: impl FnOnce(i32) -> i32,
    sub_54ca30: impl FnOnce() -> i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    let mut result = input;
    if state_8c1984 != 2 {
        on_call(format!("544af0({input})"));
        result = sub_544af0(input);
    }
    if state_8c1984 == 2 {
        on_call("54ca10".to_owned());
        on_call(format!("555c10({g_8c197c},{g_8c1980})"));
        on_call("54ca30".to_owned());
        return sub_54ca30();
    }
    result
}

/// Values recorded by `sub_545319`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub545319Stamp {
    /// `eax` returned to the caller (the low 32 bits of the TSC).
    pub returned: u32,
    /// `unk_9E6B18 = HIDWORD(v0)`.
    pub stored_9e6b18: u32,
    /// `unk_9E6B1C = v0` (the low 32 bits).
    pub stored_9e6b1c: u32,
}

/// `sub_545319` (`0x00545319`): when `dword_5C38B4 != 0`, calls
/// `sub_5452C1`, increments `dword_5C38B8`, reads `rdtsc` and stores its high
/// half at `0x009E6B18` and low half at `0x009E6B1C` (note the reversed
/// dword order relative to the 64-bit value).  Returns the low dword plus
/// both stored values.
pub fn sub_545319(
    dword_5c38b4: i32,
    counter_5c38b8: &mut i32,
    rdtsc: impl FnOnce() -> u64,
    mut on_call: impl FnMut(&'static str),
) -> Option<Sub545319Stamp> {
    if dword_5c38b4 == 0 {
        return None;
    }
    on_call("5452c1");
    *counter_5c38b8 = counter_5c38b8.wrapping_add(1);
    let stamp = rdtsc();
    let low = stamp as u32;
    Some(Sub545319Stamp {
        returned: low,
        stored_9e6b18: (stamp >> 32) as u32,
        stored_9e6b1c: low,
    })
}

/// `sub_5162C0` (`0x005162C0`): calls `sub_517070()` once, then checks three
/// `sub_517470` probes with short-circuit `||`.  Any zero dispatches
/// `sub_516340()` and returns its result.  When all three pass, a mismatch
/// between `dword_85282C` and `dword_7C4CE4` calls `sub_516B90()`, and the
/// function returns 0.  The second and third probe arguments are lost in the
/// Hex-Rays output; they are explicit inputs here.
pub fn sub_5162c0(
    lookup_results: [bool; 3],
    lookup_args: [i32; 3],
    dword_85282c: i32,
    dword_7c4ce4: i32,
    sub_516340: impl FnOnce() -> i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    on_call("517070".to_owned());
    for (index, &lookup_arg) in lookup_args.iter().enumerate() {
        on_call(format!("517470({lookup_arg})"));
        if !lookup_results[index] {
            on_call("516340".to_owned());
            return sub_516340();
        }
    }
    if dword_85282c != dword_7c4ce4 {
        on_call("516b90".to_owned());
    }
    0
}

/// `sub_5182C0` (`0x005182C0`): when `dword_853690 != 0`, attempts
/// `dword_825FC0()`; on zero falls back to `dword_826050()`, and when that is
/// also zero calls `dword_826054()`.  Clears `dword_853690` and optionally
/// returns the `(a1, 0)` callback result; otherwise returns `a1`.
pub fn sub_5182c0(
    a1: i32,
    flag_853690: &mut i32,
    poll1_825fc0: i32,
    poll2_826050: i32,
    has_callback_84: bool,
    callback_result: i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    if *flag_853690 != 0 {
        on_call("825fc0".to_owned());
        let mut status = poll1_825fc0;
        if status == 0 {
            on_call("826050".to_owned());
            status = poll2_826050;
        }
        if status == 0 {
            on_call("826054".to_owned());
        }
        *flag_853690 = 0;
        if has_callback_84 {
            on_call(format!("callback84({a1},0)"));
            return callback_result;
        }
    }
    a1
}

/// `sub_512D00` (`0x00512D00`): when `a1` equals
/// `dword_661A88[dword_7C4D24]` and `dword_7C4BE4 == 0`, calls
/// `sub_4C6850(a1)`.  An unsigned `dword_8290A0 > 1` returns
/// `sub_511FA0(*(u32*)(a1 + 492))`; otherwise calls `sub_512D70()` and
/// returns `sub_5133E0()`.
pub fn sub_512d00(
    a1: i32,
    table_661a88: &[i32],
    index_7c4d24: i32,
    dword_7c4be4: i32,
    dword_8290a0: u32,
    field_at_492: i32,
    branch_511fa0: impl FnOnce(i32) -> i32,
    last_5133e0: impl FnOnce() -> i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    let table_match = usize::try_from(index_7c4d24)
        .ok()
        .and_then(|index| table_661a88.get(index))
        .is_some_and(|&entry| entry == a1);
    if table_match && dword_7c4be4 == 0 {
        on_call(format!("4c6850({a1})"));
    }
    if dword_8290a0 > 1 {
        on_call(format!("511fa0({field_at_492})"));
        return branch_511fa0(field_at_492);
    }
    on_call("512d70".to_owned());
    on_call("5133e0".to_owned());
    last_5133e0()
}

/// `sub_523E20` (`0x00523E20`): one-shot guarded 10-byte record:
/// byte 0 is `0x10`, byte 1 is `a1`, bytes 2..6 are the dword at the object's
/// `+544` field, bytes 6..10 the dword at `+560`.  The object base is
/// `dword_661A88[a1]` (see [`sub_523e20_base`]).  Sends the record through
/// `sub_4FB400(0, record, 1, 0xA)` once and returns whether this was the
/// first call.
pub fn sub_523e20(
    a1: u8,
    guard_87e3b8: &mut i32,
    field_at_object_plus_544: i32,
    field_at_object_plus_560: i32,
    mut on_send: impl FnMut(&[u8; 10]),
) -> bool {
    if *guard_87e3b8 != 0 {
        return false;
    }
    *guard_87e3b8 = 1;
    let mut record = [0u8; 10];
    record[0] = 16;
    record[1] = a1;
    record[2..6].copy_from_slice(&field_at_object_plus_544.to_le_bytes());
    record[6..10].copy_from_slice(&field_at_object_plus_560.to_le_bytes());
    on_send(&record);
    true
}

/// `dword_661A88[a1]` object-base lookup used by `sub_523E20`.
pub fn sub_523e20_base(table_661a88: &[i32], a1: u8) -> Option<i32> {
    table_661a88.get(usize::from(a1)).copied()
}

/// `sub_517B30` (`0x00517B30`): calls `dword_825E98(handle, 0, 0)` (the
/// decompiler's memset is only reached when that call returns zero), clears
/// `dword_8535E4` and `dword_853680[0]`, and optionally returns the
/// `(a1, 0)` callback result.
pub fn sub_517b30(
    a1: i32,
    handle_8535e4: &mut i32,
    flag_853680: &mut i32,
    close_result_825e98: i32,
    has_callback_84: bool,
    callback_result: i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    on_call(format!("825e98({},0,0)", *handle_8535e4));
    if close_result_825e98 == 0 {
        on_call("memset".to_owned());
    }
    *handle_8535e4 = 0;
    *flag_853680 = 0;
    if has_callback_84 {
        on_call(format!("callback84({a1},0)"));
        return callback_result;
    }
    a1
}

/// `sub_5237A0` (`0x005237A0`): with `a1 != 0`, a non-zero `dword_8287C8`
/// calls `sub_510AB0(&[0, 0, a1, a2], state[0], state[1], a1, a2)` and writes
/// the updated first two words back into `[dword_8702AC, dword_8702B0]`;
/// otherwise it returns `sub_523090(a1, a3)`.  A null `a1` returns `a1`
/// immediately.
pub fn sub_5237a0(
    a1: i32,
    a2: i32,
    a3: f32,
    dword_8287c8: i32,
    state_8702ac_8702b0: &mut [i32; 2],
    mut call_510ab0: impl FnMut(&[i32; 4], [i32; 2]) -> (i32, [i32; 2]),
    call_523090: impl FnOnce(i32, f32) -> i32,
) -> i32 {
    if a1 == 0 {
        return a1;
    }
    if dword_8287c8 != 0 {
        let args = [0, 0, a1, a2];
        let (result, new_state) = call_510ab0(&args, *state_8702ac_8702b0);
        *state_8702ac_8702b0 = new_state;
        result
    } else {
        call_523090(a1, a3)
    }
}

/// `sub_53C590` (`0x0053C590`): selects the callback passed to
/// `sub_4E5110(&unk_8AF1B0, a2, callback)`: `a1 == 0` registers
/// `0x0053C560` then `0x0053C500`; `a1 == -11` registers only `0x0053C560`;
/// any other value returns `a2` without a call.
pub fn sub_53c590(a1: i32, a2: i32, mut register_4e5110: impl FnMut(i32, i32, u32) -> i32) -> i32 {
    if a1 == 0 {
        let _ = register_4e5110(0x008A_F1B0, a2, 0x0053_C560);
        return register_4e5110(0x008A_F1B0, a2, 0x0053_C500);
    }
    if a1 == -11 {
        return register_4e5110(0x008A_F1B0, a2, 0x0053_C560);
    }
    a2
}

/// `sub_514F50` (`0x00514F50`): if `sub_517470(a1) == 0` returns
/// `sub_5150F0()`.  Otherwise checks `sub_4E5560(&dword_8526B8)`: a zero
/// result is returned unchanged, a non-zero result creates the entry via
/// `sub_47EE80` and sets or clears bit 0 of its byte at `+8` depending on
/// `sub_4E5530(&dword_8526B8)`, then returns 0.
pub fn sub_514f50(
    present_517470: bool,
    fallback_5150f0: impl FnOnce() -> i32,
    result_4e5560: i32,
    flag_4e5530: bool,
    entry_byte_at_8: &mut u8,
    mut on_call: impl FnMut(String),
) -> i32 {
    if !present_517470 {
        on_call("5150f0".to_owned());
        return fallback_5150f0();
    }
    on_call("4e5560(8526b8)".to_owned());
    if result_4e5560 == 0 {
        return 0;
    }
    on_call("47ee80(...,aJoin_2)".to_owned());
    on_call(format!("4e5530({flag_4e5530})"));
    if flag_4e5530 {
        *entry_byte_at_8 &= !1;
    } else {
        *entry_byte_at_8 |= 1;
    }
    0
}

/// `sub_5155E0` (`0x005155E0`): the `dword_852758` / `aJoin_4` sibling of
/// `sub_514F50`; returns `sub_515690()` when either `sub_517470` probe is
/// zero (the second probe is skipped when the first is zero, as in the `||`
/// expression).
pub fn sub_5155e0(
    first_probe_present: bool,
    second_probe_present: bool,
    fallback_515690: impl FnOnce() -> i32,
    result_4e5560: i32,
    flag_4e5530: bool,
    entry_byte_at_8: &mut u8,
    mut on_call: impl FnMut(String),
) -> i32 {
    if !first_probe_present || !second_probe_present {
        on_call("515690".to_owned());
        return fallback_515690();
    }
    on_call("4e5560(852758)".to_owned());
    if result_4e5560 == 0 {
        return 0;
    }
    on_call("47ee80(...,aJoin_4)".to_owned());
    on_call(format!("4e5530({flag_4e5530})"));
    if flag_4e5530 {
        *entry_byte_at_8 &= !1;
    } else {
        *entry_byte_at_8 |= 1;
    }
    0
}

/// `sub_54DAC0` (`0x0054DAC0`): lazily creates `dword_5C4350` with
/// `sub_555490()`, brackets the `bsearch_` lookup with critical-section
/// enter/leave, and returns the dword at record `+4`, or 0 when not found.
/// The lookup key and the comparator are not recovered by Hex-Rays; `bsearch`
/// takes the key and returns that dword.
pub fn sub_54dac0(
    key: i32,
    critical_section_5c4350: &mut i32,
    init_555490: impl FnOnce() -> i32,
    bsearch: impl FnOnce(i32) -> Option<i32>,
    mut on_call: impl FnMut(&'static str),
) -> i32 {
    if *critical_section_5c4350 == 0 {
        on_call("555490");
        *critical_section_5c4350 = init_555490();
    }
    on_call("enter");
    let found = bsearch(key);
    on_call("leave");
    found.unwrap_or(0)
}

/// `sub_5484B0` (`0x005484B0`): when `byte_9EF370 != 0`, calls
/// `sub_548440(a1, a2)`; a non-negative status looks up
/// `dword_9F0038[3 * a1]` and addresses `v6 = v5 + 4 * a2`.  If the kind byte
/// at `v5 + 4` is 4 it writes the `sub_548660` result to `v6 + 20`, otherwise
/// to `v6 + 12`, and returns 0.  A negative status is returned unchanged.
/// `record` is the `v5` record as dwords, so the writes are `record[a2 + 5]`
/// or `record[a2 + 3]` and the kind byte is the low byte of `record[1]`.
pub fn sub_5484b0(
    enabled_9ef370: bool,
    a1: usize,
    a2: usize,
    table_9f0038: &[i32],
    status_548440: i32,
    record: &mut [u32],
    mut get_548660: impl FnMut() -> i32,
) -> i32 {
    if !enabled_9ef370 {
        return -10;
    }
    if status_548440 < 0 {
        return status_548440;
    }
    if table_9f0038.get(3 * a1).is_none() {
        return status_548440;
    }
    let kind_byte = record.get(1).copied().unwrap_or(0) as u8;
    let value = get_548660() as u32;
    let target = if kind_byte == 4 { a2 + 5 } else { a2 + 3 };
    if let Some(slot) = record.get_mut(target) {
        *slot = value;
    }
    0
}

/// `sub_517F70` (`0x00517F70`): when `dword_853688 != 0` calls
/// `dword_825F78()` and clears it; a non-zero `dword_8535E8` is closed with
/// `(handle, 0, 0)`; clears `dword_853684`; optionally returns the
/// `(a1, 0)` callback result.
pub fn sub_517f70(
    a1: i32,
    flag_853688: &mut i32,
    handle_8535e8: i32,
    flag_853684: &mut i32,
    has_callback_84: bool,
    callback_result: i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    if *flag_853688 != 0 {
        on_call("825f78".to_owned());
        *flag_853688 = 0;
    }
    if handle_8535e8 != 0 {
        on_call(format!("825e9c({handle_8535e8},0,0)"));
    }
    *flag_853684 = 0;
    if has_callback_84 {
        on_call(format!("callback84({a1},0)"));
        return callback_result;
    }
    a1
}

/// `sub_5189F0` (`0x005189F0`): clears the output buffer, then with
/// `dword_853688 != 0` calls `dword_825F80(*(u32*)(a1 + 4), scratch)`,
/// stores `*(u32*)(a1 + 4)` in `scratch[0]`, and optionally returns the
/// callback result for that value.  `None` is returned when no callback was
/// invoked; the decompiler leaves the other return value in the memset
/// result.
pub fn sub_5189f0(
    value_at_4: i32,
    enabled_853688: bool,
    buffer: &mut [i32],
    mut lookup_825f80: impl FnMut(i32) -> i32,
    callback_84: Option<impl FnOnce(i32) -> i32>,
) -> Option<i32> {
    buffer.fill(0);
    if enabled_853688 {
        let _lookup_result = lookup_825f80(value_at_4);
        if let Some(first) = buffer.first_mut() {
            *first = value_at_4;
        }
        if let Some(callback) = callback_84 {
            return Some(callback(value_at_4));
        }
    }
    None
}

/// One external operation planned by `sub_515310`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub515310Call {
    Unregister,
    Publish { record_ptr: i32, a3: u32 },
    Register { record_ptr: i32 },
}

/// `sub_515310` (`0x00515310`): if `*a2 != 0` first runs `sub_4EC880(0)` and
/// `sub_4E4F10(&dword_8526B8, ...)`.  Then `a3 == 0` unregisters,
/// `a3 == 1` publishes `a2 + 10` dwords (40 bytes) with count `a3`,
/// `a3 == 2` registers it with a null callback, and any other `a3` returns
/// the computed record pointer unchanged.
pub fn sub_515310(
    a2_ptr: i32,
    first_dword: i32,
    a3: u32,
    mut dispatch: impl FnMut(Sub515310Call) -> i32,
    mut on_call: impl FnMut(&'static str),
) -> i32 {
    if first_dword != 0 {
        on_call("4ec880(0)");
        on_call("4e4f10(8526b8)");
    }
    if a3 == 0 {
        on_call("4e4fc0(8526b8,0)");
        return dispatch(Sub515310Call::Unregister);
    }
    let record_ptr = a2_ptr.wrapping_add(40);
    if a3 <= 1 {
        on_call("4e52a0(8526b8)");
        dispatch(Sub515310Call::Publish { record_ptr, a3 })
    } else if a3 == 2 {
        on_call("4e5110(8526b8)");
        dispatch(Sub515310Call::Register { record_ptr })
    } else {
        record_ptr
    }
}

/// `sub_517FE0` (`0x00517FE0`): probes `dword_825F90(a1 + 4, &unk_59EA05)`;
/// result `-5` is normalized to 0, and a zero result is replaced by
/// `dword_825FAC()`.  Optionally returns the `(a1, 0)` callback result;
/// finally sets `dword_85368C = (normalized result == 0)`.
pub fn sub_517fe0(
    a1: i32,
    open_result_825f90: i32,
    other_result_825fac: i32,
    has_callback_84: bool,
    callback_result: i32,
    flag_85368c: &mut i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    on_call(format!("825f90({},59ea05)", a1.wrapping_add(4)));
    let mut status = open_result_825f90;
    if status == -5 {
        status = 0;
    }
    if status == 0 {
        on_call("825fac".to_owned());
        status = other_result_825fac;
    }
    let result = if has_callback_84 {
        on_call(format!("callback84({a1},0)"));
        callback_result
    } else {
        a1
    };
    *flag_85368c = i32::from(status == 0);
    result
}

/// `sub_514AC0` (`0x00514AC0`): runs `sub_4E5350(&dword_8526B0, key, 0,
/// scratch)`.  On a non-zero result: `a1 != 0` clears the flag byte, while
/// `a1 == 0` copies 0x40 bytes of payload and sets the flag byte to 1; then
/// returns `sub_4E5110(&dword_8526B0, key, 0)`.  A zero lookup result is
/// returned unchanged.
pub fn sub_514ac0(
    a1_nonzero: bool,
    a2: i32,
    payload_64: &[u8; 64],
    lookup_result: i32,
    flag_byte: &mut u8,
    payload_out: &mut [u8; 64],
    mut call_4e5110: impl FnMut(i32) -> i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    on_call(format!("4e5350(8526b0,{a2})"));
    if lookup_result == 0 {
        return 0;
    }
    if a1_nonzero {
        *flag_byte = 0;
    } else {
        *payload_out = *payload_64;
        *flag_byte = 1;
    }
    on_call(format!("4e5110(8526b0,{a2})"));
    call_4e5110(a2)
}

/// `sub_5179C0` (`0x005179C0`): probes `sub_4FADB0(1)`, `(3)`, `(0)`, each
/// preceded by `sub_54A790()`; a zero returns 0 and stops the chain.  When
/// all three pass, `sub_54A790()` precedes `sub_4FADB0(2)`, its non-zero
/// result is stored in `dword_8535DC`, another `sub_54A790()` follows and
/// the function returns 1.
pub fn sub_5179c0(
    probes_in_call_order: [bool; 4],
    flag_8535dc: &mut i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    for (index, probe) in [1i32, 3, 0].into_iter().enumerate() {
        on_call("54a790".to_owned());
        on_call(format!("4fadb0({probe})"));
        if !probes_in_call_order[index] {
            return 0;
        }
    }
    on_call("54a790".to_owned());
    on_call("4fadb0(2)".to_owned());
    *flag_8535dc = i32::from(probes_in_call_order[3]);
    on_call("54a790".to_owned());
    1
}

/// `sub_518330` (`0x00518330`): clears the destination, copies 0x28 (40)
/// bytes from `a1 + 44` into the stack buffer, calls
/// `dword_825FB8(&unk_85365D, buffer)`, and optionally returns the `a1 + 84`
/// callback result; otherwise returns `a1`.
pub fn sub_518330(
    a1: i32,
    source_40: &[u8; 40],
    mut lookup_825fb8: impl FnMut(&[u8; 40]) -> i32,
    has_callback_84: bool,
    callback_result: i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    let local = *source_40;
    on_call("825fb8(85365d)".to_owned());
    let _lookup_result = lookup_825fb8(&local);
    if has_callback_84 {
        on_call(format!("callback84({a1})"));
        return callback_result;
    }
    a1
}

/// Capacity of the slot array managed by `sub_51B4B0`.
pub const SUB_51B4B0_MAX_COUNT: u32 = 15;
/// Byte stride of each null-terminated name slot in `sub_51B4B0`.
pub const SUB_51B4B0_SLOT_SIZE: usize = 30;

/// State laid out as in `sub_51B4B0`: a `u32` count followed by 15 slots of
/// 30 bytes (offset `4 + 30 * count` in the original record).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub51b4b0State {
    pub count: u32,
    pub slots: [[u8; SUB_51B4B0_SLOT_SIZE]; 15],
    pub overflowed: bool,
}

impl Sub51b4b0State {
    /// Empty slot table.
    pub fn new() -> Self {
        Self {
            count: 0,
            slots: [[0u8; SUB_51B4B0_SLOT_SIZE]; 15],
            overflowed: false,
        }
    }
}

impl Default for Sub51b4b0State {
    fn default() -> Self {
        Self::new()
    }
}

/// Outcome of the guarded producer loop in `sub_51B4B0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub51b4b0Outcome {
    NullState,
    ProducerExhausted,
    CountFull,
}

/// `sub_51B4B0` (`0x0051B4B0`): for a non-null state, calls
/// `sub_547C8C(a2, 456)` then repeatedly probes `sub_55F400()` until it
/// returns null or `count >= 15`.  Each returned string is copied with a NUL
/// terminator into a 30-byte slot at offset `4 + 30 * count` and increments
/// the count.  The original two-byte copy is unbounded for overlong strings;
/// this safe port copies at most 29 bytes plus NUL and records
/// `overflowed = true` (the only intentional divergence).
pub fn sub_51b4b0(
    state: Option<&mut Sub51b4b0State>,
    mut producer_55f400: impl FnMut() -> Option<&'static [u8]>,
    mut on_call: impl FnMut(&'static str),
) -> Sub51b4b0Outcome {
    let Some(state) = state else {
        return Sub51b4b0Outcome::NullState;
    };
    on_call("547c8c(456)");
    loop {
        if state.count >= SUB_51B4B0_MAX_COUNT {
            return Sub51b4b0Outcome::CountFull;
        }
        on_call("55f400");
        let Some(source) = producer_55f400() else {
            return Sub51b4b0Outcome::ProducerExhausted;
        };
        let index = state.count as usize;
        if copy_c_string(&mut state.slots[index], source) {
            state.overflowed = true;
        }
        state.count += 1;
    }
}

fn copy_c_string(destination: &mut [u8; SUB_51B4B0_SLOT_SIZE], source: &[u8]) -> bool {
    let mut written = 0usize;
    let mut truncated = false;
    for &byte in source {
        if byte == 0 {
            break;
        }
        if written >= destination.len() - 1 {
            truncated = true;
            break;
        }
        destination[written] = byte;
        written += 1;
    }
    destination[written] = 0;
    truncated
}

/// `sub_518240` (`0x00518240`): copies the name at `a1 + 4` (the
/// `strncpy_` destination), clears `byte_85367C`, calls
/// `dword_825FA4(name, a1 + 36)`, optionally returns the `(a1, 0)` callback
/// result, and sets `dword_853690 = (probe result == 0)`.  Returns the final
/// result together with the copied NUL-terminated name bytes.
pub fn sub_518240(
    a1: i32,
    name: &str,
    other: &str,
    mut probe_825fa4: impl FnMut(&str, &str) -> i32,
    reset_byte_85367c: &mut u8,
    has_callback_84: bool,
    callback_result: i32,
    flag_853690: &mut i32,
) -> (i32, Vec<u8>) {
    let mut copied = Vec::with_capacity(name.len() + 1);
    copied.extend_from_slice(name.as_bytes());
    copied.push(0);
    *reset_byte_85367c = 0;
    let probe = probe_825fa4(name, other);
    let result = if has_callback_84 { callback_result } else { a1 };
    *flag_853690 = i32::from(probe == 0);
    (result, copied)
}

/// `sub_517AA0` (`0x00517AA0`): calls
/// `dword_825E94(a1 + 4, a1 + 36, ..., scratch, 0, 0)`, optionally returns
/// the `(a1, 0)` callback result, and on a zero call result stores
/// `scratch[0]` in `dword_8535E4`, sets `dword_853680[0] = 1` and returns
/// `scratch[0]`.  Otherwise the callback result (or `a1`) is returned.
pub fn sub_517aa0(
    a1: i32,
    call_result_825e94: i32,
    output_first: i32,
    has_callback_84: bool,
    callback_result: i32,
    handle_8535e4: &mut i32,
    flag_853680: &mut i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    on_call(format!(
        "825e94({},{})",
        a1.wrapping_add(4),
        a1.wrapping_add(36)
    ));
    let mut result = a1;
    if has_callback_84 {
        on_call(format!("callback84({a1},0)"));
        result = callback_result;
    }
    if call_result_825e94 == 0 {
        *handle_8535e4 = output_first;
        *flag_853680 = 1;
        return output_first;
    }
    result
}

/// `sub_522910` (`0x00522910`): zeroes ten dwords at `dword_86FA60` and
/// `dword_86FA88`, clears 9560 bytes via `sub_547C8C(this, 9560)`, then when
/// `dword_7C4BF4 == 3` calls `sub_522780(0, 6)` for values 10 or 14 of
/// `dword_7C4CE4` (the unsigned range test simplifies to that equality set)
/// and `sub_522780(1, 6)` otherwise.  Returns whether that branch ran.
pub fn sub_522910(
    mode_7c4bf4: i32,
    value_7c4ce4: i32,
    ten_dwords_86fa60: &mut [i32; 10],
    dword_86fa88: &mut i32,
    mut on_call: impl FnMut(String),
) -> bool {
    ten_dwords_86fa60.fill(0);
    *dword_86fa88 = 0;
    on_call("547c8c(9560)".to_owned());
    if mode_7c4bf4 == 3 {
        let choice = if value_7c4ce4 == 10 || value_7c4ce4 == 14 {
            0
        } else {
            1
        };
        on_call(format!("522780({choice},6)"));
        return true;
    }
    false
}

/// `sub_5104D0` (`0x005104D0`): with `a1 == -36`, first calls
/// `sub_514AC0()`, loads the dword at `a2 + 68` into `dword_85356C` and
/// returns `sub_517360(..., &dword_85356C)`.  With `a1 == 0`, calls
/// `sub_510570()` and then `sub_514AC0()`; any other `a1` also falls through
/// to `sub_514AC0()`.  The unknown leading memset is recorded as a call.
pub fn sub_5104d0(
    a1: i32,
    record_at_a2: &[u8; 72],
    stored_85356c: &mut i32,
    register_result: i32,
    mut call_514ac0: impl FnMut() -> i32,
    mut on_call: impl FnMut(String),
) -> i32 {
    on_call("memset_unknown".to_owned());
    if a1 == 0 {
        on_call("510570".to_owned());
    } else if a1 == -36 {
        on_call("514ac0".to_owned());
        let value = i32::from_le_bytes([
            record_at_a2[68],
            record_at_a2[69],
            record_at_a2[70],
            record_at_a2[71],
        ]);
        *stored_85356c = value;
        on_call(format!("517360(85356c,{value})"));
        return register_result;
    }
    on_call("514ac0".to_owned());
    call_514ac0()
}

/// `sub_523A80` (`0x00523A80`): zeroes `dword_87EE3C` and `dword_87EE40`,
/// then calls `sub_547C8C(this, 140)` `dword_7C4D44` times (the pairfinal
/// snapshot has `0x7C4D44 = 8`).  Afterwards it enters the critical section,
/// calls `sub_547C8C(other, 2696)` and leaves.  `on_call` tags the events
/// `clear140`, `enter`, `clear2696`, `leave`; `clear_547c8c` receives the
/// actual `(pointer, size)` pairs.
pub fn sub_523a80(
    count_7c4d44: i32,
    this: usize,
    other_for_locked_call: usize,
    globals_87ee3c_87ee40: &mut [i32; 2],
    mut clear_547c8c: impl FnMut(usize, usize),
    mut on_call: impl FnMut(&'static str),
) {
    globals_87ee3c_87ee40[0] = 0;
    globals_87ee3c_87ee40[1] = 0;
    let mut index = 0i32;
    while index < count_7c4d44 {
        clear_547c8c(this, 140);
        on_call("clear140");
        index += 1;
    }
    on_call("enter");
    clear_547c8c(other_for_locked_call, 2696);
    on_call("clear2696");
    on_call("leave");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn sub_515690_and_sub_514230_probe_cleanup_order() {
        let mut log = Vec::new();
        assert_eq!(sub_515690(true, 0x11, |entry| log.push(entry)), 3);
        assert_eq!(log, strings(&["517360(17,0)", "4e4e70(852758,17)"]));
        let mut log = Vec::new();
        assert_eq!(sub_515690(false, 0x11, |entry| log.push(entry)), 3);
        assert_eq!(log, strings(&["4e4e70(852758,17)"]));

        let mut log = Vec::new();
        assert_eq!(sub_514230(true, 0x22, |entry| log.push(entry)), 3);
        assert_eq!(
            log,
            strings(&["517360(34,0)", "4e4e70(8526b0,34)", "4fbae0"])
        );
        let mut log = Vec::new();
        assert_eq!(sub_514230(false, 0x22, |entry| log.push(entry)), 3);
        assert_eq!(log, strings(&["4e4e70(8526b0,34)", "4fbae0"]));
    }

    #[test]
    fn sub_5150f0_notifies_cleans_up_and_resets_two_globals() {
        let mut pair = [9, 9];
        let mut log = Vec::new();
        assert_eq!(
            sub_5150f0(0xAA, true, 0x33, &mut pair, |entry| log.push(entry)),
            3
        );
        assert_eq!(pair, [0, 0]);
        assert_eq!(log, strings(&["4e4e70(8526b8,170)", "517360(51,0)"]));

        let mut pair = [4, 5];
        let mut log = Vec::new();
        assert_eq!(
            sub_5150f0(0xAB, false, 0x33, &mut pair, |entry| log.push(entry)),
            3
        );
        assert_eq!(pair, [0, 0]);
        assert_eq!(log, strings(&["4e4e70(8526b8,171)"]));
    }

    #[test]
    fn sub_53c8a0_stores_field_and_optionally_registers_command_31() {
        let mut stored = 0x1234;
        let mut log = Vec::new();
        assert_eq!(
            sub_53c8a0(0xDEAD_BEEFu32 as i32, true, 0x44, &mut stored, |entry| {
                log.push(entry)
            }),
            1
        );
        assert_eq!(stored, 0xDEAD_BEEFu32 as i32);
        assert_eq!(log, strings(&["517360(31,85356c,68,53c590)"]));

        let mut stored = 0x1234;
        let mut log = Vec::new();
        assert_eq!(
            sub_53c8a0(0x0102_0304, false, 0x44, &mut stored, |entry| log
                .push(entry)),
            1
        );
        assert_eq!(stored, 0x0102_0304);
        assert!(log.is_empty());
    }

    #[test]
    fn sub_53c910_uses_byte_75_bit0_for_the_second_unregister() {
        let mut record = [u32::MAX; 19];
        let mut calls = Vec::new();
        assert!(sub_53c910(
            Some(&mut record),
            0x11,
            0x22,
            0x8AF2D0,
            0x8AF090,
            |a, b| calls.push((a, b))
        ));
        assert_eq!(record[0], 0);
        assert_eq!(calls, [(0x8AF2D0, 0x11), (0x8AF090, 0x22)]);

        let mut record = [u32::MAX; 19];
        record[18] = 0xFEFF_FFFF;
        let mut calls = Vec::new();
        assert!(!sub_53c910(
            Some(&mut record),
            0x11,
            0x22,
            0x8AF2D0,
            0x8AF090,
            |a, b| calls.push((a, b))
        ));
        assert_eq!(calls, [(0x8AF2D0, 0x11)]);

        let mut calls = Vec::new();
        assert!(!sub_53c910(None, 0x11, 0x22, 0x8AF2D0, 0x8AF090, |a, b| {
            calls.push((a, b))
        }));
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_517db0_and_sub_5180a0_close_and_clear_their_owned_state() {
        let mut flag = 5;
        let mut log = Vec::new();
        assert_eq!(
            sub_517db0(0x55, 0x99, &mut flag, true, 0x77, |entry| log.push(entry)),
            0x77
        );
        assert_eq!(flag, 0);
        assert_eq!(log, strings(&["825e9c(153,0,0)", "callback84(85,0)"]));
        let mut flag = 5;
        let mut log = Vec::new();
        assert_eq!(
            sub_517db0(0x55, 0, &mut flag, false, 0x77, |entry| log.push(entry)),
            0x55
        );
        assert_eq!(flag, 0);
        assert!(log.is_empty());

        let mut flag = 7;
        let mut log = Vec::new();
        assert_eq!(
            sub_5180a0(0x55, &mut flag, 0, false, 0x70, |entry| log.push(entry)),
            0x55
        );
        assert_eq!(flag, 0);
        assert_eq!(log, strings(&["825fa0", "82604c"]));

        let mut flag = 7;
        let mut log = Vec::new();
        assert_eq!(
            sub_5180a0(0x55, &mut flag, 3, true, 0x70, |entry| log.push(entry)),
            0x70
        );
        assert_eq!(flag, 0);
        assert_eq!(log, strings(&["825fa0", "callback84(85,0)"]));

        let mut flag = 0;
        let mut log = Vec::new();
        assert_eq!(
            sub_5180a0(0x55, &mut flag, 0, true, 0, |entry| log.push(entry)),
            0x55
        );
        assert!(log.is_empty());
    }

    #[test]
    fn sub_517300_short_circuits_and_orders_its_cleanup() {
        let sentinel = Cell::new(0u32);
        let mut log = Vec::new();
        assert_eq!(
            sub_517300(
                1,
                0,
                0,
                || {
                    sentinel.set(sentinel.get() + 1);
                    0
                },
                |entry| log.push(entry)
            ),
            1
        );
        assert_eq!(sentinel.get(), 1);
        assert_eq!(
            log,
            strings(&["4e5530(8535e0)", "4e4e70(8535e0)", "546760"])
        );

        let sentinel = Cell::new(0u32);
        let mut log = Vec::new();
        assert_eq!(
            sub_517300(
                1,
                1,
                1,
                || {
                    sentinel.set(1);
                    0
                },
                |entry| log.push(entry)
            ),
            0
        );
        assert_eq!(sentinel.get(), 0);
        assert!(log.is_empty());

        let sentinel = Cell::new(0u32);
        let mut log = Vec::new();
        assert_eq!(
            sub_517300(
                1,
                0,
                1,
                || {
                    sentinel.set(1);
                    2
                },
                |entry| log.push(entry)
            ),
            0
        );
        assert_eq!(sentinel.get(), 1);
        assert_eq!(log, strings(&["4e5530(8535e0)"]));

        let mut log = Vec::new();
        assert_eq!(sub_517300(1, 0, 1, || 0, |entry| log.push(entry)), 1);
        assert_eq!(
            log,
            strings(&["4e5530(8535e0)", "4e4e70(8535e0)", "546760", "delay"])
        );

        let mut log = Vec::new();
        assert_eq!(sub_517300(0, 1, 1, || 9, |entry| log.push(entry)), 1);
        assert!(log.is_empty());
    }

    #[test]
    fn sub_518990_requires_both_handle_flags_before_dispatch() {
        let mut log = Vec::new();
        assert_eq!(
            sub_518990(0x55, 0xAA, 0x99, true, true, 0x77, |entry| log.push(entry)),
            0x77
        );
        assert_eq!(log, strings(&["825edc(153,170,0,0)", "callback84(85,89)"]));
        let mut log = Vec::new();
        assert_eq!(
            sub_518990(0x55, 0xAA, 0x99, false, true, 0x77, |entry| log.push(entry)),
            0x55
        );
        assert!(log.is_empty());
        let mut log = Vec::new();
        assert_eq!(
            sub_518990(0x55, 0xAA, 0, true, true, 0x77, |entry| log.push(entry)),
            0x55
        );
        assert!(log.is_empty());
    }

    #[test]
    fn sub_54da50_division_helper_matches_restoring_division() {
        assert_eq!(sub_54da50_divisor_quotient(0, 1, 4), 0x4000_0000);
        assert_eq!(sub_54da50_divisor_quotient(100, 0, 7), 14);
        assert_eq!(sub_54da50_divisor_quotient(0, 1, 0x1_0000), 0x1_0000);
        assert_eq!(sub_54da50_divisor_quotient(0xFFFF_FFFF, 0, 1), 0xFFFF_FFFF);
        assert_eq!(sub_54da50_divisor_quotient(7, 0, 7), 1);
    }

    #[test]
    fn sub_54da50_clears_index_zero_fills_reciprocal_table_and_sets_guard() {
        let mut guard = 0;
        let mut table = [9i32; 1024];
        let mut divisors = Vec::new();
        assert!(sub_54da50(&mut guard, &mut table, |d| divisors.push(d)));
        assert_eq!(guard, 1);
        assert_eq!(table[0], 0);
        for (k, &value) in table.iter().enumerate().skip(1) {
            let expected = ((1u64 << 30) / k as u64) as u32 + 1;
            assert_eq!(value as u32, expected, "table index {k}");
        }
        assert_eq!(divisors.len(), 1023);
        assert_eq!(divisors[0], 4);
        assert_eq!(divisors[1022], 4092);

        let mut table = [9i32; 1024];
        let mut divisors = Vec::new();
        assert!(!sub_54da50(&mut guard, &mut table, |d| divisors.push(d)));
        assert!(table.iter().all(|&value| value == 9));
        assert!(divisors.is_empty());
    }

    #[test]
    fn sub_522670_indexes_rows_with_stride_28_and_builds_fce_name() {
        let mut seen = None;
        let mut log = Vec::new();
        let name = sub_522670(
            3,
            "DIR/",
            |offset| {
                seen = Some(offset);
                Some("sample")
            },
            |entry| log.push(entry),
        );
        assert_eq!(seen, Some(84));
        assert_eq!(name.as_deref(), Some("DIR/sample.fce"));
        assert_eq!(log, strings(&["4fc9d0(3)", "548540(DIR/sample.fce)"]));

        let mut log = Vec::new();
        assert_eq!(
            sub_522670(2, "DIR/", |_| None, |entry| log.push(entry)),
            None
        );
        assert!(log.is_empty());
        assert_eq!(SUB_522670_ROW_STRIDE, 28);
    }

    #[test]
    fn sub_5240a0_looks_up_byte1_and_sends_constant_b2_only_when_enabled() {
        let mut table = [0i32; 256];
        table[0x41] = 0x1000;
        let mut log = Vec::new();
        let result = sub_5240a0(7, 0x1234, 0x41, &table, true, |entry| log.push(entry));
        assert_eq!(result, Some(0xB2));
        assert_eq!(log, strings(&["548660(7,4636)", "4fb400(0,4660,*,b2)"]));
        let mut log = Vec::new();
        assert_eq!(
            sub_5240a0(7, 0x1234, 0x41, &table, false, |entry| log.push(entry)),
            None
        );
        assert_eq!(log, strings(&["548660(7,4636)"]));
        let mut log = Vec::new();
        assert_eq!(
            sub_5240a0(7, 0x1234, 0x41, &table[..1], true, |entry| log.push(entry)),
            None
        );
        assert!(log.is_empty());
    }

    #[test]
    fn sub_54e720_and_sub_54e6c0_forward_hiword_with_command_0_or_1() {
        let mut commands = Vec::new();
        assert_eq!(
            sub_54e720(1, true, 0xBEEF_1234, |command, value| {
                commands.push((command, value))
            }),
            0
        );
        assert_eq!(commands, [(0, 0xBEEF)]);
        let mut commands = Vec::new();
        assert_eq!(
            sub_54e6c0(1, true, 0xCAFE_5678, |command, value| {
                commands.push((command, value))
            }),
            0
        );
        assert_eq!(commands, [(1, 0xCAFE)]);
        let mut commands = Vec::new();
        assert_eq!(
            sub_54e720(0, true, 0xFFFF_FFFF, |command, value| {
                commands.push((command, value))
            }),
            0
        );
        assert_eq!(
            sub_54e720(1, false, 0xFFFF_FFFF, |command, value| {
                commands.push((command, value))
            }),
            0
        );
        assert!(commands.is_empty());
    }

    #[test]
    fn sub_510d30_dispatches_on_global_and_copies_pairfinal_qword() {
        let mut pair = [0x1111, 0x2222];
        let mut observed = None;
        let returned = sub_510d30(
            0x10,
            0.25,
            &mut pair,
            1,
            0x1122_3344_5566_7788,
            |mode, a1, low, high, a3| {
                observed = Some((mode, a1, low, high, a3.to_bits()));
                0x77
            },
        );
        assert_eq!(returned, 0x77);
        assert_eq!(
            observed,
            Some((true, 0x10, 0x1111, 0x2222, 0.25f32.to_bits()))
        );
        assert_eq!(pair, [0x5566_7788, 0x1122_3344]);

        let pairfinal_qword = 0u64; // pairfinal 0x00829058 = 0
        let mut pair = [0x1111, 0x2222];
        assert_eq!(
            sub_510d30(
                0x10,
                0.25,
                &mut pair,
                0,
                pairfinal_qword,
                |mode, _, _, _, _| {
                    assert!(!mode);
                    0x88
                }
            ),
            0x88
        );
        assert_eq!(pair, [0, 0]);
    }

    #[test]
    fn sub_51c4f0_selects_plus_16_or_plus_32_and_orders_calls() {
        let mut log = Vec::new();
        let (result, ptr, stored_a, stored_b) = sub_51c4f0(
            1,
            0x1000,
            || 0x77,
            |argument| {
                assert_eq!(argument, 27);
                0x99
            },
            |entry| log.push(entry),
        );
        assert_eq!(
            (result, ptr, stored_a, stored_b),
            (0x99, 0x1010, 0x77, 0x77)
        );
        assert_eq!(
            log,
            strings(&["534510", "42e360", "4c00b0", "4df6e0", "49ea00(27)"])
        );
        for (mode, expected) in [(2, 0x1020), (3, 0x1020), (-1, 0x1010), (0, 0x1010)] {
            let mut log = Vec::new();
            let (_, ptr, _, _) = sub_51c4f0(mode, 0x1000, || 1, |_| 2, |entry| log.push(entry));
            assert_eq!(ptr, expected, "mode {mode}");
        }
    }

    #[test]
    fn sub_544fc0_branches_on_state_2() {
        let called_544af0 = Cell::new(false);
        let called_54ca30 = Cell::new(false);
        let mut log = Vec::new();
        let result = sub_544fc0(
            2,
            5,
            0x11,
            0x22,
            |input| {
                called_544af0.set(true);
                input
            },
            || {
                called_54ca30.set(true);
                0x99
            },
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x99);
        assert!(!called_544af0.get());
        assert!(called_54ca30.get());
        assert_eq!(log, strings(&["54ca10", "555c10(17,34)", "54ca30"]));

        let called_54ca30 = Cell::new(false);
        let mut log = Vec::new();
        let result = sub_544fc0(
            1,
            5,
            0x11,
            0x22,
            |input| input + 0x80,
            || {
                called_54ca30.set(true);
                0x99
            },
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x85);
        assert!(!called_54ca30.get());
        assert_eq!(log, strings(&["544af0(5)"]));
    }

    #[test]
    fn sub_545319_increments_counter_and_stores_swapped_tsc_halves() {
        let mut counter = 41;
        let mut calls = Vec::new();
        let stamp = sub_545319(
            1,
            &mut counter,
            || 0x1122_3344_5566_7788,
            |name| calls.push(name),
        );
        assert_eq!(counter, 42);
        assert_eq!(calls, ["5452c1"]);
        assert_eq!(
            stamp,
            Some(Sub545319Stamp {
                returned: 0x5566_7788,
                stored_9e6b18: 0x1122_3344,
                stored_9e6b1c: 0x5566_7788,
            })
        );

        let mut counter = 41;
        let mut calls = Vec::new();
        assert_eq!(
            sub_545319(
                0,
                &mut counter,
                || 0xFFFF_FFFF_FFFF_FFFF,
                |name| calls.push(name)
            ),
            None
        );
        assert_eq!(counter, 41);
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_5162c0_short_circuits_three_probes_then_compares_mismatch() {
        let sentinel = Cell::new(0u32);
        let mut log = Vec::new();
        let result = sub_5162c0(
            [true, false, true],
            [0xA1, 0xA2, 0xA3],
            5,
            6,
            || {
                sentinel.set(sentinel.get() + 1);
                0x66
            },
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x66);
        assert_eq!(sentinel.get(), 1);
        assert_eq!(
            log,
            strings(&["517070", "517470(161)", "517470(162)", "516340"])
        );
        let mut log = Vec::new();
        assert_eq!(
            sub_5162c0(
                [true, true, true],
                [1, 2, 3],
                5,
                6,
                || 0x66,
                |entry| log.push(entry)
            ),
            0
        );
        assert_eq!(
            log,
            strings(&["517070", "517470(1)", "517470(2)", "517470(3)", "516b90"])
        );
        let mut log = Vec::new();
        assert_eq!(
            sub_5162c0(
                [true, true, true],
                [1, 2, 3],
                5,
                5,
                || 0x66,
                |entry| log.push(entry)
            ),
            0
        );
        assert_eq!(log.last().map(String::as_str), Some("517470(3)"));
    }

    #[test]
    fn sub_5182c0_polls_until_nonzero_and_clears_flag_only_when_set() {
        let mut flag = 1;
        let mut log = Vec::new();
        assert_eq!(
            sub_5182c0(0x55, &mut flag, 0, 0, false, 0x77, |entry| log.push(entry)),
            0x55
        );
        assert_eq!(flag, 0);
        assert_eq!(log, strings(&["825fc0", "826050", "826054"]));

        let mut flag = 1;
        let mut log = Vec::new();
        assert_eq!(
            sub_5182c0(0x55, &mut flag, 3, 0, false, 0x77, |entry| log.push(entry)),
            0x55
        );
        assert_eq!(log, strings(&["825fc0"]));

        let mut flag = 1;
        let mut log = Vec::new();
        assert_eq!(
            sub_5182c0(0x55, &mut flag, 0, 3, true, 0x77, |entry| log.push(entry)),
            0x77
        );
        assert_eq!(log, strings(&["825fc0", "826050", "callback84(85,0)"]));

        let mut flag = 0;
        let mut log = Vec::new();
        assert_eq!(
            sub_5182c0(0x55, &mut flag, 0, 0, true, 0x77, |entry| log.push(entry)),
            0x55
        );
        assert_eq!(flag, 0);
        assert!(log.is_empty());
    }

    #[test]
    fn sub_512d00_gates_table_match_and_unsigned_speed_branch() {
        let table = [0x1111, 0x2222, 0x3333];
        let mut log = Vec::new();
        let result = sub_512d00(
            0x2222,
            &table,
            1,
            0,
            2,
            0xABC,
            |field| {
                assert_eq!(field, 0xABC);
                0x66
            },
            || 0,
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x66);
        assert_eq!(log, strings(&["4c6850(8738)", "511fa0(2748)"]));

        let mut log = Vec::new();
        assert_eq!(
            sub_512d00(
                0x2222,
                &table,
                1,
                0,
                1,
                0xABC,
                |_| 0x66,
                || 0x77,
                |entry| log.push(entry)
            ),
            0x77
        );
        assert_eq!(log, strings(&["4c6850(8738)", "512d70", "5133e0"]));

        let mut log = Vec::new();
        assert_eq!(
            sub_512d00(
                0x2222,
                &table,
                1,
                1,
                0,
                0xABC,
                |_| 0,
                || 0x77,
                |entry| log.push(entry)
            ),
            0x77
        );
        assert_eq!(log, strings(&["512d70", "5133e0"]));

        let mut log = Vec::new();
        assert_eq!(
            sub_512d00(
                0x2222,
                &table,
                -1,
                0,
                1,
                0xABC,
                |_| 0,
                || 0x77,
                |entry| log.push(entry)
            ),
            0x77
        );
        assert!(!log.iter().any(|entry| entry.starts_with("4c6850")));

        let mut log = Vec::new();
        let result = sub_512d00(
            0x2222,
            &table,
            1,
            0,
            u32::MAX,
            0xABC,
            |_| 0x66,
            || 0,
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x66);
        assert!(log.iter().any(|entry| entry == "511fa0(2748)"));
    }

    #[test]
    fn sub_523e20_builds_10_byte_one_shot_record_with_two_dwords() {
        let table = [0x661D98, 0x66286C];
        assert_eq!(sub_523e20_base(&table, 1), Some(0x66286C));
        assert_eq!(sub_523e20_base(&table, 2), None);

        let mut guard = 0;
        let mut sent = Vec::new();
        assert!(sub_523e20(
            0x22,
            &mut guard,
            0x1122_3344,
            0x5566_7788,
            |record| sent.push(*record)
        ));
        assert_eq!(guard, 1);
        assert_eq!(
            sent,
            [[0x10, 0x22, 0x44, 0x33, 0x22, 0x11, 0x88, 0x77, 0x66, 0x55]]
        );
        let mut sent = Vec::new();
        assert!(!sub_523e20(
            0x22,
            &mut guard,
            0x1122_3344,
            0x5566_7788,
            |record| sent.push(*record)
        ));
        assert!(sent.is_empty());
    }

    #[test]
    fn sub_517b30_closes_and_clears_state_then_returns_callback_or_a1() {
        let mut handle = 0x55;
        let mut flag = 9;
        let mut log = Vec::new();
        let result = sub_517b30(0x1234, &mut handle, &mut flag, 0, true, 0x77, |entry| {
            log.push(entry)
        });
        assert_eq!(result, 0x77);
        assert_eq!((handle, flag), (0, 0));
        assert_eq!(
            log,
            strings(&["825e98(85,0,0)", "memset", "callback84(4660,0)"])
        );

        let mut handle = 0x55;
        let mut flag = 9;
        let mut log = Vec::new();
        let result = sub_517b30(0x1234, &mut handle, &mut flag, 7, false, 0x77, |entry| {
            log.push(entry)
        });
        assert_eq!(result, 0x1234);
        assert_eq!((handle, flag), (0, 0));
        assert_eq!(log, strings(&["825e98(85,0,0)"]));
    }

    #[test]
    fn sub_5237a0_dispatches_state_through_510ab0_or_falls_back() {
        let mut state = [7, 8];
        let mut seen = None;
        let result = sub_5237a0(
            0x11,
            0x22,
            0.5,
            1,
            &mut state,
            |args, old_state| {
                seen = Some((*args, old_state));
                (0x33, [9, 10])
            },
            |_, _| 0x44,
        );
        assert_eq!(result, 0x33);
        assert_eq!(state, [9, 10]);
        assert_eq!(seen, Some(([0, 0, 0x11, 0x22], [7, 8])));

        let mut state = [7, 8];
        let mut seen = None;
        let result = sub_5237a0(
            0x11,
            0x22,
            0.5,
            0,
            &mut state,
            |args, old_state| {
                seen = Some((*args, old_state));
                (0, [0, 0])
            },
            |a1, a3| {
                assert_eq!(a1, 0x11);
                assert_eq!(a3.to_bits(), 0.5f32.to_bits());
                0x44
            },
        );
        assert_eq!(result, 0x44);
        assert_eq!(state, [7, 8]);
        assert_eq!(seen, None);
        assert_eq!(
            sub_5237a0(0, 0x22, 0.5, 1, &mut state, |_, _| (1, [0, 0]), |_, _| 1),
            0
        );
    }

    #[test]
    fn sub_53c590_selects_callbacks_by_zero_and_minus_eleven() {
        let mut calls = Vec::new();
        let mut register = |base: i32, arg: i32, callback: u32| {
            calls.push((base, arg, callback));
            0x100 + calls.len() as i32
        };
        assert_eq!(sub_53c590(0, 0x22, &mut register), 0x102);
        assert_eq!(
            calls,
            [
                (0x008A_F1B0, 0x22, 0x0053_C560),
                (0x008A_F1B0, 0x22, 0x0053_C500)
            ]
        );

        let mut calls = Vec::new();
        let mut register = |base: i32, arg: i32, callback: u32| {
            calls.push((base, arg, callback));
            0x200
        };
        assert_eq!(sub_53c590(-11, 0x22, &mut register), 0x200);
        assert_eq!(calls, [(0x008A_F1B0, 0x22, 0x0053_C560)]);

        let mut calls = Vec::new();
        let mut register = |base: i32, arg: i32, callback: u32| {
            calls.push((base, arg, callback));
            0
        };
        assert_eq!(sub_53c590(5, 0x22, &mut register), 0x22);
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_514f50_and_sub_5155e0_toggle_bit_zero_of_entry_byte_8() {
        let mut log = Vec::new();
        assert_eq!(
            sub_514f50(false, || 0x55, 0, false, &mut 0xAA, |entry| log.push(entry)),
            0x55
        );
        assert_eq!(log, strings(&["5150f0"]));

        let mut byte = 0xAB;
        let mut log = Vec::new();
        assert_eq!(
            sub_514f50(true, || 0, 0, true, &mut byte, |entry| log.push(entry)),
            0
        );
        assert_eq!(byte, 0xAB);
        assert_eq!(log, strings(&["4e5560(8526b8)"]));

        let mut byte = 0xAB;
        let mut log = Vec::new();
        assert_eq!(
            sub_514f50(true, || 0, 9, true, &mut byte, |entry| log.push(entry)),
            0
        );
        assert_eq!(byte, 0xAA);
        assert_eq!(
            log,
            strings(&["4e5560(8526b8)", "47ee80(...,aJoin_2)", "4e5530(true)"])
        );

        let mut byte = 0xAA;
        let mut log = Vec::new();
        assert_eq!(
            sub_514f50(true, || 0, 9, false, &mut byte, |entry| log.push(entry)),
            0
        );
        assert_eq!(byte, 0xAB);

        let mut byte = 0xAB;
        let mut log = Vec::new();
        assert_eq!(
            sub_5155e0(
                false,
                true,
                || 0x77,
                9,
                true,
                &mut byte,
                |entry| log.push(entry)
            ),
            0x77
        );
        assert_eq!(byte, 0xAB);
        assert_eq!(log, strings(&["515690"]));

        let mut byte = 0xAA;
        let mut log = Vec::new();
        assert_eq!(
            sub_5155e0(
                true,
                true,
                || 0,
                9,
                false,
                &mut byte,
                |entry| log.push(entry)
            ),
            0
        );
        assert_eq!(byte, 0xAB);
        assert_eq!(
            log,
            strings(&["4e5560(852758)", "47ee80(...,aJoin_4)", "4e5530(false)"])
        );

        let mut byte = 0xAB;
        let mut log = Vec::new();
        assert_eq!(
            sub_5155e0(
                true,
                false,
                || 0x77,
                0,
                true,
                &mut byte,
                |entry| log.push(entry)
            ),
            0x77
        );
        assert_eq!(log, strings(&["515690"]));
    }

    #[test]
    fn sub_54dac0_lazy_inits_lock_and_brackets_bsearch() {
        let mut lock = 0;
        let mut events = Vec::new();
        assert_eq!(
            sub_54dac0(
                0x42,
                &mut lock,
                || 0xC5,
                |key| {
                    assert_eq!(key, 0x42);
                    None
                },
                |event| events.push(event)
            ),
            0
        );
        assert_eq!(lock, 0xC5);
        assert_eq!(events, ["555490", "enter", "leave"]);

        let mut events = Vec::new();
        assert_eq!(
            sub_54dac0(
                0x42,
                &mut lock,
                || 0xFFFF,
                |_| Some(0x77),
                |event| events.push(event)
            ),
            0x77
        );
        assert_eq!(lock, 0xC5);
        assert_eq!(events, ["enter", "leave"]);
    }

    #[test]
    fn sub_5484b0_indexes_table_by_3a1_and_writes_kind_dependent_offset() {
        let table = [0xAA, 0xBB, 0xCC, 0x1000];
        let mut record = [9u32, 4, 9, 9, 9, 9, 9];

        let called = Cell::new(false);
        assert_eq!(
            sub_5484b0(false, 1, 0, &table, 0, &mut record, || {
                called.set(true);
                77
            }),
            -10
        );
        assert!(!called.get());

        let called = Cell::new(false);
        assert_eq!(
            sub_5484b0(true, 1, 0, &table, -7, &mut record, || {
                called.set(true);
                77
            }),
            -7
        );
        assert!(!called.get());

        assert_eq!(sub_5484b0(true, 1, 0, &table, 0, &mut record, || 77), 0);
        assert_eq!(record, [9, 4, 9, 9, 9, 77, 9]);

        let mut record = [9u32, 2, 9, 9, 9, 9, 9];
        assert_eq!(sub_5484b0(true, 1, 0, &table, 0, &mut record, || -2), 0);
        assert_eq!(record, [9, 2, 9, (-2i32) as u32, 9, 9, 9]);

        let mut record = [9u32, 2, 9, 9, 9, 9, 9];
        assert_eq!(sub_5484b0(true, 0, 1, &table, 0, &mut record, || 55), 0);
        assert_eq!(record, [9, 2, 9, 9, 55, 9, 9]);
    }

    #[test]
    fn sub_517f70_resets_two_flags_and_optionally_runs_callback() {
        let mut flag688 = 5;
        let mut flag684 = 6;
        let mut log = Vec::new();
        let result = sub_517f70(
            0x55,
            &mut flag688,
            0x99,
            &mut flag684,
            true,
            0x77,
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x77);
        assert_eq!((flag688, flag684), (0, 0));
        assert_eq!(
            log,
            strings(&["825f78", "825e9c(153,0,0)", "callback84(85,0)"])
        );

        let mut flag688 = 0;
        let mut flag684 = 6;
        let mut log = Vec::new();
        let result = sub_517f70(0x55, &mut flag688, 0, &mut flag684, false, 0x77, |entry| {
            log.push(entry)
        });
        assert_eq!(result, 0x55);
        assert_eq!((flag688, flag684), (0, 0));
        assert!(log.is_empty());
    }

    #[test]
    fn sub_5189f0_clears_buffer_then_uses_enabled_lookup_and_callback() {
        let mut buffer = [9i32, 9, 9];
        assert_eq!(
            sub_5189f0(0x55, false, &mut buffer, |_| 1, None::<fn(i32) -> i32>),
            None
        );
        assert_eq!(buffer, [0, 0, 0]);

        let mut buffer = [9i32, 9, 9];
        let mut seen_lookup = None;
        let mut seen_callback = None;
        let result = sub_5189f0(
            0x55,
            true,
            &mut buffer,
            |value| {
                seen_lookup = Some(value);
                0x1234
            },
            Some(|value| {
                seen_callback = Some(value);
                0x66
            }),
        );
        assert_eq!(result, Some(0x66));
        assert_eq!(seen_lookup, Some(0x55));
        assert_eq!(seen_callback, Some(0x55));
        assert_eq!(buffer, [0x55, 0, 0]);

        let mut buffer = [9i32, 9, 9];
        assert_eq!(
            sub_5189f0(0x55, true, &mut buffer, |_| 1, None::<fn(i32) -> i32>),
            None
        );
        assert_eq!(buffer, [0x55, 0, 0]);
    }

    #[test]
    fn sub_515310_dispatches_on_a3_and_computes_record_pointer() {
        let mut calls = Vec::new();
        let mut dispatch = |call: Sub515310Call| {
            calls.push(call);
            0x10 + calls.len() as i32
        };
        let mut log = Vec::new();
        let result = sub_515310(0x1000, 1, 0, &mut dispatch, |entry| log.push(entry));
        assert_eq!(result, 0x11);
        assert_eq!(calls, [Sub515310Call::Unregister]);
        assert_eq!(
            log,
            strings(&["4ec880(0)", "4e4f10(8526b8)", "4e4fc0(8526b8,0)"])
        );

        let mut calls = Vec::new();
        let mut dispatch = |call: Sub515310Call| {
            calls.push(call);
            0x20
        };
        let mut log = Vec::new();
        assert_eq!(
            sub_515310(0x1000, 0, 1, &mut dispatch, |entry| log.push(entry)),
            0x20
        );
        assert_eq!(
            calls,
            [Sub515310Call::Publish {
                record_ptr: 0x1028,
                a3: 1
            }]
        );
        assert_eq!(log, strings(&["4e52a0(8526b8)"]));

        let mut calls = Vec::new();
        let mut dispatch = |call: Sub515310Call| {
            calls.push(call);
            0x30
        };
        let mut log = Vec::new();
        assert_eq!(
            sub_515310(0x1000, 0, 2, &mut dispatch, |entry| log.push(entry)),
            0x30
        );
        assert_eq!(calls, [Sub515310Call::Register { record_ptr: 0x1028 }]);
        assert_eq!(log, strings(&["4e5110(8526b8)"]));

        let mut calls = Vec::new();
        let mut dispatch = |call: Sub515310Call| {
            calls.push(call);
            0
        };
        let mut log = Vec::new();
        assert_eq!(
            sub_515310(0x1000, 0, 3, &mut dispatch, |entry| log.push(entry)),
            0x1028
        );
        assert!(calls.is_empty());
        assert!(log.is_empty());
    }

    #[test]
    fn sub_517fe0_normalizes_minus_5_and_sets_flag_from_final_status() {
        let mut flag = 9;
        let mut log = Vec::new();
        let result = sub_517fe0(0x12_3456, -5, 0, true, 0x77, &mut flag, |entry| {
            log.push(entry)
        });
        assert_eq!(result, 0x77);
        assert_eq!(flag, 1);
        assert_eq!(
            log,
            strings(&["825f90(1193050,59ea05)", "825fac", "callback84(1193046,0)"])
        );

        let mut flag = 9;
        let mut log = Vec::new();
        let result = sub_517fe0(0x10, -5, 7, false, 0x77, &mut flag, |entry| log.push(entry));
        assert_eq!(result, 0x10);
        assert_eq!(flag, 0);
        assert_eq!(log, strings(&["825f90(20,59ea05)", "825fac"]));

        let mut flag = 9;
        let mut log = Vec::new();
        let result = sub_517fe0(0x10, 3, 0, false, 0x77, &mut flag, |entry| log.push(entry));
        assert_eq!(result, 0x10);
        assert_eq!(flag, 0);
        assert_eq!(log, strings(&["825f90(20,59ea05)"]));
    }

    #[test]
    fn sub_514ac0_copies_payload_only_for_zero_a1_and_nonzero_lookup() {
        let payload: [u8; 64] = std::array::from_fn(|index| index as u8);
        let mut output = [0u8; 64];
        let mut flag = 9u8;
        let mut log = Vec::new();
        assert_eq!(
            sub_514ac0(
                true,
                0x22,
                &payload,
                0,
                &mut flag,
                &mut output,
                |key| {
                    assert_eq!(key, 0x22);
                    0x55
                },
                |entry| log.push(entry)
            ),
            0
        );
        assert_eq!(flag, 9);
        assert!(output.iter().all(|&byte| byte == 0));
        assert_eq!(log, strings(&["4e5350(8526b0,34)"]));

        let mut output = [0u8; 64];
        let mut flag = 9u8;
        let mut log = Vec::new();
        let result = sub_514ac0(
            false,
            0x22,
            &payload,
            -7,
            &mut flag,
            &mut output,
            |key| {
                assert_eq!(key, 0x22);
                0x66
            },
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x66);
        assert_eq!(flag, 1);
        assert_eq!(output, payload);
        assert_eq!(log, strings(&["4e5350(8526b0,34)", "4e5110(8526b0,34)"]));

        let mut output = [0u8; 64];
        let mut flag = 9u8;
        let mut log = Vec::new();
        assert_eq!(
            sub_514ac0(
                true,
                0x22,
                &payload,
                -7,
                &mut flag,
                &mut output,
                |_| 0x66,
                |entry| log.push(entry)
            ),
            0x66
        );
        assert_eq!(flag, 0);
        assert!(output.iter().all(|&byte| byte == 0));
    }

    #[test]
    fn sub_5179c0_requires_probes_1_3_0_and_records_probe_2() {
        let mut flag = 0;
        let mut log = Vec::new();
        assert_eq!(
            sub_5179c0([true, true, true, true], &mut flag, |entry| log.push(entry)),
            1
        );
        assert_eq!(flag, 1);
        assert_eq!(
            log,
            strings(&[
                "54a790",
                "4fadb0(1)",
                "54a790",
                "4fadb0(3)",
                "54a790",
                "4fadb0(0)",
                "54a790",
                "4fadb0(2)",
                "54a790"
            ])
        );

        let mut flag = 0;
        let mut log = Vec::new();
        assert_eq!(
            sub_5179c0([true, true, true, false], &mut flag, |entry| log
                .push(entry)),
            1
        );
        assert_eq!(flag, 0);
        assert_eq!(log.len(), 9);

        let mut flag = 5;
        let mut log = Vec::new();
        assert_eq!(
            sub_5179c0([true, false, true, true], &mut flag, |entry| log
                .push(entry)),
            0
        );
        assert_eq!(flag, 5);
        assert_eq!(
            log,
            strings(&["54a790", "4fadb0(1)", "54a790", "4fadb0(3)"])
        );

        let mut flag = 5;
        let mut log = Vec::new();
        assert_eq!(
            sub_5179c0([false, true, true, true], &mut flag, |entry| log
                .push(entry)),
            0
        );
        assert_eq!(flag, 5);
        assert_eq!(log, strings(&["54a790", "4fadb0(1)"]));
    }

    #[test]
    fn sub_518330_copies_40_bytes_calls_lookup_and_returns_callback_or_a1() {
        let source: [u8; 40] = std::array::from_fn(|index| (index as u8).wrapping_mul(3));
        let mut seen = None;
        let mut log = Vec::new();
        let result = sub_518330(
            0x55,
            &source,
            |buffer| {
                seen = Some(*buffer);
                0x1234
            },
            false,
            0x77,
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x55);
        assert_eq!(seen, Some(source));
        assert_eq!(log, strings(&["825fb8(85365d)"]));

        let mut log = Vec::new();
        let result = sub_518330(
            0x55,
            &source,
            |buffer| {
                assert_eq!(*buffer, source);
                0x1234
            },
            true,
            0x77,
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x77);
        assert_eq!(log, strings(&["825fb8(85365d)", "callback84(85)"]));
    }

    #[test]
    fn sub_51b4b0_fills_slots_stops_at_zero_and_respects_count_limit() {
        let mut log = Vec::new();
        assert_eq!(
            sub_51b4b0(None, || Some(b"unused"), |entry| log.push(entry)),
            Sub51b4b0Outcome::NullState
        );
        assert!(log.is_empty());

        let mut state = Sub51b4b0State::new();
        let inventory: [&'static [u8]; 2] = [b"alpha", b"beta"];
        let mut index = 0usize;
        let mut log = Vec::new();
        let outcome = sub_51b4b0(
            Some(&mut state),
            || {
                let value = inventory.get(index).copied();
                index += 1;
                value
            },
            |name| log.push(name),
        );
        assert_eq!(outcome, Sub51b4b0Outcome::ProducerExhausted);
        assert_eq!(state.count, 2);
        assert_eq!(&state.slots[0][..6], b"alpha\0");
        assert_eq!(&state.slots[1][..5], b"beta\0");
        assert_eq!(log, ["547c8c(456)", "55f400", "55f400", "55f400"]);
        assert!(!state.overflowed);

        let mut state = Sub51b4b0State::new();
        state.count = 15;
        let mut log = Vec::new();
        assert_eq!(
            sub_51b4b0(Some(&mut state), || Some(b"unused"), |name| log.push(name)),
            Sub51b4b0Outcome::CountFull
        );
        assert_eq!(state.count, 15);
        assert_eq!(log, ["547c8c(456)"]);

        let mut state = Sub51b4b0State::new();
        let names: [&'static [u8]; 15] = [
            b"s0", b"s1", b"s2", b"s3", b"s4", b"s5", b"s6", b"s7", b"s8", b"s9", b"s10", b"s11",
            b"s12", b"s13", b"s14",
        ];
        let mut index = 0usize;
        assert_eq!(
            sub_51b4b0(
                Some(&mut state),
                || {
                    let value = names.get(index).copied();
                    index += 1;
                    value
                },
                |_| {}
            ),
            Sub51b4b0Outcome::CountFull
        );
        assert_eq!(state.count, 15);
        assert_eq!(index, 15);
        assert_eq!(&state.slots[14][..4], b"s14\0");

        let mut state = Sub51b4b0State::new();
        let mut index = 0usize;
        assert_eq!(
            sub_51b4b0(
                Some(&mut state),
                || {
                    let value = if index == 0 {
                        Some(&LONG_NAME[..])
                    } else {
                        None
                    };
                    index += 1;
                    value
                },
                |_| {}
            ),
            Sub51b4b0Outcome::ProducerExhausted
        );
        assert!(state.overflowed);
        assert_eq!(&state.slots[0][29], &0);
        assert_eq!(SUB_51B4B0_SLOT_SIZE, 30);
    }

    const LONG_NAME: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJ";

    #[test]
    fn sub_518240_copies_name_resets_byte_probes_and_sets_flag() {
        let mut reset = 9u8;
        let mut flag = 9;
        let mut seen = None;
        let (result, copied) = sub_518240(
            0x55,
            "sample",
            "other",
            |name, other| {
                seen = Some((name.to_owned(), other.to_owned()));
                0
            },
            &mut reset,
            false,
            0x77,
            &mut flag,
        );
        assert_eq!(result, 0x55);
        assert_eq!(reset, 0);
        assert_eq!(flag, 1);
        assert_eq!(seen, Some(("sample".to_owned(), "other".to_owned())));
        assert_eq!(copied, b"sample\0");

        let mut reset = 9u8;
        let mut flag = 9;
        let (result, copied) = sub_518240(
            0x55,
            "name",
            "other",
            |_, _| 7,
            &mut reset,
            true,
            0x77,
            &mut flag,
        );
        assert_eq!(result, 0x77);
        assert_eq!(reset, 0);
        assert_eq!(flag, 0);
        assert_eq!(copied, b"name\0");
    }

    #[test]
    fn sub_517aa0_stores_handle_and_flag_on_zero_call_result() {
        let mut handle = 5;
        let mut flag = 0;
        let mut log = Vec::new();
        let result = sub_517aa0(
            0x20,
            0,
            0x77,
            false,
            0x66,
            &mut handle,
            &mut flag,
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x77);
        assert_eq!((handle, flag), (0x77, 1));
        assert_eq!(log, strings(&["825e94(36,68)"]));

        let mut handle = 5;
        let mut flag = 0;
        let mut log = Vec::new();
        let result = sub_517aa0(0x20, 9, 0x77, true, 0x66, &mut handle, &mut flag, |entry| {
            log.push(entry)
        });
        assert_eq!(result, 0x66);
        assert_eq!((handle, flag), (5, 0));
        assert_eq!(log, strings(&["825e94(36,68)", "callback84(32,0)"]));

        let mut handle = 5;
        let mut flag = 0;
        let mut log = Vec::new();
        let result = sub_517aa0(
            0x20,
            9,
            0x77,
            false,
            0x66,
            &mut handle,
            &mut flag,
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x20);
        assert_eq!((handle, flag), (5, 0));
        assert_eq!(log, strings(&["825e94(36,68)"]));
    }

    #[test]
    fn sub_522910_zeroes_state_and_chooses_522780_argument_set() {
        let mut ten = [9i32; 10];
        let mut extra = 9;
        let mut log = Vec::new();
        assert!(sub_522910(3, 10, &mut ten, &mut extra, |entry| log.push(entry)));
        assert_eq!(ten, [0; 10]);
        assert_eq!(extra, 0);
        assert_eq!(log, strings(&["547c8c(9560)", "522780(0,6)"]));

        for (value, expected) in [(14, 0), (9, 1), (11, 1), (13, 1), (15, 1), (-1, 1)] {
            let mut ten = [9i32; 10];
            let mut extra = 9;
            let mut log = Vec::new();
            assert!(sub_522910(3, value, &mut ten, &mut extra, |entry| log.push(entry)));
            assert_eq!(log[0], "547c8c(9560)");
            assert_eq!(log[1], format!("522780({expected},6)"));
        }

        let mut ten = [9i32; 10];
        let mut extra = 9;
        let mut log = Vec::new();
        assert!(!sub_522910(2, 10, &mut ten, &mut extra, |entry| log.push(entry)));
        assert_eq!(ten, [0; 10]);
        assert_eq!(extra, 0);
        assert_eq!(log, strings(&["547c8c(9560)"]));
    }

    #[test]
    fn sub_5104d0_handles_zero_and_minus_36_branches_and_68_offset() {
        let record = [0u8; 72];
        let mut stored = 0;
        let mut log = Vec::new();
        let result = sub_5104d0(0, &record, &mut stored, 0, || 0x55, |entry| log.push(entry));
        assert_eq!(result, 0x55);
        assert_eq!(stored, 0);
        assert_eq!(log, strings(&["memset_unknown", "510570", "514ac0"]));

        let mut record = [0u8; 72];
        record[68..72].copy_from_slice(&0x0102_0304i32.to_le_bytes());
        let mut stored = 0;
        let called = Cell::new(false);
        let mut log = Vec::new();
        let result = sub_5104d0(
            -36,
            &record,
            &mut stored,
            0x77,
            || {
                called.set(true);
                0
            },
            |entry| log.push(entry),
        );
        assert_eq!(result, 0x77);
        assert_eq!(stored, 0x0102_0304);
        assert!(!called.get());
        assert_eq!(
            log,
            strings(&["memset_unknown", "514ac0", "517360(85356c,16909060)"])
        );

        let mut stored = 0;
        let mut log = Vec::new();
        let result = sub_5104d0(1, &record, &mut stored, 0, || 0x66, |entry| log.push(entry));
        assert_eq!(result, 0x66);
        assert_eq!(stored, 0);
        assert_eq!(log, strings(&["memset_unknown", "514ac0"]));
    }

    #[test]
    fn sub_523a80_clears_count_times_then_locked_2696_block() {
        let mut globals = [9, 9];
        let mut clears = Vec::new();
        let mut events = Vec::new();
        sub_523a80(
            8,
            0x1000,
            0x2000,
            &mut globals,
            |pointer, size| clears.push((pointer, size)),
            |event| events.push(event),
        );
        assert_eq!(globals, [0, 0]);
        assert_eq!(clears.len(), 9);
        assert!(clears[..8].iter().all(|&clear| clear == (0x1000, 140)));
        assert_eq!(clears[8], (0x2000, 2696));
        assert_eq!(
            events,
            [
                "clear140",
                "clear140",
                "clear140",
                "clear140",
                "clear140",
                "clear140",
                "clear140",
                "clear140",
                "enter",
                "clear2696",
                "leave"
            ]
        );

        let mut globals = [3, 4];
        let mut clears = Vec::new();
        let mut events = Vec::new();
        sub_523a80(
            0,
            0x1000,
            0x2000,
            &mut globals,
            |pointer, size| clears.push((pointer, size)),
            |event| events.push(event),
        );
        assert_eq!(globals, [0, 0]);
        assert_eq!(clears, [(0x2000, 2696)]);
        assert_eq!(events, ["enter", "clear2696", "leave"]);
    }
}
