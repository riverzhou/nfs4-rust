//! Retail 4.50 alignment batch 205 (`0x00500000..0x00590000`).
//!
//! Each item restates one Hex-Rays body from `re/decompiled/all/*.c` for an
//! entry that was still `untouched`, non-library, non-thunk and
//! `decompiled_ok` in `docs/data/function_inventory.json`.  External callees
//! are closures so the argument order, constants, table indices and masked
//! writes can be checked from the decompiled body without running retail
//! code.  Every test is an integer or bit-level assertion; no screenshot,
//! MAE or SSIM signal is involved.

#![allow(dead_code)]

use std::cell::Cell;

/// `0x80000049` as the signed error returned by the TAPI lazy-binding stubs.
pub const LINE_E_UNEXPECTED: i32 = -2_147_483_575;
/// `0x80000049` as the unsigned return type used by the decompiler.
pub const LINE_E_UNEXPECTED_U32: u32 = 0x8000_0049;

/// `HKEY_CURRENT_USER` passed to `RegOpenKeyExA` in `sub_504DD0`.
pub const HKEY_CURRENT_USER: i32 = 0x8000_0001u32 as i32;
/// `KEY_ALL_ACCESS` passed as `samDesired` in `sub_504DD0`.
pub const KEY_ALL_ACCESS: u32 = 0x000F_003F;

/// `sub_504DD0` (0x00504DD0): zero a 260-byte buffer, query
/// `RegOpenKeyExA(HKEY_CURRENT_USER, key, 0, 0xF003F, &hkey)` and, when that
/// succeeds, read the `"Desktop"` string value into the same buffer with
/// `cbData = 260`.  Returns the buffer pointer in the original, so the
/// Rust signature simply returns the buffer.
pub fn sub_504dd0<'a>(
    buffer: &'a mut [u8; 260],
    key_name: &str,
    value_name: &str,
    mut reg_open: impl FnMut(i32, &str, u32, u32, &mut i32) -> i32,
    mut reg_query: impl FnMut(i32, &str, &mut [u8; 260], &mut u32) -> i32,
) -> &'a mut [u8; 260] {
    buffer.fill(0);
    let mut cb_data: u32 = 260;
    let mut hkey = 0i32;
    if reg_open(HKEY_CURRENT_USER, key_name, 0, KEY_ALL_ACCESS, &mut hkey) == 0 {
        let _ = reg_query(hkey, value_name, buffer, &mut cb_data);
    }
    buffer
}

/// `sub_511370` (0x00511370): pass `(a1 == 0, a1 == 0)` to `sub_46CE10` and
/// then call `sub_4D1BC0()`.
pub fn sub_511370(a1: i32, mut set: impl FnMut(bool, bool), mut finish: impl FnMut()) {
    set(a1 == 0, a1 == 0);
    finish();
}

/// `sub_511660` (0x00511660): `sub_430CD0(sub_539120(a1))`, a float64 value
/// passed straight from one callee to the next.
pub fn sub_511660(
    a1: i32,
    angle: impl FnOnce(i32) -> f64,
    convert: impl FnOnce(f64) -> i32,
) -> i32 {
    convert(angle(a1))
}

/// `sub_517400` (0x00517400): set the busy flag, pull messages with
/// `sub_4E5420(&dword_8535E0, 0, this, v2)` until it returns 0, dispatch
/// `funcs_517431[v2[0]]` only when `v2[0] < 35`, then clear the busy flag and
/// return the last result.  A `Cell` models the global so the closures can
/// observe it while the loop runs.
pub fn sub_517400(
    running: &Cell<bool>,
    mut next_message: impl FnMut(&mut [i32; 22]) -> i32,
    mut dispatch: impl FnMut(i32),
) -> i32 {
    running.set(true);
    loop {
        let mut message = [0i32; 22];
        let result = next_message(&mut message);
        if result == 0 {
            running.set(false);
            return result;
        }
        if message[0] < 35 {
            dispatch(message[0]);
        }
    }
}

/// `sub_519100` (0x00519100): for `(in_addr)0xFFFFFFFF` skip `inet_ntoa` and
/// pass a null string to `sub_518FF0`; otherwise convert the address first.
pub fn sub_519100(
    address: u32,
    mut inet_ntoa: impl FnMut(u32) -> Option<&'static str>,
    mut consume: impl FnMut(Option<&'static str>) -> u32,
) -> u32 {
    let text = if address == u32::MAX {
        None
    } else {
        inet_ntoa(address)
    };
    consume(text)
}

/// `sub_51A230` (0x0051A230): clamp
/// `v6 = *(a2 + 20) + *(a2 + 28) - a1[5]` at zero, call `sub_539E60(a4, a3)`
/// then `sub_51A120(a1[4], v6 + a1[5], a1[7] - v6, a1[6])`.
pub fn sub_51a230(
    a1: &[i32; 8],
    a2_offset20: i32,
    a2_offset28: i32,
    a3: i32,
    a4: i32,
    mut prepare: impl FnMut(i32, i32),
    mut draw: impl FnMut(i32, i32, i32, i32) -> i32,
) -> i32 {
    let mut v6 = a2_offset20.wrapping_add(a2_offset28).wrapping_sub(a1[5]);
    if v6 < 0 {
        v6 = 0;
    }
    prepare(a4, a3);
    draw(a1[4], v6.wrapping_add(a1[5]), a1[7].wrapping_sub(v6), a1[6])
}

/// `sub_51E530` (0x0051E530): the caller supplies the four output words of
/// `sub_519FA0(hwnd, &v9, &v11, &v10, &v12)`; `v11` (second word) is the
/// divisor-640 scale.  Build the ten `sub_51DC70` arguments with every
/// product divided by 640 separately, in the original evaluation order.
pub fn sub_51e530(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    mut viewport: impl FnMut() -> [i32; 4],
    mut emit: impl FnMut([i32; 10]) -> i16,
) -> i16 {
    let v = viewport();
    let v11 = v[1];
    let x1 = v11.wrapping_mul(a1) / 640;
    let y2 = v11.wrapping_mul(a2) / 640;
    let x4 = v11.wrapping_mul(a4) / 640;
    let y3 = v11.wrapping_mul(a3) / 640;
    emit([
        x1,
        y2,
        y2,
        x4.wrapping_add(x1),
        x4.wrapping_add(x1),
        y3.wrapping_add(y2),
        x1,
        y3.wrapping_add(y2),
        a5,
        0,
    ])
}

/// `sub_522300` (0x00522300): allocate `13844 * (count + 1)` bytes and zero
/// the dwords at `+12` and `+16` of every 13844-byte record; return
/// `count + 1`.  `alloc` returns the allocation base and `store_zero` models
/// the two dword stores.
pub fn sub_522300(
    count: i32,
    mut alloc: impl FnMut(i32) -> usize,
    mut store_zero: impl FnMut(usize),
) -> i32 {
    let base = alloc(13844i32.wrapping_mul(count.wrapping_add(1)));
    let mut i = 0i32;
    loop {
        let result = count.wrapping_add(1);
        if result <= i {
            break;
        }
        store_zero((13844i32.wrapping_mul(i) + 12) as usize + base);
        store_zero((13844i32.wrapping_mul(i) + 16) as usize + base);
        i += 1;
    }
    count.wrapping_add(1)
}

/// `sub_529FD0` (0x00529FD0): reject more than 16 render targets (call the
/// fatal handler), store the 4 header words at a1[54..58], allocate
/// `a3 * 2 * a2` bytes for each target into a1[2*i + 18], call
/// `sub_544ED0(a6, a7)` and return `a5`.
pub fn sub_529fd0(
    a1: &mut [i32],
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    mut fatal: impl FnMut(),
    mut alloc: impl FnMut(i32) -> i32,
    mut prepare: impl FnMut(i32, i32),
) -> i32 {
    if a4 > 16 {
        fatal();
    }
    a1[54] = a2;
    a1[55] = a3;
    a1[56] = a4;
    a1[57] = 0;
    let count = a1[56];
    for i in 0..count {
        let size = a3.wrapping_mul(2).wrapping_mul(a2);
        a1[(2 * i + 18) as usize] = alloc(size);
    }
    prepare(a6, a7);
    a5
}

/// `sub_52CD00` (0x0052CD00): store `sub_55DB00()` into `*(a1 + 352)`; a
/// non-zero handle calls `sub_52D150`, a zero handle reports the stream open
/// failure with the name at `a1 + 92`.
pub fn sub_52cd00(
    slot: &mut i32,
    mut open: impl FnMut() -> i32,
    mut on_open: impl FnMut(),
    mut on_failure: impl FnMut(i32),
) {
    let handle = open();
    *slot = handle;
    if handle != 0 {
        on_open();
    } else {
        on_failure(92);
    }
}

/// `sub_52DA30` (0x0052DA30): resolve a stream with
/// `sub_52C700(a1, &v3, &v4)`; on failure call the error handler, otherwise
/// write `a2` to `*(v3 + 56)` and call `sub_55DE60` when `a2 != 0` and
/// `*(v3 + 40) == 1`.  The stream is modelled as a byte buffer and the lookup
/// closure returns the struct offset (`v3`).
pub fn sub_52da30(
    mem: &mut [u8],
    a2: i32,
    mut lookup: impl FnMut(&mut [u8]) -> Result<usize, ()>,
    mut on_error: impl FnMut(),
    mut on_enable: impl FnMut(),
) {
    match lookup(mem) {
        Ok(v3) => {
            write_i32(mem, v3 + 56, a2);
            if a2 != 0 && read_i32(mem, v3 + 40) == 1 {
                on_enable();
            }
        }
        Err(()) => on_error(),
    }
}

/// `sub_537A20` (0x00537A20): five `sub_5374F0` rectangle calls with the
/// fixed boundary colours `0xFF282828`, `0xFF727EB3` and `0xFF000000`.
pub fn sub_537a20(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    mut rect: impl FnMut(i32, i32, i32, i32, i32, i32) -> i16,
) -> i16 {
    const OUTER: i32 = -14_145_496; // 0xFF282828
    const INNER: i32 = -9_273_677; // 0xFF727EB3
    const BLACK: i32 = -16_777_216; // 0xFF000000
    rect(
        a1,
        a2,
        a3.wrapping_add(a2),
        a4.wrapping_add(a1),
        OUTER,
        OUTER,
    );
    rect(
        a1 - 1,
        a2 - 1,
        a3.wrapping_add(a2).wrapping_add(1),
        a1,
        INNER,
        INNER,
    );
    rect(
        a4.wrapping_add(a1),
        a2 - 1,
        a3.wrapping_add(a2).wrapping_add(1),
        a4.wrapping_add(a1).wrapping_add(1),
        BLACK,
        BLACK,
    );
    rect(
        a1 - 1,
        a2 - 1,
        a2,
        a4.wrapping_add(a1).wrapping_add(1),
        INNER,
        INNER,
    );
    rect(
        a1 - 1,
        a3.wrapping_add(a2),
        a3.wrapping_add(a2).wrapping_add(1),
        a4.wrapping_add(a1).wrapping_add(1),
        BLACK,
        BLACK,
    )
}

/// `sub_53C440` (0x0053C440): when `a1[0] != 0`, store `a1[1]` in
/// `dword_85356C` and dispatch selector 30 with that value, `a2` and the
/// fixed callback address `0x53C600`; always return 1.
pub fn sub_53c440(a1: [i32; 2], a2: i32, mut dispatch: impl FnMut(i32, i32, i32, i32)) -> i32 {
    if a1[0] != 0 {
        dispatch(30, a1[1], a2, 0x0053_C600);
    }
    1
}

/// `sub_53C600` (0x0053C600): when `a1 == 0` forward `(a2, a3)` to
/// `sub_4E52A0(&unk_8AF1B0, ...)`, otherwise return `a2` unchanged.
pub fn sub_53c600(a1: i32, a2: i32, a3: i32, mut forward: impl FnMut(i32, i32) -> i32) -> i32 {
    if a1 == 0 {
        forward(a2, a3)
    } else {
        a2
    }
}

fn table_lookup_field(
    selector: i32,
    table: &[i32; 16],
    mut resolve: impl FnMut(i32, i32, i32) -> usize,
    mut field_at_4: impl FnMut(usize) -> i32,
) -> i32 {
    let result = resolve(table[(selector & 0xF) as usize], 0, 0);
    if result != 0 {
        field_at_4(result)
    } else {
        0
    }
}

/// `sub_5458F0` (0x005458F0): index `dword_9E6C4C` by
/// `dword_5C3998 & 0xF`, call `sub_545470(entry, 0, 0)` and return the dword
/// at `+4` of a non-null result, otherwise zero.
pub fn sub_5458f0(
    selector: i32,
    table: &[i32; 16],
    resolve: impl FnMut(i32, i32, i32) -> usize,
    field_at_4: impl FnMut(usize) -> i32,
) -> i32 {
    table_lookup_field(selector, table, resolve, field_at_4)
}

/// `sub_545920` (0x00545920): same lookup as `sub_5458F0` but with the index
/// supplied in `al` (`a1 & 0xF`).
pub fn sub_545920(
    a1: i32,
    table: &[i32; 16],
    resolve: impl FnMut(i32, i32, i32) -> usize,
    field_at_4: impl FnMut(usize) -> i32,
) -> i32 {
    table_lookup_field(a1, table, resolve, field_at_4)
}

fn replace_byte1(value: i32, f: impl FnOnce(i32) -> i32) -> i32 {
    let byte1 = (value >> 8) & 0xFF;
    (value & !0xFF00) | ((f(byte1) & 0xFF) << 8)
}

/// `sub_54F3F0` (0x0054F3F0): send `a2` to `sub_550E30(flags - 1, 0, ..)`;
/// on success clear bits 0x48 of byte 1, send again; on success set bit 3
/// (when `a2 & 0x4000`) or bit 6, send again; if that succeeded too and
/// `flags > 1`, clear those bits again, set `flags = 1` and send selector 0.
pub fn sub_54f3f0(
    flags: &mut u8,
    dword_36: i32,
    a2: i32,
    mut send: impl FnMut(i32, i32, i32, i32) -> i32,
) -> i32 {
    let mut result = send(i32::from(*flags) - 1, 0, a2, dword_36);
    if result == 0 {
        let mut v7 = replace_byte1(a2, |b| b & 0xB7);
        result = send(i32::from(*flags) - 1, 0, v7, dword_36);
        if result == 0 {
            v7 = replace_byte1(v7, |b| if a2 & 0x4000 != 0 { b | 8 } else { b | 0x40 });
            result = send(i32::from(*flags) - 1, 0, v7, dword_36);
        }
        if result == 0 && *flags > 1 {
            v7 = replace_byte1(v7, |b| b & 0xB7);
            let v5 = dword_36;
            *flags = 1;
            return send(0, 0, v7, v5);
        }
    }
    result
}

/// `sub_566640` (0x00566640): disabled state returns `-10`; a failed
/// `sub_549CC4(a1)` lookup returns `-8`; otherwise consume the pointer read
/// from `*(v2 + 4)` and return 0.
pub fn sub_566640(
    enabled: bool,
    a1: u32,
    mut resolve: impl FnMut(u32) -> Option<usize>,
    mut fetch: impl FnMut(usize) -> i32,
    mut consume: impl FnMut(i32),
) -> i32 {
    if !enabled {
        return -10;
    }
    match resolve(a1) {
        None => -8,
        Some(v2) => {
            consume(fetch(v2));
            0
        }
    }
}

/// `sub_580600` (0x00580600): if the global flag is set, optionally register
/// the deferred callback (`dword_9E800C(37, 0) != 0`), call
/// `dword_9E7FD4(a3, a2)`, call `sub_54F100()` when `a1 != 0`, clear the flag
/// and always return 0.
pub fn sub_580600(
    active: &mut bool,
    a1: i32,
    a2: i32,
    a3: i32,
    mut query: impl FnMut(i32, i32) -> i32,
    mut install: impl FnMut(i32),
    mut set: impl FnMut(i32, i32),
    mut release: impl FnMut(),
) -> i32 {
    if *active {
        if query(37, 0) != 0 {
            install(0x0058_04A0);
        }
        set(a3, a2);
        if a1 != 0 {
            release();
        }
        *active = false;
    }
    0
}

/// `sub_5467E0` (0x005467E0): lazily initialize via `sub_546540(nullptr)`,
/// then compare the current thread with `*(a1 + 16)` when `a1 != 0`
/// (`a1 == -1` is always true), or with the initializer's thread id when
/// `a1 == 0`.
pub fn sub_5467e0(
    a1: i32,
    current_thread: u32,
    initialized: &mut bool,
    main_thread: &mut u32,
    mut init: impl FnMut() -> u32,
    read_thread: impl FnOnce(i32) -> u32,
) -> bool {
    if !*initialized {
        *main_thread = init();
        *initialized = true;
    }
    if a1 != 0 {
        a1 == -1 || current_thread == read_thread(a1)
    } else {
        current_thread == *main_thread
    }
}

/// `sub_525DC0` (0x00525DC0): when the slot is empty and `v4 = a2 + 3 >= 50`,
/// choose label 74 or `v4 / 10 + 43` using the decompiled three-global
/// precedence tree and call `sub_525B60(label, handle, 4)`.  Returns `None`
/// when the guard fails (the original returns the untouched pointer).
pub fn sub_525dc0(
    slot_empty: bool,
    a2: i32,
    dword_7c3dc0: u32,
    dword_7c3c10: i32,
    dword_7c3d70: i32,
    handle: i32,
    mut submit: impl FnMut(i32, i32, i32) -> i32,
) -> Option<i32> {
    let v4 = a2.wrapping_add(3);
    if !(slot_empty && v4 >= 50) {
        return None;
    }
    let first = v4 >= 210
        || (dword_7c3dc0 >= 2
            && (dword_7c3dc0 != 4 || dword_7c3c10 != 0)
            && (dword_7c3d70 != 0 || dword_7c3c10 != 0));
    let second = v4 >= 310
        || dword_7c3dc0 < 2
        || (dword_7c3dc0 == 4 && dword_7c3c10 == 0)
        || (dword_7c3d70 == 0 && dword_7c3c10 == 0);
    let label = if first && second { 74 } else { v4 / 10 + 43 };
    Some(submit(label, handle, 4))
}

/// `sub_548770` (0x00548770): take a token from `sub_5469B0()`, run the
/// registered callback (which lives in `dword_9E6D0C` and may clear itself)
/// and wait on the token for as long as the callback exists, then delay once
/// more, clear the token and return the delay result.
pub fn sub_548770(
    token: &mut u32,
    callback: &mut Option<u32>,
    mut get_token: impl FnMut() -> u32,
    mut invoke: impl FnMut(u32, &mut Option<u32>),
    mut sleep: impl FnMut(u32),
    mut delay: impl FnMut(u32) -> bool,
) -> bool {
    *token = get_token();
    while let Some(cb) = *callback {
        invoke(cb, callback);
        sleep(*token);
    }
    let result = delay(*token);
    *token = 0;
    result
}

fn read_i32(mem: &[u8], offset: usize) -> i32 {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&mem[offset..offset + 4]);
    i32::from_le_bytes(bytes)
}

fn write_i32(mem: &mut [u8], offset: usize, value: i32) {
    mem[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn sub_504dd0_opens_current_user_key_and_queries_desktop_into_the_buffer() {
        let mut buffer = [0xAAu8; 260];
        let mut opened = Vec::new();
        let mut queried = Vec::new();
        let mut cb_seen = 0u32;
        let out = sub_504dd0(
            &mut buffer,
            "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders",
            "Desktop",
            |hkey, key, options, access, out_hkey| {
                opened.push((hkey, key.to_owned(), options, access));
                *out_hkey = 0x101;
                0
            },
            |hkey, value, data, cb| {
                queried.push((hkey, value.to_owned()));
                cb_seen = *cb;
                data[0] = 0x41;
                data[1] = 0x42;
                *cb = 2;
                0
            },
        );
        assert_eq!(out[0], 0x41);
        assert_eq!(out[1], 0x42);
        assert_eq!(out[2], 0);
        assert_eq!(opened.len(), 1);
        assert_eq!(opened[0].0, HKEY_CURRENT_USER);
        assert_eq!(opened[0].2, 0);
        assert_eq!(opened[0].3, KEY_ALL_ACCESS);
        assert_eq!(queried, vec![(0x101, "Desktop".to_owned())]);
        assert_eq!(cb_seen, 260);

        // A failed RegOpenKeyExA skips the query and leaves a zeroed buffer.
        let mut buffer = [0xAAu8; 260];
        let mut query_called = false;
        sub_504dd0(
            &mut buffer,
            "k",
            "v",
            |_, _, _, _, _| 2,
            |_, _, _, _| {
                query_called = true;
                0
            },
        );
        assert!(!query_called);
        assert!(buffer.iter().all(|&b| b == 0));
    }

    #[test]
    fn sub_511370_passes_the_zero_predicate_twice_then_finishes() {
        let events = RefCell::new(Vec::new());
        sub_511370(
            0,
            |first, second| events.borrow_mut().push((first, second)),
            || events.borrow_mut().push((true, true)),
        );
        assert_eq!(*events.borrow(), vec![(true, true), (true, true)]);

        events.borrow_mut().clear();
        sub_511370(
            7,
            |first, second| events.borrow_mut().push((first, second)),
            || events.borrow_mut().push((false, true)),
        );
        assert_eq!(*events.borrow(), vec![(false, false), (false, true)]);
    }

    #[test]
    fn sub_511660_forwards_the_double_returned_by_sub_539120() {
        let mut received = 0.0f64;
        let result = sub_511660(
            0x1234,
            |_| 1.5,
            |v| {
                received = v;
                7
            },
        );
        assert_eq!(result, 7);
        assert_eq!(received.to_bits(), 0x3FF8_0000_0000_0000);

        // The argument reaches the first callee unchanged.
        let mut seen = 0;
        let _ = sub_511660(
            -5,
            |a| {
                seen = a;
                -2.25
            },
            |v| {
                assert_eq!(v.to_bits(), (-2.25f64).to_bits());
                0
            },
        );
        assert_eq!(seen, -5);
    }

    #[test]
    fn sub_517400_dispatches_only_message_ids_below_35_and_clears_running() {
        let mut queue =
            std::collections::VecDeque::from([(1i32, 3i32), (1, 34), (1, 35), (1, -1), (0, 99)]);
        let running = Cell::new(false);
        let seen = RefCell::new(Vec::new());
        let result = sub_517400(
            &running,
            |message| {
                let (result, id) = queue.pop_front().unwrap();
                message[0] = id;
                result
            },
            |id| seen.borrow_mut().push((id, running.get())),
        );
        assert_eq!(result, 0);
        assert_eq!(*seen.borrow(), vec![(3, true), (34, true), (-1, true)]);
        assert!(!running.get());

        // An empty queue leaves running clear and returns zero immediately.
        let result = sub_517400(&running, |_| 0, |_| panic!("no dispatch"));
        assert_eq!(result, 0);
        assert!(!running.get());
    }

    #[test]
    fn sub_519100_skips_inet_ntoa_for_the_broadcast_address() {
        let mut called = 0;
        let mut got = None;
        let result = sub_519100(
            0u32,
            |address| {
                called += 1;
                assert_eq!(address, 0);
                Some("0.0.0.0")
            },
            |text| {
                got = text;
                0x11
            },
        );
        assert_eq!((result, called, got), (0x11, 1, Some("0.0.0.0")));

        let mut called = 0;
        let mut got = Some("x");
        let result = sub_519100(
            u32::MAX,
            |_| {
                called += 1;
                Some("should not run")
            },
            |text| {
                got = text;
                0x22
            },
        );
        assert_eq!((result, called, got), (0x22, 0, None));
    }

    #[test]
    fn sub_51a230_clamps_the_scroll_delta_and_forwards_the_rectangle() {
        let a1 = [0, 0, 0, 0, 100, 50, 7, 300];
        let mut prepared = Vec::new();
        let mut drawn = None;
        let result = sub_51a230(
            &a1,
            40,
            20,
            0x33,
            0x44,
            |a4, a3| prepared.push((a4, a3)),
            |a, b, c, d| {
                drawn = Some((a, b, c, d));
                0x99
            },
        );
        assert_eq!(result, 0x99);
        assert_eq!(prepared, vec![(0x44, 0x33)]);
        // v6 = 40 + 20 - 50 = 10.
        assert_eq!(drawn, Some((100, 60, 290, 7)));

        // A negative unclamped value becomes zero before the draw call.
        let mut drawn = None;
        let result = sub_51a230(
            &a1,
            10,
            10,
            0,
            0,
            |_, _| {},
            |a, b, c, d| {
                drawn = Some((a, b, c, d));
                0
            },
        );
        assert_eq!(result, 0);
        assert_eq!(drawn, Some((100, 50, 300, 7)));
    }

    #[test]
    fn sub_51e530_builds_the_ten_split_rectangle_arguments_in_order() {
        let mut emitted = None;
        let result = sub_51e530(
            100,
            50,
            200,
            300,
            7,
            || [9, 1280, 8, 7],
            |args| {
                emitted = Some(args);
                0x1234
            },
        );
        assert_eq!(result, 0x1234);
        // 1280*x/640 = 2*x, each product is divided on its own.
        assert_eq!(
            emitted,
            Some([200, 100, 100, 800, 800, 500, 200, 500, 7, 0])
        );

        // Truncation toward zero and separate divisions:
        // 100*(-5)/640 == 0, 100*5/640 == 0.
        let mut emitted = None;
        let _ = sub_51e530(
            -5,
            5,
            6,
            -6,
            1,
            || [0, 100, 0, 0],
            |args| {
                emitted = Some(args);
                0
            },
        );
        assert_eq!(emitted, Some([0, 0, 0, 0, 0, 0, 0, 0, 1, 0]));

        // With 641 the divisions do not recombine before summing.
        let mut emitted = None;
        let _ = sub_51e530(
            100,
            50,
            200,
            300,
            0,
            || [0, 641, 0, 0],
            |args| {
                emitted = Some(args);
                0
            },
        );
        let s1 = 641 * 100 / 640; // 100
        let s2 = 641 * 50 / 640; // 50
        let s3 = 641 * 200 / 640; // 200
        let s4 = 641 * 300 / 640; // 300
        assert_eq!(
            emitted,
            Some([s1, s2, s2, s4 + s1, s4 + s1, s3 + s2, s1, s3 + s2, 0, 0])
        );
    }

    #[test]
    fn sub_522300_allocates_13844_byte_records_and_zeroes_offsets_12_and_16() {
        let mut alloc_arg = None;
        let mut stores = Vec::new();
        let result = sub_522300(
            1,
            |size| {
                alloc_arg = Some(size);
                0x1000
            },
            |addr| stores.push(addr),
        );
        assert_eq!(result, 2);
        assert_eq!(alloc_arg, Some(27688));
        assert_eq!(
            stores,
            vec![
                0x1000 + 12,
                0x1000 + 16,
                0x1000 + 13844 + 12,
                0x1000 + 13844 + 16
            ]
        );

        // A single record is handled as well.
        let mut stores = Vec::new();
        let result = sub_522300(
            0,
            |size| {
                assert_eq!(size, 13844);
                0x2000
            },
            |addr| stores.push(addr),
        );
        assert_eq!(result, 1);
        assert_eq!(stores, vec![0x2000 + 12, 0x2000 + 16]);
    }

    #[test]
    fn sub_529fd0_stores_render_target_sizes_and_rejects_more_than_16() {
        let mut a1 = vec![0i32; 64];
        let mut fatal = 0;
        let mut sizes = Vec::new();
        let mut prepared = None;
        let result = sub_529fd0(
            &mut a1,
            4,
            3,
            2,
            9,
            11,
            12,
            || fatal += 1,
            |size| {
                sizes.push(size);
                0x100 + sizes.len() as i32
            },
            |a6, a7| prepared = Some((a6, a7)),
        );
        assert_eq!(result, 9);
        assert_eq!(fatal, 0);
        // stride is a3 * 2 * a2 = 24 bytes.
        assert_eq!(sizes, vec![24, 24]);
        assert_eq!(&a1[54..58], &[4, 3, 2, 0]);
        assert_eq!(a1[18], 0x101);
        assert_eq!(a1[20], 0x102);
        assert_eq!(prepared, Some((11, 12)));

        // 17 render targets trip the fatal handler; the loop still runs 17 times.
        let mut a1 = vec![0i32; 64];
        let mut fatal = 0;
        let mut count = 0;
        let _ = sub_529fd0(
            &mut a1,
            2,
            3,
            17,
            0,
            0,
            0,
            || fatal += 1,
            |size| {
                assert_eq!(size, 12);
                count += 1;
                0
            },
            |_, _| {},
        );
        assert_eq!(fatal, 1);
        assert_eq!(count, 17);
        assert_eq!(&a1[54..58], &[2, 3, 17, 0]);
    }

    #[test]
    fn sub_52cd00_stores_the_open_result_and_reports_failure_with_offset_92() {
        let mut slot = 0;
        let mut opened = 0;
        let mut failed = Vec::new();
        sub_52cd00(
            &mut slot,
            || 0x1234,
            || opened += 1,
            |offset| failed.push(offset),
        );
        assert_eq!(slot, 0x1234);
        assert_eq!(opened, 1);
        assert!(failed.is_empty());

        let mut slot = 0x55;
        let mut failed = Vec::new();
        sub_52cd00(
            &mut slot,
            || 0,
            || panic!("no open callback"),
            |offset| failed.push(offset),
        );
        assert_eq!(slot, 0);
        assert_eq!(failed, vec![92]);
    }

    #[test]
    fn sub_52da30_writes_a2_at_offset_56_and_enables_only_when_offset_40_is_one() {
        let mut mem = vec![0u8; 128];
        write_i32(&mut mem, 16 + 40, 1);
        let mut errors = 0;
        let mut enables = 0;
        sub_52da30(&mut mem, 0x77, |_| Ok(16), || errors += 1, || enables += 1);
        assert_eq!(read_i32(&mem, 16 + 56), 0x77);
        assert_eq!((errors, enables), (0, 1));

        // a2 == 0 suppresses the enable call; a non-1 state likewise.
        let mut mem = vec![0u8; 128];
        write_i32(&mut mem, 16 + 40, 1);
        let mut enables = 0;
        sub_52da30(&mut mem, 0, |_| Ok(16), || panic!(), || enables += 1);
        assert_eq!(read_i32(&mem, 16 + 56), 0);
        assert_eq!(enables, 0);

        let mut mem = vec![0u8; 128];
        write_i32(&mut mem, 16 + 40, 2);
        let mut enables = 0;
        sub_52da30(&mut mem, 5, |_| Ok(16), || panic!(), || enables += 1);
        assert_eq!(read_i32(&mem, 16 + 56), 5);
        assert_eq!(enables, 0);

        let mut mem = vec![0u8; 128];
        let mut errors = 0;
        sub_52da30(&mut mem, 9, |_| Err(()), || errors += 1, || panic!());
        assert_eq!(errors, 1);
        assert!(mem.iter().all(|&b| b == 0));
    }

    #[test]
    fn sub_537a20_emits_five_rectangles_with_the_three_fixed_colours() {
        let mut calls = Vec::new();
        let result = sub_537a20(10, 20, 30, 40, |x1, y1, x2, y2, c1, c2| {
            calls.push((x1, y1, x2, y2, c1, c2));
            calls.len() as i16
        });
        assert_eq!(result, 5);
        assert_eq!(
            calls,
            vec![
                (10, 20, 50, 50, -14_145_496, -14_145_496),
                (9, 19, 51, 10, -9_273_677, -9_273_677),
                (50, 19, 51, 51, -16_777_216, -16_777_216),
                (9, 19, 20, 51, -9_273_677, -9_273_677),
                (9, 50, 51, 51, -16_777_216, -16_777_216),
            ]
        );
        // Signed values match the uint32 colour literals in the C body.
        assert_eq!(-14_145_496i32 as u32, 0xFF28_2828);
        assert_eq!(-9_273_677i32 as u32, 0xFF72_7EB3);
        assert_eq!(-16_777_216i32 as u32, 0xFF00_0000);
    }

    #[test]
    fn sub_53c440_dispatches_selector_30_with_the_fixed_callback() {
        let mut got = Vec::new();
        let result = sub_53c440([1, 0x55], 0x66, |selector, value, ctx, cb| {
            got.push((selector, value, ctx, cb))
        });
        assert_eq!(result, 1);
        assert_eq!(got, vec![(30, 0x55, 0x66, 0x0053_C600)]);

        // Zero first word: still returns 1 but does not dispatch.
        got.clear();
        let result = sub_53c440([0, 0x55], 0x66, |_, _, _, _| got.push((0, 0, 0, 0)));
        assert_eq!(result, 1);
        assert!(got.is_empty());
    }

    #[test]
    fn sub_53c600_forwards_only_when_a1_is_zero() {
        let mut args = None;
        let result = sub_53c600(0, 0xAA, 0xBB, |a2, a3| {
            args = Some((a2, a3));
            0x77
        });
        assert_eq!(result, 0x77);
        assert_eq!(args, Some((0xAA, 0xBB)));

        let result = sub_53c600(5, 0xAA, 0xBB, |_, _| panic!("not forwarded"));
        assert_eq!(result, 0xAA);
    }

    #[test]
    fn sub_5458f0_and_sub_545920_mask_the_selector_to_four_bits_and_read_field_4() {
        let mut table = [0i32; 16];
        for (i, slot) in table.iter_mut().enumerate() {
            *slot = 0x100 + i as i32;
        }
        let mut resolve_args = None;
        let mut field_handles = Vec::new();
        let result = sub_5458f0(
            0x12,
            &table,
            |entry, a, b| {
                resolve_args = Some((entry, a, b));
                0x2000
            },
            |handle| {
                field_handles.push(handle);
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(resolve_args, Some((0x102, 0, 0)));
        assert_eq!(field_handles, vec![0x2000]);

        // The char argument uses the same low-nibble mask; 0xF0 -> slot 0.
        let mut field_handles = Vec::new();
        let result = sub_545920(
            -1,
            &table,
            |entry, a, b| {
                assert_eq!((entry, a, b), (0x10F, 0, 0));
                0x3000
            },
            |handle| {
                field_handles.push(handle);
                0x88
            },
        );
        assert_eq!(result, 0x88);
        assert_eq!(field_handles, vec![0x3000]);

        // A zero handle returns zero and never reads the +4 field.
        let result = sub_5458f0(3, &table, |_, _, _| 0, |_| panic!("must not read"));
        assert_eq!(result, 0);
    }

    #[test]
    fn sub_54f3f0_rewrites_byte1_flags_in_the_four_send_sequence() {
        let mut flags = 3u8;
        let mut sent = Vec::new();
        let result = sub_54f3f0(&mut flags, 0xABCD, 0x1234_5678, |a, b, c, d| {
            sent.push((a, b, c, d));
            if sent.len() == 4 {
                0x999
            } else {
                0
            }
        });
        assert_eq!(result, 0x999);
        assert_eq!(flags, 1);
        assert_eq!(
            sent,
            vec![
                (2, 0, 0x1234_5678, 0xABCD),
                (2, 0, 0x1234_1678, 0xABCD),
                (2, 0, 0x1234_1E78, 0xABCD),
                (0, 0, 0x1234_1678, 0xABCD),
            ]
        );

        // Without the 0x4000 input bit the third send sets bit 6 instead.
        let mut flags = 2u8;
        let mut sent = Vec::new();
        let result = sub_54f3f0(&mut flags, 0x10, 0x0000_1234, |a, b, c, d| {
            sent.push((a, b, c, d));
            0
        });
        assert_eq!(result, 0);
        assert_eq!(flags, 1);
        assert_eq!(
            sent,
            vec![
                (1, 0, 0x0000_1234, 0x10),
                (1, 0, 0x0000_1234, 0x10),
                (1, 0, 0x0000_5234, 0x10),
                (0, 0, 0x0000_1234, 0x10),
            ]
        );

        // First send failure returns immediately and leaves the flag alone.
        let mut flags = 3u8;
        let mut count = 0;
        let result = sub_54f3f0(&mut flags, 1, 2, |_, _, _, _| {
            count += 1;
            5
        });
        assert_eq!(result, 5);
        assert_eq!(count, 1);
        assert_eq!(flags, 3);

        // Third send failure stops before the flag is reset.
        let mut flags = 3u8;
        let mut count = 0;
        let result = sub_54f3f0(&mut flags, 1, 2, |_, _, _, _| {
            count += 1;
            if count == 3 {
                8
            } else {
                0
            }
        });
        assert_eq!(result, 8);
        assert_eq!(count, 3);
        assert_eq!(flags, 3);
    }

    #[test]
    fn sub_566640_returns_the_ten_and_eight_status_codes_before_consuming() {
        let mut calls = 0;
        let mut consumed = Vec::new();
        let result = sub_566640(
            true,
            0x20,
            |_| Some(0x40),
            |_| 0x555,
            |v| {
                calls += 1;
                consumed.push(v);
            },
        );
        assert_eq!(result, 0);
        assert_eq!((calls, consumed), (1, vec![0x555]));

        let mut called = false;
        let result = sub_566640(
            false,
            0x20,
            |_| {
                called = true;
                Some(0x40)
            },
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, -10);
        assert!(!called);

        let result = sub_566640(true, 0x20, |_| None, |_| panic!(), |_| panic!());
        assert_eq!(result, -8);
    }

    #[test]
    fn sub_580600_runs_the_guarded_cleanup_once_and_zeroes_the_flag() {
        let mut active = true;
        let mut queries = Vec::new();
        let mut installed = Vec::new();
        let mut sets = Vec::new();
        let mut released = 0;
        let result = sub_580600(
            &mut active,
            1,
            0x22,
            0x33,
            |a, b| {
                queries.push((a, b));
                1
            },
            |cb| installed.push(cb),
            |a, b| sets.push((a, b)),
            || released += 1,
        );
        assert_eq!(result, 0);
        assert!(!active);
        assert_eq!(queries, vec![(37, 0)]);
        assert_eq!(installed, vec![0x0058_04A0]);
        assert_eq!(sets, vec![(0x33, 0x22)]);
        assert_eq!(released, 1);

        // Flag already clear: nothing runs at all.
        let mut active = false;
        let result = sub_580600(
            &mut active,
            1,
            2,
            3,
            |_, _| panic!("not queried"),
            |_| panic!(),
            |_, _| panic!(),
            || panic!(),
        );
        assert_eq!(result, 0);

        // Query returns zero and a1 == 0: no install, no release.
        let mut active = true;
        let mut sets = 0;
        let result = sub_580600(
            &mut active,
            0,
            7,
            8,
            |_, _| 0,
            |_| panic!(),
            |_, _| sets += 1,
            || panic!(),
        );
        assert_eq!(result, 0);
        assert!(!active);
        assert_eq!(sets, 1);
    }

    #[test]
    fn sub_5467e0_compares_the_current_thread_against_the_lazy_initialized_id() {
        let mut initialized = false;
        let mut main_thread = 0;
        let mut init_calls = 0;
        let result = sub_5467e0(
            0,
            0x55,
            &mut initialized,
            &mut main_thread,
            || {
                init_calls += 1;
                0x55
            },
            |_| panic!("no read for a1 == 0"),
        );
        assert!(result);
        assert!(initialized);
        assert_eq!(main_thread, 0x55);
        assert_eq!(init_calls, 1);

        // Already initialized: no second init.
        assert!(!sub_5467e0(
            0,
            0x56,
            &mut initialized,
            &mut main_thread,
            || {
                init_calls += 1;
                0
            },
            |_| panic!(),
        ));
        assert_eq!(init_calls, 1);

        // a1 == -1 is always true and does not read the object.
        assert!(sub_5467e0(
            -1,
            0,
            &mut initialized,
            &mut main_thread,
            || 0,
            |_| panic!(),
        ));

        let mut initialized = true;
        let mut main_thread = 0;
        assert!(sub_5467e0(
            0x100,
            0x77,
            &mut initialized,
            &mut main_thread,
            || 0,
            |obj| {
                assert_eq!(obj, 0x100);
                0x77
            },
        ));
        assert!(!sub_5467e0(
            0x100,
            0x78,
            &mut initialized,
            &mut main_thread,
            || 0,
            |_| 0x77,
        ));
    }

    #[test]
    fn sub_525dc0_selects_label_74_or_the_scaled_label_with_the_decompiled_tree() {
        fn label(a2: i32, d: u32, c10: i32, c70: i32, slot_empty: bool) -> Option<i32> {
            let mut got = None;
            let r = sub_525dc0(slot_empty, a2, d, c10, c70, 0xABC, |v3, handle, four| {
                got = Some((v3, handle, four));
                v3
            });
            if r.is_some() {
                assert_eq!(got.map(|(_, h, f)| (h, f)), Some((0xABC, 4)));
            } else {
                assert!(got.is_none());
            }
            r
        }
        // v4 = a2 + 3.
        assert_eq!(label(46, 0, 0, 0, true), None); // v4 = 49 < 50
        assert_eq!(label(47, 0, 0, 0, false), None); // empty slot required
        assert_eq!(label(47, 0, 0, 0, true), Some(48)); // 50/10 + 43
        assert_eq!(label(206, 0, 0, 0, true), Some(63)); // 209 -> 20 + 43
        assert_eq!(label(207, 0, 0, 0, true), Some(74)); // v4 = 210, dword < 2
        assert_eq!(label(207, 2, 5, 1, true), Some(64)); // 210/10 + 43
        assert_eq!(label(307, 0, 0, 0, true), Some(74)); // v4 = 310
        assert_eq!(label(307, 3, 0, 1, true), Some(74));

        // In the 210..309 band the dword conditions decide.
        assert_eq!(label(247, 1, 0, 0, true), Some(74)); // dword < 2
        assert_eq!(label(247, 2, 5, 1, true), Some(68)); // 250/10 + 43
        assert_eq!(label(247, 2, 5, 0, true), Some(68));
        assert_eq!(label(247, 2, 0, 1, true), Some(68));
        assert_eq!(label(247, 2, 0, 0, true), Some(74)); // c70 == 0 && c10 == 0
        assert_eq!(label(247, 4, 1, 0, true), Some(68));
        assert_eq!(label(247, 4, 0, 1, true), Some(74)); // dword == 4 && c10 == 0
        assert_eq!(label(247, 0xFFFF_FFFF, 0, 0, true), Some(74)); // c70 == 0 && c10 == 0
        assert_eq!(label(247, 4, 0, 0, true), Some(74));
    }

    #[test]
    fn sub_548770_runs_the_callback_until_it_clears_itself_then_delays_once() {
        let mut token = 0xAAu32;
        let mut callback = Some(5u32);
        let mut tokens = Vec::new();
        let sleeps = RefCell::new(Vec::new());
        let result = sub_548770(
            &mut token,
            &mut callback,
            || {
                tokens.push(1);
                0x10
            },
            |cb, slot| {
                assert_eq!(cb, 5);
                sleeps.borrow_mut().push(("invoke", cb));
                *slot = None;
            },
            |t| sleeps.borrow_mut().push(("sleep", t)),
            |t| {
                assert_eq!(t, 0x10);
                true
            },
        );
        assert!(result);
        assert_eq!(token, 0);
        assert!(callback.is_none());
        assert_eq!(tokens, vec![1]);
        assert_eq!(*sleeps.borrow(), vec![("invoke", 5), ("sleep", 0x10)]);

        // No callback: only the final delay runs, and false propagates.
        let mut token = 0xBB;
        let mut callback = None;
        let mut sleeps = 0;
        let result = sub_548770(
            &mut token,
            &mut callback,
            || 0x20,
            |_, _| panic!("no callback to invoke"),
            |_| sleeps += 1,
            |t| {
                assert_eq!(t, 0x20);
                false
            },
        );
        assert!(!result);
        assert_eq!(token, 0);
        assert_eq!(sleeps, 0);
    }
}

/// Shared body of the TAPI lazy-binding wrappers:
/// `if (slot != 0 || (result = resolve(slot)) == 0) { result = 0x80000049;
/// if (slot != -1) return invoke(slot); } else slot = -1; return result;`
fn tapi_lazy_bind(
    slot: &mut i32,
    mut resolve: impl FnMut(&mut i32) -> i32,
    mut invoke: impl FnMut(i32) -> i32,
) -> i32 {
    let mut result = 0;
    let available = *slot != 0 || {
        result = resolve(slot);
        result == 0
    };
    if available {
        result = LINE_E_UNEXPECTED;
        if *slot != -1 {
            return invoke(*slot);
        }
    } else {
        *slot = -1;
    }
    result
}

/// `sub_58A084` (0x0058A084): four-argument TAPI lazy wrapper for
/// `dword_5CAB78` / `aLinecompleteca`.
pub fn sub_58a084(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4))
}

/// `sub_58A0D3` (0x0058A0D3): four-argument TAPI lazy wrapper for
/// `dword_5CAB7C` / `aLinecompletetr`.
pub fn sub_58a0d3(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4))
}

/// `sub_58A38C` (0x0058A38C): five-argument TAPI lazy wrapper for
/// `dword_5CABA0` / `aLinedevspecifi`.
pub fn sub_58a38c(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5))
}

/// `sub_58A3DE` (0x0058A3DE): four-argument TAPI lazy wrapper for
/// `dword_5CABA4` / `aLinedevspecifi_0`.
pub fn sub_58a3de(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4))
}

/// `sub_58A559` (0x0058A559): seven-argument TAPI lazy wrapper for
/// `dword_5CABB8` / `aLineforward`.
pub fn sub_58a559(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| {
        call(target, a1, a2, a3, a4, a5, a6, a7)
    })
}

/// `sub_58A5B1` (0x0058A5B1): seven-argument TAPI lazy wrapper for
/// `dword_5CABBC` / `aLineforwarda`.
pub fn sub_58a5b1(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| {
        call(target, a1, a2, a3, a4, a5, a6, a7)
    })
}

/// `sub_58A609` (0x0058A609): seven-argument TAPI lazy wrapper for
/// `dword_5CABC0` / `aLineforwardw`.
pub fn sub_58a609(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| {
        call(target, a1, a2, a3, a4, a5, a6, a7)
    })
}

/// `sub_58A661` (0x0058A661): seven-argument TAPI lazy wrapper for
/// `dword_5CABC4` / `aLinegatherdigi`.
pub fn sub_58a661(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| {
        call(target, a1, a2, a3, a4, a5, a6, a7)
    })
}

/// `sub_58A6B9` (0x0058A6B9): seven-argument TAPI lazy wrapper for
/// `dword_5CABC8` / `aLinegatherdigi_0`.
pub fn sub_58a6b9(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| {
        call(target, a1, a2, a3, a4, a5, a6, a7)
    })
}

/// `sub_58A711` (0x0058A711): seven-argument TAPI lazy wrapper for
/// `dword_5CABCC` / `aLinegatherdigi_1`.
pub fn sub_58a711(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| {
        call(target, a1, a2, a3, a4, a5, a6, a7)
    })
}

/// `sub_58A7B8` (0x0058A7B8): four-argument TAPI lazy wrapper for
/// `dword_5CABD4` / `aLinegeneratedi_0`.
pub fn sub_58a7b8(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4))
}

/// `sub_58A807` (0x0058A807): four-argument TAPI lazy wrapper for
/// `dword_5CABD8` / `aLinegeneratedi_1`.
pub fn sub_58a807(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4))
}

/// `sub_58A856` (0x0058A856): five-argument TAPI lazy wrapper for
/// `dword_5CABDC` / `aLinegenerateto`.
pub fn sub_58a856(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5))
}

/// `sub_58A8A8` (0x0058A8A8): six-argument TAPI lazy wrapper for
/// `dword_5CABE0` / `aLinegetaddress`.
pub fn sub_58a8a8(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

/// `sub_58A8FD` (0x0058A8FD): six-argument TAPI lazy wrapper for
/// `dword_5CABE4` / `aLinegetaddress_0`.
pub fn sub_58a8fd(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

/// `sub_58A952` (0x0058A952): six-argument TAPI lazy wrapper for
/// `dword_5CABE8` / `aLinegetaddress_1`.
pub fn sub_58a952(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

/// `sub_58A9A7` (0x0058A9A7): five-argument TAPI lazy wrapper for
/// `dword_5CABEC` / `aLinegetaddress_2`.
pub fn sub_58a9a7(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5))
}

/// `sub_58A9F9` (0x0058A9F9): five-argument TAPI lazy wrapper for
/// `dword_5CABF0` / `aLinegetaddress_3`.
pub fn sub_58a9f9(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5))
}

/// `sub_58AA4B` (0x0058AA4B): five-argument TAPI lazy wrapper for
/// `dword_5CABF4` / `aLinegetaddress_4`.
pub fn sub_58aa4b(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5))
}

/// `sub_58AC14` (0x0058AC14): five-argument TAPI lazy wrapper for
/// `dword_5CAC0C` / `aLinegetagentca`.
pub fn sub_58ac14(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5))
}

/// `sub_58AC66` (0x0058AC66): five-argument TAPI lazy wrapper for
/// `dword_5CAC10` / `aLinegetagentca_0`.
pub fn sub_58ac66(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5))
}

/// `sub_58ADE4` (0x0058ADE4): six-argument TAPI lazy wrapper for
/// `dword_5CAC24` / `aLinegetappprio`.
pub fn sub_58ade4(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

/// `sub_58AE39` (0x0058AE39): six-argument TAPI lazy wrapper for
/// `dword_5CAC28` / `aLinegetappprio_0`.
pub fn sub_58ae39(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

/// `sub_58AE8E` (0x0058AE8E): six-argument TAPI lazy wrapper for
/// `dword_5CAC2C` / `aLinegetappprio_1`.
pub fn sub_58ae8e(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

#[cfg(test)]
mod retail_align_batch205_tapi_tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn tapi_wrappers_with_four_arguments_lazy_bind_cache_and_report_errors() {
        fn check(
            wrapper: impl Fn(
                i32,
                i32,
                i32,
                i32,
                &mut i32,
                &mut dyn FnMut(&mut i32) -> i32,
                &mut dyn FnMut(i32, i32, i32, i32, i32) -> i32,
            ) -> i32,
        ) {
            let resolver_calls = Cell::new(0u32);
            let got = std::cell::RefCell::new(None::<(i32, i32, i32, i32, i32)>);
            let mut slot = 0i32;
            let mut resolve = |s: &mut i32| {
                resolver_calls.set(resolver_calls.get() + 1);
                *s = 0x1234;
                0
            };
            let mut call = |t: i32, a1: i32, a2: i32, a3: i32, a4: i32| {
                *got.borrow_mut() = Some((t, a1, a2, a3, a4));
                0x77
            };
            let r = wrapper(1, 2, 3, 4, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x77);
            assert_eq!(slot, 0x1234);
            assert_eq!(resolver_calls.get(), 1);
            assert_eq!(*got.borrow(), Some((0x1234, 1, 2, 3, 4)));

            // Cached slot: the resolver is not called again.
            *got.borrow_mut() = None;
            let r = wrapper(6, 7, 8, 9, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x77);
            assert_eq!(resolver_calls.get(), 1);
            assert_eq!(*got.borrow(), Some((0x1234, 6, 7, 8, 9)));

            // A non-zero resolver result caches -1 and is returned.
            let mut slot = 0i32;
            let resolver_calls = Cell::new(0u32);
            let mut resolve = |_: &mut i32| {
                resolver_calls.set(resolver_calls.get() + 1);
                LINE_E_UNEXPECTED
            };
            let mut call =
                |_: i32, _: i32, _: i32, _: i32, _: i32| -> i32 { panic!("must not invoke") };
            let r = wrapper(1, 2, 3, 4, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, LINE_E_UNEXPECTED);
            assert_eq!(slot, -1);
            let r = wrapper(1, 2, 3, 4, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, LINE_E_UNEXPECTED);
            assert_eq!(resolver_calls.get(), 1);

            // A cached non-sentinel target is invoked directly.
            let mut slot = 0x4321i32;
            let mut resolve = |_: &mut i32| -> i32 { panic!("cached target") };
            let got = Cell::new(None::<(i32, i32, i32, i32, i32)>);
            let mut call = |t: i32, a1: i32, a2: i32, a3: i32, a4: i32| {
                got.set(Some((t, a1, a2, a3, a4)));
                0x88
            };
            let r = wrapper(9, 10, 11, 12, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x88);
            assert_eq!(got.get(), Some((0x4321, 9, 10, 11, 12)));
        }
        check(|a1, a2, a3, a4, slot, resolve, call| {
            sub_58a084(
                a1,
                a2,
                a3,
                a4,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4| call(t, a1, a2, a3, a4),
            )
        });
        check(|a1, a2, a3, a4, slot, resolve, call| {
            sub_58a0d3(
                a1,
                a2,
                a3,
                a4,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4| call(t, a1, a2, a3, a4),
            )
        });
        check(|a1, a2, a3, a4, slot, resolve, call| {
            sub_58a3de(
                a1,
                a2,
                a3,
                a4,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4| call(t, a1, a2, a3, a4),
            )
        });
        check(|a1, a2, a3, a4, slot, resolve, call| {
            sub_58a7b8(
                a1,
                a2,
                a3,
                a4,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4| call(t, a1, a2, a3, a4),
            )
        });
        check(|a1, a2, a3, a4, slot, resolve, call| {
            sub_58a807(
                a1,
                a2,
                a3,
                a4,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4| call(t, a1, a2, a3, a4),
            )
        });
    }

    #[test]
    fn tapi_wrappers_with_five_arguments_lazy_bind_cache_and_report_errors() {
        fn check(
            wrapper: impl Fn(
                i32,
                i32,
                i32,
                i32,
                i32,
                &mut i32,
                &mut dyn FnMut(&mut i32) -> i32,
                &mut dyn FnMut(i32, i32, i32, i32, i32, i32) -> i32,
            ) -> i32,
        ) {
            let resolver_calls = Cell::new(0u32);
            let got = std::cell::RefCell::new(None::<(i32, i32, i32, i32, i32, i32)>);
            let mut slot = 0i32;
            let mut resolve = |s: &mut i32| {
                resolver_calls.set(resolver_calls.get() + 1);
                *s = 0x1234;
                0
            };
            let mut call = |t: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32| {
                *got.borrow_mut() = Some((t, a1, a2, a3, a4, a5));
                0x77
            };
            let r = wrapper(1, 2, 3, 4, 5, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x77);
            assert_eq!(slot, 0x1234);
            assert_eq!(resolver_calls.get(), 1);
            assert_eq!(*got.borrow(), Some((0x1234, 1, 2, 3, 4, 5)));

            // Cached slot: the resolver is not called again.
            *got.borrow_mut() = None;
            let r = wrapper(6, 7, 8, 9, 10, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x77);
            assert_eq!(resolver_calls.get(), 1);
            assert_eq!(*got.borrow(), Some((0x1234, 6, 7, 8, 9, 10)));

            // A non-zero resolver result caches -1 and is returned.
            let mut slot = 0i32;
            let resolver_calls = Cell::new(0u32);
            let mut resolve = |_: &mut i32| {
                resolver_calls.set(resolver_calls.get() + 1);
                LINE_E_UNEXPECTED
            };
            let mut call = |_: i32, _: i32, _: i32, _: i32, _: i32, _: i32| -> i32 {
                panic!("must not invoke")
            };
            let r = wrapper(1, 2, 3, 4, 5, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, LINE_E_UNEXPECTED);
            assert_eq!(slot, -1);
            let r = wrapper(1, 2, 3, 4, 5, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, LINE_E_UNEXPECTED);
            assert_eq!(resolver_calls.get(), 1);

            // A cached non-sentinel target is invoked directly.
            let mut slot = 0x4321i32;
            let mut resolve = |_: &mut i32| -> i32 { panic!("cached target") };
            let got = Cell::new(None::<(i32, i32, i32, i32, i32, i32)>);
            let mut call = |t: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32| {
                got.set(Some((t, a1, a2, a3, a4, a5)));
                0x88
            };
            let r = wrapper(9, 10, 11, 12, 13, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x88);
            assert_eq!(got.get(), Some((0x4321, 9, 10, 11, 12, 13)));
        }
        check(|a1, a2, a3, a4, a5, slot, resolve, call| {
            sub_58a38c(
                a1,
                a2,
                a3,
                a4,
                a5,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5| call(t, a1, a2, a3, a4, a5),
            )
        });
        check(|a1, a2, a3, a4, a5, slot, resolve, call| {
            sub_58a856(
                a1,
                a2,
                a3,
                a4,
                a5,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5| call(t, a1, a2, a3, a4, a5),
            )
        });
        check(|a1, a2, a3, a4, a5, slot, resolve, call| {
            sub_58a9a7(
                a1,
                a2,
                a3,
                a4,
                a5,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5| call(t, a1, a2, a3, a4, a5),
            )
        });
        check(|a1, a2, a3, a4, a5, slot, resolve, call| {
            sub_58a9f9(
                a1,
                a2,
                a3,
                a4,
                a5,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5| call(t, a1, a2, a3, a4, a5),
            )
        });
        check(|a1, a2, a3, a4, a5, slot, resolve, call| {
            sub_58aa4b(
                a1,
                a2,
                a3,
                a4,
                a5,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5| call(t, a1, a2, a3, a4, a5),
            )
        });
        check(|a1, a2, a3, a4, a5, slot, resolve, call| {
            sub_58ac14(
                a1,
                a2,
                a3,
                a4,
                a5,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5| call(t, a1, a2, a3, a4, a5),
            )
        });
        check(|a1, a2, a3, a4, a5, slot, resolve, call| {
            sub_58ac66(
                a1,
                a2,
                a3,
                a4,
                a5,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5| call(t, a1, a2, a3, a4, a5),
            )
        });
    }

    #[test]
    fn tapi_wrappers_with_six_arguments_lazy_bind_cache_and_report_errors() {
        fn check(
            wrapper: impl Fn(
                i32,
                i32,
                i32,
                i32,
                i32,
                i32,
                &mut i32,
                &mut dyn FnMut(&mut i32) -> i32,
                &mut dyn FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
            ) -> i32,
        ) {
            let resolver_calls = Cell::new(0u32);
            let got = std::cell::RefCell::new(None::<(i32, i32, i32, i32, i32, i32, i32)>);
            let mut slot = 0i32;
            let mut resolve = |s: &mut i32| {
                resolver_calls.set(resolver_calls.get() + 1);
                *s = 0x1234;
                0
            };
            let mut call = |t: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32| {
                *got.borrow_mut() = Some((t, a1, a2, a3, a4, a5, a6));
                0x77
            };
            let r = wrapper(1, 2, 3, 4, 5, 6, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x77);
            assert_eq!(slot, 0x1234);
            assert_eq!(resolver_calls.get(), 1);
            assert_eq!(*got.borrow(), Some((0x1234, 1, 2, 3, 4, 5, 6)));

            // Cached slot: the resolver is not called again.
            *got.borrow_mut() = None;
            let r = wrapper(6, 7, 8, 9, 10, 11, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x77);
            assert_eq!(resolver_calls.get(), 1);
            assert_eq!(*got.borrow(), Some((0x1234, 6, 7, 8, 9, 10, 11)));

            // A non-zero resolver result caches -1 and is returned.
            let mut slot = 0i32;
            let resolver_calls = Cell::new(0u32);
            let mut resolve = |_: &mut i32| {
                resolver_calls.set(resolver_calls.get() + 1);
                LINE_E_UNEXPECTED
            };
            let mut call = |_: i32, _: i32, _: i32, _: i32, _: i32, _: i32, _: i32| -> i32 {
                panic!("must not invoke")
            };
            let r = wrapper(1, 2, 3, 4, 5, 6, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, LINE_E_UNEXPECTED);
            assert_eq!(slot, -1);
            let r = wrapper(1, 2, 3, 4, 5, 6, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, LINE_E_UNEXPECTED);
            assert_eq!(resolver_calls.get(), 1);

            // A cached non-sentinel target is invoked directly.
            let mut slot = 0x4321i32;
            let mut resolve = |_: &mut i32| -> i32 { panic!("cached target") };
            let got = Cell::new(None::<(i32, i32, i32, i32, i32, i32, i32)>);
            let mut call = |t: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32| {
                got.set(Some((t, a1, a2, a3, a4, a5, a6)));
                0x88
            };
            let r = wrapper(9, 10, 11, 12, 13, 14, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x88);
            assert_eq!(got.get(), Some((0x4321, 9, 10, 11, 12, 13, 14)));
        }
        check(|a1, a2, a3, a4, a5, a6, slot, resolve, call| {
            sub_58a8a8(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6| call(t, a1, a2, a3, a4, a5, a6),
            )
        });
        check(|a1, a2, a3, a4, a5, a6, slot, resolve, call| {
            sub_58a8fd(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6| call(t, a1, a2, a3, a4, a5, a6),
            )
        });
        check(|a1, a2, a3, a4, a5, a6, slot, resolve, call| {
            sub_58a952(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6| call(t, a1, a2, a3, a4, a5, a6),
            )
        });
        check(|a1, a2, a3, a4, a5, a6, slot, resolve, call| {
            sub_58ade4(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6| call(t, a1, a2, a3, a4, a5, a6),
            )
        });
        check(|a1, a2, a3, a4, a5, a6, slot, resolve, call| {
            sub_58ae39(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6| call(t, a1, a2, a3, a4, a5, a6),
            )
        });
        check(|a1, a2, a3, a4, a5, a6, slot, resolve, call| {
            sub_58ae8e(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6| call(t, a1, a2, a3, a4, a5, a6),
            )
        });
    }

    #[test]
    fn tapi_wrappers_with_seven_arguments_lazy_bind_cache_and_report_errors() {
        fn check(
            wrapper: impl Fn(
                i32,
                i32,
                i32,
                i32,
                i32,
                i32,
                i32,
                &mut i32,
                &mut dyn FnMut(&mut i32) -> i32,
                &mut dyn FnMut(i32, i32, i32, i32, i32, i32, i32, i32) -> i32,
            ) -> i32,
        ) {
            let resolver_calls = Cell::new(0u32);
            let got = std::cell::RefCell::new(None::<(i32, i32, i32, i32, i32, i32, i32, i32)>);
            let mut slot = 0i32;
            let mut resolve = |s: &mut i32| {
                resolver_calls.set(resolver_calls.get() + 1);
                *s = 0x1234;
                0
            };
            let mut call =
                |t: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32| {
                    *got.borrow_mut() = Some((t, a1, a2, a3, a4, a5, a6, a7));
                    0x77
                };
            let r = wrapper(1, 2, 3, 4, 5, 6, 7, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x77);
            assert_eq!(slot, 0x1234);
            assert_eq!(resolver_calls.get(), 1);
            assert_eq!(*got.borrow(), Some((0x1234, 1, 2, 3, 4, 5, 6, 7)));

            // Cached slot: the resolver is not called again.
            *got.borrow_mut() = None;
            let r = wrapper(6, 7, 8, 9, 10, 11, 12, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, 0x77);
            assert_eq!(resolver_calls.get(), 1);
            assert_eq!(*got.borrow(), Some((0x1234, 6, 7, 8, 9, 10, 11, 12)));

            // A non-zero resolver result caches -1 and is returned.
            let mut slot = 0i32;
            let resolver_calls = Cell::new(0u32);
            let mut resolve = |_: &mut i32| {
                resolver_calls.set(resolver_calls.get() + 1);
                LINE_E_UNEXPECTED
            };
            let mut call =
                |_: i32, _: i32, _: i32, _: i32, _: i32, _: i32, _: i32, _: i32| -> i32 {
                    panic!("must not invoke")
                };
            let r = wrapper(1, 2, 3, 4, 5, 6, 7, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, LINE_E_UNEXPECTED);
            assert_eq!(slot, -1);
            let r = wrapper(1, 2, 3, 4, 5, 6, 7, &mut slot, &mut resolve, &mut call);
            assert_eq!(r, LINE_E_UNEXPECTED);
            assert_eq!(resolver_calls.get(), 1);

            // A cached non-sentinel target is invoked directly.
            let mut slot = 0x4321i32;
            let mut resolve = |_: &mut i32| -> i32 { panic!("cached target") };
            let got = Cell::new(None::<(i32, i32, i32, i32, i32, i32, i32, i32)>);
            let mut call =
                |t: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32| {
                    got.set(Some((t, a1, a2, a3, a4, a5, a6, a7)));
                    0x88
                };
            let r = wrapper(
                9,
                10,
                11,
                12,
                13,
                14,
                15,
                &mut slot,
                &mut resolve,
                &mut call,
            );
            assert_eq!(r, 0x88);
            assert_eq!(got.get(), Some((0x4321, 9, 10, 11, 12, 13, 14, 15)));
        }
        check(|a1, a2, a3, a4, a5, a6, a7, slot, resolve, call| {
            sub_58a559(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                a7,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6, a7| call(t, a1, a2, a3, a4, a5, a6, a7),
            )
        });
        check(|a1, a2, a3, a4, a5, a6, a7, slot, resolve, call| {
            sub_58a5b1(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                a7,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6, a7| call(t, a1, a2, a3, a4, a5, a6, a7),
            )
        });
        check(|a1, a2, a3, a4, a5, a6, a7, slot, resolve, call| {
            sub_58a609(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                a7,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6, a7| call(t, a1, a2, a3, a4, a5, a6, a7),
            )
        });
        check(|a1, a2, a3, a4, a5, a6, a7, slot, resolve, call| {
            sub_58a661(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                a7,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6, a7| call(t, a1, a2, a3, a4, a5, a6, a7),
            )
        });
        check(|a1, a2, a3, a4, a5, a6, a7, slot, resolve, call| {
            sub_58a6b9(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                a7,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6, a7| call(t, a1, a2, a3, a4, a5, a6, a7),
            )
        });
        check(|a1, a2, a3, a4, a5, a6, a7, slot, resolve, call| {
            sub_58a711(
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                a7,
                slot,
                |s| resolve(s),
                |t, a1, a2, a3, a4, a5, a6, a7| call(t, a1, a2, a3, a4, a5, a6, a7),
            )
        });
    }
}
