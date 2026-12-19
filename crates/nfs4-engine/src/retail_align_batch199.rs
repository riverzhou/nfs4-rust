//! Retail 4.50 alignment batch 199 (`0x00500000..0x00590000`).
//!
//! Every entry below corresponds to a Hex-Rays output in `re/decompiled/all/`
//! for a function that was still `untouched`, non-library, non-thunk and
//! `decompiled_ok` in `docs/data/function_inventory.json` when this batch was
//! written.  External callees are represented as closures so the argument
//! order, table offsets, masked writes and return-value selection can be
//! asserted from the decompiled instructions alone.
//!
//! No screenshot, MAE or SSIM signal is used anywhere: every test is an
//! integer or bit-level check of constants taken from the decompiled body.

/// `sub_510850` (0x00510850): call `sub_545B30(a1)`; when a non-null state
/// pointer is given and its dword is non-zero, close it, clear the dword and
/// return the pointer value.  Otherwise return the lookup result.
pub fn sub_510850(
    a1: i32,
    a2: Option<(i32, &mut i32)>,
    lookup: impl FnOnce(i32) -> i32,
    mut fclose: impl FnMut(),
) -> i32 {
    let mut result = lookup(a1);
    if let Some((address, state)) = a2 {
        result = address;
        if *state != 0 {
            fclose();
            *state = 0;
            return address;
        }
    }
    result
}

/// `sub_511320` (0x00511320): three unconditional setup calls, two calls
/// gated by `mode == 2`, then return `sub_511270()`.
pub fn sub_511320(
    mode: i32,
    dword_829060: i32,
    dword_853b74: i32,
    mut step: impl FnMut(u8),
    tail: impl FnOnce() -> i16,
) -> i16 {
    step(1);
    step(2);
    step(3);
    if mode == 2 {
        if dword_829060 != 0 {
            step(4);
        }
        if dword_853b74 != 0 {
            step(5);
        }
    }
    tail()
}

/// `sub_517D70` (0x00517D70): notify with `field4`, then call the optional
/// object callback at `+84` with `(a1, 0)`; without a callback return `a1`.
pub fn sub_517d70(
    a1: i32,
    field4: i32,
    field84: i32,
    mut notify: impl FnMut(i32, i32, i32),
    mut callback: impl FnMut(i32, i32) -> i32,
) -> i32 {
    notify(field4, 0, 0);
    if field84 != 0 {
        return callback(a1, 0);
    }
    a1
}

#[inline]
fn gated_callback(
    gate: i32,
    object: i32,
    has_callback: bool,
    on_enabled: impl FnOnce(),
    callback: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    if gate != 0 {
        on_enabled();
        if has_callback {
            return callback(object, 0);
        }
    }
    object
}

/// `sub_518060` (0x00518060): `dword_853688 != 0` calls `dword_826050()`
/// and, when `object->field_84` is set, returns the callback answer.
pub fn sub_518060(
    gate: i32,
    object: i32,
    has_callback: bool,
    on_enabled: impl FnOnce(),
    callback: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    gated_callback(gate, object, has_callback, on_enabled, callback)
}

/// `sub_5183B0` (0x005183B0): same shape as `sub_518060` for the
/// `dword_85368C` gate and `dword_826054()` helper.
pub fn sub_5183b0(
    gate: i32,
    object: i32,
    has_callback: bool,
    on_enabled: impl FnOnce(),
    callback: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    gated_callback(gate, object, has_callback, on_enabled, callback)
}

/// `sub_5183F0` (0x005183F0): same shape as `sub_518060` for the
/// `dword_853690` gate and `dword_826054()` helper.
pub fn sub_5183f0(
    gate: i32,
    object: i32,
    has_callback: bool,
    on_enabled: impl FnOnce(),
    callback: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    gated_callback(gate, object, has_callback, on_enabled, callback)
}

/// `sub_518430` (0x00518430): when `dword_853690 != 0`, pass `*(object + 68)`
/// to `dword_825FEC` and then invoke the optional callback at `+84`.
pub fn sub_518430(
    gate: i32,
    object: i32,
    field68: i32,
    has_callback: bool,
    mut on_enabled: impl FnMut(i32),
    callback: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    if gate != 0 {
        on_enabled(field68);
        if has_callback {
            return callback(object, 0);
        }
    }
    object
}

/// `sub_518510` (0x00518510): with `dword_853694 == 0` call
/// `dword_825FF0(0)` and then the optional object callback; otherwise return
/// the object untouched.
pub fn sub_518510(
    gate: i32,
    object: i32,
    has_callback: bool,
    mut on_disabled: impl FnMut(i32),
    callback: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    if gate == 0 {
        on_disabled(0);
        if has_callback {
            return callback(object, 0);
        }
    }
    object
}

/// `sub_518F40` (0x00518F40): resolve `a3`; with `a6 <= 0xFA` dispatch to the
/// resolved object's slot +9 handler `(object, a5)`, else to the fallback
/// `sub_4FB880(0, a5)`.  For `a6 > 0xFA` return `a6` unchanged.
pub fn sub_518f40(
    a3: i32,
    a5: &[u8],
    a6: u16,
    lookup: impl FnOnce(i32) -> Option<usize>,
    mut handler: impl FnMut(usize, &[u8]) -> i32,
    mut fallback: impl FnMut(i32, &[u8]) -> i32,
) -> u16 {
    let resolved = lookup(a3);
    if a6 <= 0xFA {
        return match resolved {
            Some(object) => handler(object, a5) as u16,
            None => fallback(0, a5) as u16,
        };
    }
    a6
}

/// `sub_51A320` (0x0051A320): tail call `sub_539E60(a1, a2)`.
pub fn sub_51a320(a1: i32, a2: i32, call: impl FnOnce(i32, i32) -> i32) -> i32 {
    call(a1, a2)
}

/// `sub_52E300` (0x0052E300): on a successful `sub_52C700(a1, &v2, &v3)`
/// return `*(v3 + 8)`; on failure report `aStreamGettable` and return 0.
pub fn sub_52e300(
    parse: impl FnOnce() -> Option<(i32, i32)>,
    mut read: impl FnMut(i32) -> i32,
    mut on_error: impl FnMut(&str),
) -> i32 {
    match parse() {
        Some((_v2, v3)) => read(v3.wrapping_add(8)),
        None => {
            on_error("aStreamGettable");
            0
        }
    }
}

/// `sub_537910` (0x00537910): `sub_5374F0(a1, a2, a3 + a2, a4 + a1, a5, a5)`,
/// which itself expands to `sub_537150(a1, a2, a3 + a2, a4 + a1, a5, a5, a5, a5)`.
pub fn sub_537910(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    call: impl FnOnce([i32; 8]) -> i16,
) -> i16 {
    call([
        a1,
        a2,
        a3.wrapping_add(a2),
        a4.wrapping_add(a1),
        a5,
        a5,
        a5,
        a5,
    ])
}

/// `sub_53A6E0` (0x0053A6E0): reset the three network capability words; in
/// mode 2 fill them from probes 2/3/4 and pick state 2 or 1 when the current
/// state's entry is clear; otherwise set mode entry 0 and state 0.  Always
/// call `sub_53A9F0(a1)` and return 0.
pub fn sub_53a6e0(
    a1: i32,
    mode: i32,
    state: &mut i32,
    word_5c33ce: &mut u16,
    word_5c33d0: &mut u16,
    word_5c33cc: &mut [u16],
    mut probe: impl FnMut(i32) -> i32,
    mut tail: impl FnMut(i32),
) -> i32 {
    *word_5c33ce = 0;
    *word_5c33d0 = 0;
    word_5c33cc[0] = 0;
    if mode == 2 {
        *word_5c33ce = u16::from(probe(2) != 0);
        if probe(3) != 0 {
            *word_5c33d0 = 1;
        }
        if probe(4) != 0 {
            word_5c33cc[0] = 1;
        }
        let index = *state as usize;
        if word_5c33cc[index] == 0 {
            if *word_5c33d0 != 0 {
                *state = 2;
            } else {
                *state = 1;
            }
        }
    } else {
        word_5c33cc[0] = 1;
        *state = 0;
    }
    tail(a1);
    0
}

/// `sub_53AB90` (0x0053AB90): select the registration table and callback from
/// the current mode (`1` → `0x8AF1B0`/`0x53C440`, otherwise
/// `0x8AF090 + 288 * mode`/`0x53C370`), call `sub_4E5630(table, 0, 0, cb)`.
pub fn sub_53ab90(state: i32, mut register: impl FnMut(usize, i32, i32, usize)) -> i32 {
    let (table, callback) = if state == 1 {
        (0x8AF1B0usize, 0x53C440usize)
    } else {
        (
            0x8AF090usize.wrapping_add(288usize.wrapping_mul(state as usize)),
            0x53C370usize,
        )
    };
    register(table, 0, 0, callback);
    0
}

/// Derived sync configuration globals written by `sub_53E150`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SyncConfigState {
    /// `dword_5C37F0`
    pub dword_5c37f0: i32,
    /// High word of `dword_5C37DE`
    pub hiword_5c37de: u16,
    /// `dword_5C37EC`
    pub dword_5c37ec: bool,
    /// `dword_5C37E4`
    pub dword_5c37e4: i32,
    /// `dword_5C37E8`
    pub dword_5c37e8: i32,
}

/// `sub_53E150` (0x0053E150): default fields +88/+92 to 1, derive the enable
/// flag `(dword_8287C0 & 1) == 0 && hi != 2 && f0 != 4`, write `2 * hi` and
/// `180 * hi`, then call `sub_53DE60(0)`, `sub_53DE20()`, `sub_53DE40()`.
pub fn sub_53e150(
    field88: i32,
    field92: u16,
    dword_8287c0: i32,
    state: &mut SyncConfigState,
    mut first: impl FnMut(i32),
    mut second: impl FnMut(),
    mut third: impl FnMut(),
) {
    state.dword_5c37f0 = if field88 != 0 { field88 } else { 1 };
    state.hiword_5c37de = if field92 != 0 { field92 } else { 1 };
    let hi = i32::from(state.hiword_5c37de);
    state.dword_5c37ec = (dword_8287c0 & 1) == 0 && hi != 2 && state.dword_5c37f0 != 4;
    state.dword_5c37e4 = 2 * hi;
    state.dword_5c37e8 = 180 * hi;
    first(0);
    second();
    third();
}

/// `sub_542510` (0x00542510): tail call `sub_542610()`.
pub fn sub_542510(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_548DD8` (0x00548DD8): under the lock, a non-zero selector converts
/// `a2` and submits `(slot, converted)`; zero runs the fallback helper.
pub fn sub_548dd8(
    a1: i32,
    a2: i32,
    slot: i32,
    mut enter: impl FnMut(),
    mut leave: impl FnMut(),
    mut convert: impl FnMut(i32) -> i32,
    mut submit: impl FnMut(i32, i32),
    mut fallback: impl FnMut(),
) {
    enter();
    if a1 != 0 {
        let converted = convert(a2);
        submit(slot, converted);
    } else {
        fallback();
    }
    leave();
}

/// `sub_54C1F0` (0x0054C1F0): copy 16-bit units from the resolved source into
/// `out`: write the first byte, stop when it is zero, otherwise copy the
/// second byte and continue while that second byte is non-zero.  A missing
/// source writes `out[0] = 0` and reports failure.
pub fn sub_54c1f0<'a>(
    lookup: impl FnOnce(i32) -> Option<&'a [u8]>,
    a2: i32,
    out: &mut [u8],
) -> bool {
    let Some(source) = lookup(a2) else {
        out[0] = 0;
        return false;
    };
    let mut src = 0usize;
    let mut dst = 0usize;
    loop {
        let low = source[src];
        out[dst] = low;
        if low == 0 {
            break;
        }
        let high = source[src + 1];
        src += 2;
        out[dst + 1] = high;
        dst += 2;
        if high == 0 {
            break;
        }
    }
    true
}

/// `sub_54F290` (0x0054F290): centre a `(width, height)` window using
/// `GetSystemMetrics(0/1)` and forward `(left, top, height, width)` to
/// `sub_54F1C0`.
pub fn sub_54f290(
    width: i32,
    height: i32,
    mut metric: impl FnMut(i32) -> i32,
    place: impl FnOnce(i32, i32, i32, i32) -> i32,
) -> i32 {
    let top = (metric(1) - height) / 2;
    let screen_width = metric(0);
    place((screen_width - width) / 2, top, height, width)
}

/// State fields written by `sub_552A30`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SortedTableState {
    /// `*(a1 + 68)` — the element count
    pub at_68: u32,
    /// `*(a1 + 72)` — the array pointer
    pub at_72: usize,
}

/// `sub_552A30` (0x00552A30): run `sub_5529E0(array, count, comparator, 8)`;
/// when it reports 0 sort with `qsort_(array, count, comparator, 8)`.  Store
/// the array pointer at +72 and count at +68, then return
/// `sub_552550(a1, 7, 1)`.
pub fn sub_552a30(
    state: &mut SortedTableState,
    a1_addr: usize,
    a2: &mut [i32],
    a3: u32,
    mut is_sorted: impl FnMut(&mut [i32], u32, u32) -> i32,
    mut sort: impl FnMut(&mut [i32], u32, u32),
    mut tail: impl FnMut(usize, i32, i32) -> i32,
) -> i32 {
    if is_sorted(a2, a3, 8) == 0 {
        sort(a2, a3, 8);
    }
    state.at_72 = a2.as_mut_ptr() as usize;
    state.at_68 = a3;
    tail(a1_addr, 7, 1)
}

/// `sub_5552E0` (0x005552E0): tail call `sub_5552A0(a1, 1, a2)`.
pub fn sub_5552e0(a1: i32, a2: i32, call: impl FnOnce(i32, i32, i32) -> i32) -> i32 {
    call(a1, 1, a2)
}

/// `sub_556E90` (0x00556E90): tail call
/// `sub_54A2E0(a1, a2, a3, nullptr, 2)`.
pub fn sub_556e90(
    a1: u32,
    a2: i16,
    a3: i32,
    call: impl FnOnce(u32, i16, i32, usize, i32) -> i32,
) -> i32 {
    call(a1, a2, a3, 0, 2)
}

/// `sub_5561E0` (0x005561E0): when `dword_9EA9E4` is live, set
/// `dword_5C487C = 1`, delay, clean up the thread object when it is not the
/// current thread, release the object and null the global.
pub fn sub_5561e0(
    dword_9ea9e4: &mut usize,
    dword_5c487c: &mut i32,
    dword_5c4880: usize,
    dword_9ea9d0: &mut usize,
    mut delay: impl FnMut(usize),
    mut same_thread: impl FnMut(usize) -> bool,
    mut thread_cleanup: impl FnMut(usize),
    mut release: impl FnMut(usize),
) {
    if *dword_9ea9e4 != 0 {
        *dword_5c487c = 1;
        delay(dword_5c4880);
        if !same_thread(*dword_9ea9d0) {
            thread_cleanup(*dword_9ea9d0);
        }
        release(*dword_9ea9e4);
        *dword_9ea9e4 = 0;
    }
}

/// `sub_55A960` (0x0055A960): free a live library handle, clear it, call
/// `sub_573950()` and return `sub_573B40()`.
pub fn sub_55a960(
    dword_5c3d18: &mut usize,
    mut free_library: impl FnMut(usize),
    mut first: impl FnMut(),
    tail: impl FnOnce() -> i32,
) -> i32 {
    if *dword_5c3d18 != 0 {
        free_library(*dword_5c3d18);
    }
    *dword_5c3d18 = 0;
    first();
    tail()
}

/// `sub_55B000` (0x0055B000): zero gate returns 1; when the global object is
/// present run three helpers and return 1; otherwise tail-call
/// `sub_550CD0(&dword_9ED650)`.
pub fn sub_55b000(
    dword_5c44a4: i32,
    has_global: bool,
    mut first: impl FnMut(),
    mut second: impl FnMut(),
    mut third: impl FnMut(),
    tail: impl FnOnce(usize) -> i32,
) -> i32 {
    if dword_5c44a4 == 0 {
        return 1;
    }
    if has_global {
        first();
        second();
        third();
        return 1;
    }
    tail(0x9ED650)
}

/// `sub_5656D4` (0x005656D4): clear `(a2, 0)`, release the slot at
/// `0x9F55AC + 3556 * a1` with length 256, clear the slot byte and return 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_5656d4(
    a1: i32,
    a2: i32,
    slot: &mut u8,
    mut clear: impl FnMut(i32, i32),
    mut release: impl FnMut(usize, i32),
    mut before: impl FnMut(),
    mut after: impl FnMut(),
) -> i32 {
    let address = 0x9F55ACusize.wrapping_add(3556usize.wrapping_mul(a1 as usize));
    clear(a2, 0);
    release(address, 256);
    before();
    *slot = 0;
    after();
    0
}

/// `sub_56E120` (0x0056E120): lock `*(a1 + 24)`, replace `a3` with
/// `sub_56DDD0(a1, a2)` when `a2` is non-null, unlock and return the result.
pub fn sub_56e120(
    a1: usize,
    read_lock_at_24: impl FnOnce(usize) -> usize,
    a2: Option<usize>,
    a3: i32,
    mut lock: impl FnMut(usize),
    mut unlock: impl FnMut(usize),
    mut dispatch: impl FnMut(usize, usize) -> i32,
) -> i32 {
    let lock_ptr = read_lock_at_24(a1.wrapping_add(24));
    lock(lock_ptr);
    let result = match a2 {
        Some(value) => dispatch(a1, value),
        None => a3,
    };
    unlock(lock_ptr);
    result
}

/// `sub_56E480` (0x0056E480): lock `*(a1 + 24)`, create an entry from
/// `(a2, a3)`, insert it with `sub_56DDD0(a1, entry)`; a null entry or a
/// non-zero insert result returns the entry, a zero insert result returns null.
#[allow(clippy::too_many_arguments)]
pub fn sub_56e480(
    a1: usize,
    read_lock_at_24: impl FnOnce(usize) -> usize,
    a2: usize,
    a3: i32,
    mut lock: impl FnMut(usize),
    mut unlock: impl FnMut(usize),
    mut create: impl FnMut(usize, i32) -> Option<usize>,
    mut insert: impl FnMut(usize, usize) -> i32,
) -> Option<usize> {
    let lock_ptr = read_lock_at_24(a1.wrapping_add(24));
    lock(lock_ptr);
    let entry = create(a2, a3);
    let result = match entry {
        Some(value) => {
            if insert(a1, value) != 0 {
                Some(value)
            } else {
                None
            }
        }
        None => None,
    };
    unlock(lock_ptr);
    result
}

/// Header of the bucket returned by `sub_549CC4` for `sub_56EEA0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordBucket {
    /// `*(bucket + 0)` — base address of the first 44-byte record
    pub base: usize,
    /// `*(char *)(bucket + 22)` — signed record count
    pub count: i8,
}

/// `sub_56EEA0` (0x0056EEA0): for `a1 >= 0`, look up the bucket by low byte
/// and scan `count` records of 44 bytes; return the first record whose
/// dword at +4 equals `a1`, else null.
pub fn sub_56eea0(
    a1: i32,
    bucket_of: impl FnOnce(u8) -> Option<RecordBucket>,
    mut key_at: impl FnMut(usize) -> i32,
) -> Option<usize> {
    if a1 >= 0 {
        if let Some(bucket) = bucket_of(a1 as u8) {
            let mut offset = 0usize;
            let mut index = 0i32;
            while index < i32::from(bucket.count) {
                let entry = bucket.base.wrapping_add(offset);
                if key_at(entry.wrapping_add(4)) == a1 {
                    return Some(entry);
                }
                offset = offset.wrapping_add(44);
                index += 1;
            }
        }
    }
    None
}

/// `sub_568558` (0x00568558): install `sub_568500` in `dword_9E6DBC`; a zero
/// `byte_9EF370` returns `sub_568570()`, otherwise call `sub_568500(a2)`
/// and return 0.
pub fn sub_568558(
    a2: i32,
    byte_9ef370: u8,
    mut install: impl FnMut(usize),
    mut fallback: impl FnMut() -> i32,
    mut call: impl FnMut(i32),
) -> i32 {
    install(0x568500);
    if byte_9ef370 == 0 {
        return fallback();
    }
    call(a2);
    0
}

/// `sub_570760` (0x00570760): when `dword_9E6D50 - dword_5C763C < 0` call
/// `sub_570780()`, otherwise tail-call `Unlock(a1, a2, a3)`.
pub fn sub_570760(
    dword_9e6d50: i32,
    dword_5c763c: i32,
    mut fallback: impl FnMut() -> i32,
    mut unlock: impl FnMut(i32, i32, i32) -> i32,
    a1: i32,
    a2: i32,
    a3: i32,
) -> i32 {
    if dword_9e6d50.wrapping_sub(dword_5c763c) < 0 {
        fallback()
    } else {
        unlock(a1, a2, a3)
    }
}

/// `sub_587EC0` (0x00587EC0): scan all 32 table entries; for each non-null
/// entry apply `sub_564F18(*(int *)entry)` and return the first index whose
/// key equals `a1`; no match returns -1.
pub fn sub_587ec0(
    entries: &[Option<usize>; 32],
    mut key_of: impl FnMut(usize) -> i32,
    a1: i32,
) -> i32 {
    for (index, entry) in entries.iter().enumerate() {
        if let Some(pointer) = entry {
            if key_of(*pointer) == a1 {
                return index as i32;
            }
        }
    }
    -1
}

/// `sub_505FB0` (0x00505FB0): when `dword_8288B0 != 0`, set the ready flag
/// and create the resource with `(dword_5CF098[0], 16, dword_7C3D00, 64)`.
pub fn sub_505fb0(
    dword_8288b0: i32,
    dword_5cf098_0: i32,
    dword_7c3d00: i32,
    dword_8288b8: &mut i32,
    dword_828e50: &mut i32,
    create: impl FnOnce(i32, i32, i32, i32) -> i32,
) {
    if dword_8288b0 != 0 {
        *dword_8288b8 = 1;
        *dword_828e50 = create(dword_5cf098_0, 16, dword_7c3d00, 64);
    }
}

/// `sub_508C20` (0x00508C20): call `sub_4D1910(this)` then return
/// `sub_4F0080()`.
pub fn sub_508c20(this: i32, mut first: impl FnMut(i32), tail: impl FnOnce() -> i32) -> i32 {
    first(this);
    tail()
}

/// Error code returned by the TAPI lazy-binding wrappers while the function
/// pointer is unavailable (`0x80000049`).
pub const LINE_E_UNEXPECTED: i32 = -2_147_483_575;

/// `sub_58A041` (0x0058A041): one-argument TAPI lazy-binding wrapper.
///
/// If the cache is non-null, or the resolver returns success (0), call the
/// cached function; on resolver failure store -1 and return the resolver error.
pub fn sub_58a041(
    a1: i32,
    dword_5cab74: &mut i32,
    mut resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let mut result = 0;
    let available = *dword_5cab74 != 0 || {
        result = resolve(dword_5cab74);
        result == 0
    };
    if available {
        result = LINE_E_UNEXPECTED;
        if *dword_5cab74 != -1 {
            return call(*dword_5cab74, a1);
        }
    } else {
        *dword_5cab74 = -1;
    }
    result
}

/// `sub_58B52D` (0x0058B52D): two-argument TAPI lazy-binding wrapper.
pub fn sub_58b52d(
    a1: i32,
    a2: i32,
    dword_5cac84: &mut i32,
    mut resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    let mut result = 0;
    let available = *dword_5cac84 != 0 || {
        result = resolve(dword_5cac84);
        result == 0
    };
    if available {
        result = LINE_E_UNEXPECTED;
        if *dword_5cac84 != -1 {
            return call(*dword_5cac84, a1, a2);
        }
    } else {
        *dword_5cac84 = -1;
    }
    result
}

/// `sub_554070` (0x00554070): tail call `sub_553FB0(a1, 0)`.
pub fn sub_554070(a1: i32, call: impl FnOnce(i32, i32) -> i32) -> i32 {
    call(a1, 0)
}

/// `sub_554140` (0x00554140): tail call `sub_554080(a1, 0)`.
pub fn sub_554140(a1: i32, call: impl FnOnce(i32, i32) -> i32) -> i32 {
    call(a1, 0)
}

/// `sub_5701D0` (0x005701D0): `sub_56E170(a1 + 168)`.
pub fn sub_5701d0(a1: i32, call: impl FnOnce(i32) -> i32) -> i32 {
    call(a1.wrapping_add(168))
}

/// `sub_545C20` (0x00545C20): `sub_545990(nullptr, a1, dword_5C3998)`.
pub fn sub_545c20(
    a1: i32,
    dword_5c3998: i32,
    alloc: impl FnOnce(usize, i32, i32) -> usize,
) -> usize {
    alloc(0, a1, dword_5c3998)
}

/// `sub_557370` (0x00557370): `sub_56E540(this, sub_557350)`.
pub fn sub_557370(this: usize, call: impl FnOnce(usize, usize) -> i32) -> i32 {
    call(this, 0x557350)
}

/// `sub_56FEC0` (0x0056FEC0): `WSACleanup() == 0`.
pub fn sub_56fec0(mut cleanup: impl FnMut() -> i32) -> bool {
    cleanup() == 0
}

/// `sub_546790` (0x00546790): `SleepEx(a1, true)`.
pub fn sub_546790(a1: u32, mut sleep_ex: impl FnMut(u32, bool) -> u32) -> u32 {
    sleep_ex(a1, true)
}

/// `sub_503EF0` (0x00503EF0): `GetTickCount()`.
pub fn sub_503ef0(mut get_tick_count: impl FnMut() -> u32) -> u32 {
    get_tick_count()
}

/// `sub_546BA0` (0x00546BA0): `GetLastError()`.
pub fn sub_546ba0(mut get_last_error: impl FnMut() -> u32) -> u32 {
    get_last_error()
}

/// `sub_545C40` (0x00545C40): tail call `sub_545B30(a1)`.
pub fn sub_545c40(a1: i32, call: impl FnOnce(i32) -> i32) -> i32 {
    call(a1)
}

/// `sub_554300` (0x00554300): tail call `sub_554240(0, a1, a2)`.
pub fn sub_554300(a1: i32, a2: i32, call: impl FnOnce(i32, i32, i32) -> i32) -> i32 {
    call(0, a1, a2)
}

/// `sub_54A434` (0x0054A434): tail call `sub_54A150(a1, a2, a3, a4, 0, 0)`.
pub fn sub_54a434(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    call: impl FnOnce(i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    call(a1, a2, a3, a4, 0, 0)
}

/// `sub_55F2A0` (0x0055F2A0): call `sub_55F0E0()` and return 1.
pub fn sub_55f2a0(mut touch: impl FnMut()) -> i32 {
    touch();
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn sub_510850_closes_nonzero_state_and_returns_lookup() {
        let closes = Cell::new(0);
        let result = sub_510850(
            5,
            None,
            |a1| {
                assert_eq!(a1, 5);
                9
            },
            || closes.set(closes.get() + 1),
        );
        assert_eq!(result, 9);
        assert_eq!(closes.get(), 0);

        let mut state = 0x77;
        let result = sub_510850(
            5,
            Some((0x1234, &mut state)),
            |a1| {
                assert_eq!(a1, 5);
                9
            },
            || closes.set(closes.get() + 1),
        );
        assert_eq!(result, 0x1234);
        assert_eq!(state, 0);
        assert_eq!(closes.get(), 1);

        let mut state = 0;
        let result = sub_510850(
            5,
            Some((0x1234, &mut state)),
            |a1| {
                assert_eq!(a1, 5);
                9
            },
            || panic!("fclose must not run"),
        );
        assert_eq!(result, 0x1234);
        assert_eq!(state, 0);
    }

    #[test]
    fn sub_511320_runs_fixed_and_conditional_steps() {
        let log = RefCell::new(Vec::new());
        let result = sub_511320(2, 1, 1, |step| log.borrow_mut().push(step), || -2);
        assert_eq!(result, -2);
        assert_eq!(*log.borrow(), vec![1, 2, 3, 4, 5]);

        log.borrow_mut().clear();
        let result = sub_511320(1, 1, 1, |step| log.borrow_mut().push(step), || 7);
        assert_eq!(result, 7);
        assert_eq!(*log.borrow(), vec![1, 2, 3]);

        log.borrow_mut().clear();
        let result = sub_511320(2, 0, 1, |step| log.borrow_mut().push(step), || 8);
        assert_eq!(result, 8);
        assert_eq!(*log.borrow(), vec![1, 2, 3, 5]);
    }

    #[test]
    fn sub_517d70_notifies_then_invokes_optional_callback() {
        let notified = RefCell::new(Vec::new());
        let result = sub_517d70(
            0x77,
            0x88,
            0,
            |a, b, c| notified.borrow_mut().push((a, b, c)),
            |_, _| -> i32 { panic!("no callback") },
        );
        assert_eq!(result, 0x77);
        assert_eq!(*notified.borrow(), vec![(0x88, 0, 0)]);

        let called = RefCell::new(Vec::new());
        let result = sub_517d70(
            0x77,
            0x88,
            0x20,
            |_, _, _| {},
            |a, b| {
                called.borrow_mut().push((a, b));
                0x99
            },
        );
        assert_eq!(result, 0x99);
        assert_eq!(*called.borrow(), vec![(0x77, 0)]);
    }

    #[test]
    fn sub_518060_gated_callback_shapes() {
        let touched = Cell::new(0);
        let result = sub_518060(
            0,
            0x77,
            true,
            || touched.set(touched.get() + 1),
            |_, _| -> i32 { panic!("disabled") },
        );
        assert_eq!(result, 0x77);
        assert_eq!(touched.get(), 0);

        let result = sub_518060(
            1,
            0x77,
            false,
            || touched.set(touched.get() + 1),
            |_, _| -> i32 { panic!("no callback") },
        );
        assert_eq!(result, 0x77);
        assert_eq!(touched.get(), 1);

        let seen = Cell::new(0i64);
        let result = sub_518060(
            1,
            0x77,
            true,
            || touched.set(touched.get() + 1),
            |a, b| {
                seen.set(i64::from(a) * 1000 + i64::from(b));
                9
            },
        );
        assert_eq!(result, 9);
        assert_eq!(seen.get(), 119_000);
        assert_eq!(touched.get(), 2);

        let result = sub_5183b0(1, 0x88, true, || {}, |a, b| a * 10 + b);
        assert_eq!(result, 1360);
        let result = sub_5183f0(0, 0x89, true, || {}, |_, _| -> i32 { panic!("disabled") });
        assert_eq!(result, 0x89);
    }

    #[test]
    fn sub_518430_reads_field68_before_callback() {
        let log = RefCell::new(Vec::new());
        let result = sub_518430(
            0,
            0x77,
            0x55,
            true,
            |value| log.borrow_mut().push(value),
            |_, _| -> i32 { panic!("disabled") },
        );
        assert_eq!(result, 0x77);
        assert!(log.borrow().is_empty());

        let result = sub_518430(
            1,
            0x77,
            0x55,
            false,
            |value| log.borrow_mut().push(value),
            |_, _| -> i32 { panic!("no callback") },
        );
        assert_eq!(result, 0x77);
        assert_eq!(*log.borrow(), vec![0x55]);

        let seen = Cell::new(0);
        let result = sub_518430(
            1,
            0x77,
            0x55,
            true,
            |_| {},
            |a, b| {
                seen.set(a * 100 + b);
                0x123
            },
        );
        assert_eq!(result, 0x123);
        assert_eq!(seen.get(), 0x77 * 100);
    }

    #[test]
    fn sub_518510_touches_only_when_gate_is_zero() {
        let touched = Cell::new(0);
        let result = sub_518510(
            1,
            0x77,
            true,
            |value| touched.set(value),
            |_, _| -> i32 { panic!("gate is set") },
        );
        assert_eq!(result, 0x77);
        assert_eq!(touched.get(), 0);

        let result = sub_518510(
            0,
            0x77,
            false,
            |value| touched.set(value),
            |_, _| -> i32 { panic!("no callback") },
        );
        assert_eq!(result, 0x77);
        assert_eq!(touched.get(), 0);

        let seen = Cell::new(0);
        let result = sub_518510(
            0,
            0x77,
            true,
            |value| touched.set(value),
            |a, b| {
                seen.set(a * 100 + b);
                0x321
            },
        );
        assert_eq!(result, 0x321);
        assert_eq!(touched.get(), 0);
        assert_eq!(seen.get(), 0x77 * 100);
    }

    #[test]
    fn sub_518f40_dispatches_lookup_result_or_returns_a6() {
        let looked = Cell::new(false);
        let result = sub_518f40(
            0x31,
            b"abc",
            0xFB,
            |a3| {
                assert_eq!(a3, 0x31);
                looked.set(true);
                Some(0xABC)
            },
            |_, _| -> i32 { panic!("handler must not run") },
            |_, _| -> i32 { panic!("fallback must not run") },
        );
        assert!(looked.get());
        assert_eq!(result, 0xFB);

        let seen = Cell::new(0usize);
        let result = sub_518f40(
            0x31,
            b"abc",
            0xFA,
            |_| Some(0xABC),
            |object, data| {
                seen.set(object * 100 + data.len());
                0x1_2345
            },
            |_, _| -> i32 { panic!("handler exists") },
        );
        assert_eq!(result, 0x2345);
        assert_eq!(seen.get(), 0xABC * 100 + 3);

        let seen_fallback = Cell::new(0i32);
        let result = sub_518f40(
            0x31,
            b"abcd",
            0,
            |_| None,
            |_, _| -> i32 { panic!("no handler") },
            |object, data| {
                seen_fallback.set(object * 100 + data.len() as i32);
                7
            },
        );
        assert_eq!(result, 7);
        assert_eq!(seen_fallback.get(), 4);
    }

    #[test]
    fn sub_51a320_forwards_two_arguments() {
        let result = sub_51a320(4, 9, |a, b| {
            assert_eq!((a, b), (4, 9));
            0x55
        });
        assert_eq!(result, 0x55);
    }

    #[test]
    fn sub_52e300_reads_field8_from_v3_or_reports_error() {
        let result = sub_52e300(
            || Some((0x100, 0x2000)),
            |address| {
                assert_eq!(address, 0x2008);
                0x55
            },
            |_| panic!("no error"),
        );
        assert_eq!(result, 0x55);

        let reported = RefCell::new(Vec::new());
        let result = sub_52e300(
            || None,
            |_| -> i32 { panic!("no read on error") },
            |name| reported.borrow_mut().push(name.to_string()),
        );
        assert_eq!(result, 0);
        assert_eq!(reported.borrow().as_slice(), ["aStreamGettable"]);
    }

    #[test]
    fn sub_537910_rewrites_third_and_fourth_arguments() {
        let got = RefCell::new(Vec::new());
        let result = sub_537910(1, 2, 3, 4, 5, |args| {
            *got.borrow_mut() = args.to_vec();
            0x1234
        });
        assert_eq!(result, 0x1234);
        assert_eq!(*got.borrow(), vec![1, 2, 5, 5, 5, 5, 5, 5]);
    }

    #[test]
    fn sub_53a6e0_selects_network_mode_from_probe_bits() {
        let tail = RefCell::new(Vec::new());
        let mut state = 0;
        let mut ce = 9;
        let mut d0 = 9;
        let mut cc = [9, 0, 0];
        let result = sub_53a6e0(
            0x44,
            2,
            &mut state,
            &mut ce,
            &mut d0,
            &mut cc,
            |probe| match probe {
                2 => 1,
                3 => 1,
                4 => 0,
                other => panic!("unexpected probe {other}"),
            },
            |a1| tail.borrow_mut().push(a1),
        );
        assert_eq!(result, 0);
        assert_eq!(state, 2);
        assert_eq!(ce, 1);
        assert_eq!(d0, 1);
        assert_eq!(cc, [0, 0, 0]);
        assert_eq!(*tail.borrow(), vec![0x44]);

        state = 1;
        ce = 9;
        d0 = 9;
        cc = [9, 9, 9];
        let result = sub_53a6e0(
            0x45,
            2,
            &mut state,
            &mut ce,
            &mut d0,
            &mut cc,
            |probe| match probe {
                2 => 0,
                3 => 0,
                4 => 1,
                other => panic!("unexpected probe {other}"),
            },
            |_| {},
        );
        assert_eq!(result, 0);
        assert_eq!(state, 1);
        assert_eq!(ce, 0);
        assert_eq!(d0, 0);
        assert_eq!(cc, [1, 9, 9]);

        state = 5;
        ce = 9;
        d0 = 9;
        cc = [9, 9, 9];
        let result = sub_53a6e0(
            0x46,
            1,
            &mut state,
            &mut ce,
            &mut d0,
            &mut cc,
            |_| -> i32 { panic!("no probes outside mode 2") },
            |_| {},
        );
        assert_eq!(result, 0);
        assert_eq!(state, 0);
        assert_eq!(ce, 0);
        assert_eq!(d0, 0);
        assert_eq!(cc, [1, 9, 9]);
    }

    #[test]
    fn sub_53ab90_selects_table_and_callback_by_mode() {
        let log = RefCell::new(Vec::new());
        let result = sub_53ab90(1, |table, a, b, callback| {
            log.borrow_mut().push((table, a, b, callback))
        });
        assert_eq!(result, 0);
        assert_eq!(log.borrow()[0], (0x8AF1B0, 0, 0, 0x53C440));

        let result = sub_53ab90(2, |table, a, b, callback| {
            log.borrow_mut().push((table, a, b, callback))
        });
        assert_eq!(result, 0);
        assert_eq!(log.borrow()[1], (0x8AF2D0, 0, 0, 0x53C370));

        let result = sub_53ab90(0, |table, a, b, callback| {
            log.borrow_mut().push((table, a, b, callback))
        });
        assert_eq!(result, 0);
        assert_eq!(log.borrow()[2], (0x8AF090, 0, 0, 0x53C370));
    }

    #[test]
    fn sub_53e150_derives_sync_state_and_defaults() {
        let mut state = SyncConfigState::default();
        let log = RefCell::new(Vec::new());
        sub_53e150(
            8,
            3,
            0,
            &mut state,
            |value| log.borrow_mut().push(value),
            || log.borrow_mut().push(100),
            || log.borrow_mut().push(101),
        );
        assert_eq!(
            state,
            SyncConfigState {
                dword_5c37f0: 8,
                hiword_5c37de: 3,
                dword_5c37ec: true,
                dword_5c37e4: 6,
                dword_5c37e8: 540,
            }
        );
        assert_eq!(*log.borrow(), vec![0, 100, 101]);

        let mut state = SyncConfigState::default();
        sub_53e150(0, 0, 1, &mut state, |_| {}, || {}, || {});
        assert_eq!(
            state,
            SyncConfigState {
                dword_5c37f0: 1,
                hiword_5c37de: 1,
                dword_5c37ec: false,
                dword_5c37e4: 2,
                dword_5c37e8: 180,
            }
        );

        let mut state = SyncConfigState::default();
        sub_53e150(4, 2, 0, &mut state, |_| {}, || {}, || {});
        assert_eq!(state.dword_5c37ec, false);
        assert_eq!(state.dword_5c37e4, 4);
        assert_eq!(state.dword_5c37e8, 360);
    }

    #[test]
    fn sub_542510_forwards_tail() {
        let result = sub_542510(|| 0x55);
        assert_eq!(result, 0x55);
    }

    #[test]
    fn sub_548dd8_locks_and_submits_or_falls_back() {
        let log = RefCell::new(Vec::new());
        sub_548dd8(
            1,
            7,
            0x9E6D64,
            || log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
            |value| {
                assert_eq!(value, 7);
                70
            },
            |slot, value| {
                log.borrow_mut()
                    .push(i64::from(slot) * 256 + i64::from(value))
            },
            || log.borrow_mut().push(99),
        );
        assert_eq!(
            *log.borrow(),
            vec![1, 0x9E6D64 * 256 + 70, 2],
            "enter, submit(slot, 70), leave"
        );

        log.borrow_mut().clear();
        sub_548dd8(
            0,
            7,
            0x9E6D64,
            || log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
            |_| -> i32 { panic!("no conversion in fallback branch") },
            |_, _| panic!("no submit in fallback branch"),
            || log.borrow_mut().push(99),
        );
        assert_eq!(*log.borrow(), vec![1, 99, 2]);
    }

    #[test]
    fn sub_54c1f0_copies_two_byte_units_until_terminator() {
        let mut out = [0xEEu8; 8];
        let result = sub_54c1f0(
            |a2| {
                assert_eq!(a2, 77);
                Some(&[0x41u8, 0x42, 0x43, 0x44, 0, 0xFF][..])
            },
            77,
            &mut out,
        );
        assert!(result);
        assert_eq!(&out[..5], &[0x41, 0x42, 0x43, 0x44, 0]);
        assert_eq!(&out[5..], &[0xEE, 0xEE, 0xEE]);

        let mut out = [0xEEu8; 4];
        let result = sub_54c1f0(|_| Some(&[0x41u8, 0x00][..]), 0, &mut out);
        assert!(result);
        assert_eq!(out, [0x41, 0, 0xEE, 0xEE]);

        let mut out = [0xEEu8; 4];
        let result = sub_54c1f0(|_| None, 0, &mut out);
        assert!(!result);
        assert_eq!(out, [0, 0xEE, 0xEE, 0xEE]);
    }

    #[test]
    fn sub_54f290_centres_window_from_screen_metrics() {
        let order = RefCell::new(Vec::new());
        let args = Cell::new((0i32, 0i32, 0i32, 0i32));
        let result = sub_54f290(
            800,
            600,
            |index| {
                order.borrow_mut().push(index);
                if index == 1 {
                    1080
                } else {
                    1920
                }
            },
            |left, top, height, width| {
                args.set((left, top, height, width));
                0xABC
            },
        );
        assert_eq!(result, 0xABC);
        assert_eq!(*order.borrow(), vec![1, 0]);
        assert_eq!(args.get(), (560, 240, 600, 800));
    }

    #[test]
    fn sub_552a30_sorts_only_when_checker_reports_unsorted() {
        let mut state = SortedTableState::default();
        let mut data = [3, 1, 2];
        let result = sub_552a30(
            &mut state,
            0x900,
            &mut data,
            3,
            |array, count, size| {
                assert_eq!(array.len(), 3);
                assert_eq!((count, size), (3, 8));
                0
            },
            |array, count, size| {
                assert_eq!((count, size), (3, 8));
                array.sort();
            },
            |a1, code, flag| {
                assert_eq!((a1, code, flag), (0x900, 7, 1));
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(data, [1, 2, 3]);
        assert_eq!(state.at_68, 3);
        assert_eq!(state.at_72, data.as_ptr() as usize);

        let mut state = SortedTableState::default();
        let mut data = [1, 2, 3];
        let result = sub_552a30(
            &mut state,
            0x901,
            &mut data,
            3,
            |_, _, _| 1,
            |_, _, _| panic!("already sorted"),
            |_, _, _| 0x78,
        );
        assert_eq!(result, 0x78);
        assert_eq!(state.at_72, data.as_ptr() as usize);
        assert_eq!(state.at_68, 3);
    }

    #[test]
    fn sub_5552e0_forwards_mode_one() {
        let result = sub_5552e0(4, 9, |a, b, c| {
            assert_eq!((a, b, c), (4, 1, 9));
            0x77
        });
        assert_eq!(result, 0x77);
    }

    #[test]
    fn sub_556e90_forwards_with_null_and_two() {
        let result = sub_556e90(0xFFFF_FFFE, -7, 0x33, |a, b, c, d, e| {
            assert_eq!((a, b, c, d, e), (0xFFFF_FFFE, -7, 0x33, 0usize, 2));
            0x123
        });
        assert_eq!(result, 0x123);
    }

    #[test]
    fn sub_5561e0_releases_live_object() {
        let mut e4 = 0xABCusize;
        let mut flag = 0;
        let mut thread = 0x777usize;
        let log = RefCell::new(Vec::new());
        sub_5561e0(
            &mut e4,
            &mut flag,
            0x5555,
            &mut thread,
            |value| log.borrow_mut().push(value as i64),
            |value| {
                assert_eq!(value, 0x777);
                false
            },
            |value| log.borrow_mut().push(value as i64),
            |value| log.borrow_mut().push(value as i64),
        );
        assert_eq!(e4, 0);
        assert_eq!(flag, 1);
        assert_eq!(*log.borrow(), vec![0x5555, 0x777, 0xABC]);

        let mut e4 = 0x100usize;
        let mut flag = 0;
        let mut thread = 0x888usize;
        let log = RefCell::new(Vec::new());
        sub_5561e0(
            &mut e4,
            &mut flag,
            0x6666,
            &mut thread,
            |value| log.borrow_mut().push(value as i64),
            |_| true,
            |_| panic!("same thread"),
            |value| log.borrow_mut().push(value as i64),
        );
        assert_eq!(e4, 0);
        assert_eq!(flag, 1);
        assert_eq!(*log.borrow(), vec![0x6666, 0x100]);

        let mut e4 = 0usize;
        let mut flag = 0x55;
        let mut thread = 0x999usize;
        sub_5561e0(
            &mut e4,
            &mut flag,
            0x7777,
            &mut thread,
            |_| panic!("no delay"),
            |_| -> bool { panic!("no thread query") },
            |_| panic!("no cleanup"),
            |_| panic!("no release"),
        );
        assert_eq!(e4, 0);
        assert_eq!(flag, 0x55);
    }

    #[test]
    fn sub_55a960_frees_keeps_phases_and_returns_tail() {
        let mut handle = 0x1234usize;
        let log = RefCell::new(Vec::new());
        let result = sub_55a960(
            &mut handle,
            |value| log.borrow_mut().push(value as i64),
            || log.borrow_mut().push(100),
            || {
                log.borrow_mut().push(101);
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(handle, 0);
        assert_eq!(*log.borrow(), vec![0x1234, 100, 101]);

        let mut handle = 0usize;
        let result = sub_55a960(&mut handle, |_| panic!("nothing to free"), || {}, || 9);
        assert_eq!(result, 9);
        assert_eq!(handle, 0);
    }

    #[test]
    fn sub_55b000_branches_on_gate_and_presence_of_global() {
        let log = RefCell::new(Vec::new());
        let result = sub_55b000(
            0,
            true,
            || log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
            || log.borrow_mut().push(3),
            |_| -> i32 { panic!("gate is zero") },
        );
        assert_eq!(result, 1);
        assert!(log.borrow().is_empty());

        let result = sub_55b000(
            1,
            true,
            || log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
            || log.borrow_mut().push(3),
            |_| -> i32 { panic!("global exists") },
        );
        assert_eq!(result, 1);
        assert_eq!(*log.borrow(), vec![1, 2, 3]);

        let result = sub_55b000(
            1,
            false,
            || panic!("no first helper"),
            || panic!("no second helper"),
            || panic!("no third helper"),
            |address| {
                assert_eq!(address, 0x9ED650);
                0x44
            },
        );
        assert_eq!(result, 0x44);
    }

    #[test]
    fn sub_5656d4_clears_slot_at_3556_stride() {
        let mut slot = 7u8;
        let log = RefCell::new(Vec::new());
        let result = sub_5656d4(
            3,
            -5,
            &mut slot,
            |a2, zero| log.borrow_mut().push((1, i64::from(a2), i64::from(zero))),
            |address, length| {
                log.borrow_mut()
                    .push((2, address as i64, i64::from(length)))
            },
            || log.borrow_mut().push((3, 0, 0)),
            || log.borrow_mut().push((4, 0, 0)),
        );
        assert_eq!(result, 0);
        assert_eq!(slot, 0);
        assert_eq!(
            *log.borrow(),
            vec![(1, -5, 0), (2, 0x9F7F58, 256), (3, 0, 0), (4, 0, 0),]
        );
    }

    #[test]
    fn sub_56e120_locks_dispatches_or_keeps_a3() {
        let log = RefCell::new(Vec::new());
        let result = sub_56e120(
            0x1000,
            |address| {
                assert_eq!(address, 0x1018);
                0x2030
            },
            None,
            0x55,
            |value| log.borrow_mut().push((1, value)),
            |value| log.borrow_mut().push((2, value)),
            |_, _| -> i32 { panic!("no a2") },
        );
        assert_eq!(result, 0x55);
        assert_eq!(*log.borrow(), vec![(1, 0x2030), (2, 0x2030)]);

        log.borrow_mut().clear();
        let result = sub_56e120(
            0x1000,
            |_| 0x2030,
            Some(0x4040),
            0x55,
            |value| log.borrow_mut().push((1, value)),
            |value| log.borrow_mut().push((2, value)),
            |object, value| {
                assert_eq!((object, value), (0x1000, 0x4040));
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(*log.borrow(), vec![(1, 0x2030), (2, 0x2030)]);
    }

    #[test]
    fn sub_56e480_locks_creates_and_inserts() {
        let log = RefCell::new(Vec::new());
        let result = sub_56e480(
            0x1000,
            |address| {
                assert_eq!(address, 0x1018);
                0x2030
            },
            0x3000,
            0x44,
            |value| log.borrow_mut().push((1, value)),
            |value| log.borrow_mut().push((2, value)),
            |a2, a3| {
                assert_eq!((a2, a3), (0x3000, 0x44));
                Some(0x5000)
            },
            |a1, entry| {
                assert_eq!((a1, entry), (0x1000, 0x5000));
                1
            },
        );
        assert_eq!(result, Some(0x5000));
        assert_eq!(*log.borrow(), vec![(1, 0x2030), (2, 0x2030)]);

        log.borrow_mut().clear();
        let result = sub_56e480(
            0x1000,
            |_| 0x2030,
            0x3000,
            0x44,
            |value| log.borrow_mut().push((1, value)),
            |value| log.borrow_mut().push((2, value)),
            |_, _| Some(0x5000),
            |_, _| 0,
        );
        assert_eq!(result, None);
        assert_eq!(*log.borrow(), vec![(1, 0x2030), (2, 0x2030)]);

        log.borrow_mut().clear();
        let result = sub_56e480(
            0x1000,
            |_| 0x2030,
            0x3000,
            0x44,
            |value| log.borrow_mut().push((1, value)),
            |value| log.borrow_mut().push((2, value)),
            |_, _| None,
            |_, _| -> i32 { panic!("no insert for null entry") },
        );
        assert_eq!(result, None);
        assert_eq!(*log.borrow(), vec![(1, 0x2030), (2, 0x2030)]);
    }

    #[test]
    fn sub_56eea0_walks_44_byte_bucket_records() {
        let found = sub_56eea0(
            12,
            |index| {
                assert_eq!(index, 12);
                Some(RecordBucket {
                    base: 0x2000,
                    count: 3,
                })
            },
            |address| match address {
                0x2004 => 10,
                0x2030 => 11,
                0x205C => 12,
                other => panic!("unexpected key address {other:#x}"),
            },
        );
        assert_eq!(found, Some(0x2058));

        let not_found = sub_56eea0(
            13,
            |_| {
                Some(RecordBucket {
                    base: 0x2000,
                    count: 3,
                })
            },
            |_| 0,
        );
        assert_eq!(not_found, None);

        let negative = sub_56eea0(
            -1,
            |_| -> Option<RecordBucket> { panic!("negative ignores bucket") },
            |_| -> i32 { panic!("negative has no records") },
        );
        assert_eq!(negative, None);

        let by_low_byte = sub_56eea0(
            0x1AB,
            |index| {
                assert_eq!(index, 0xAB);
                Some(RecordBucket {
                    base: 0x2000,
                    count: 0,
                })
            },
            |_| -> i32 { panic!("empty bucket") },
        );
        assert_eq!(by_low_byte, None);
    }

    #[test]
    fn sub_568558_installs_handler_and_checks_flag() {
        let log = RefCell::new(Vec::new());
        let result = sub_568558(
            0x77,
            0,
            |address| {
                assert_eq!(address, 0x568500);
                log.borrow_mut().push(0x568500);
            },
            || {
                log.borrow_mut().push(-1);
                0x55
            },
            |_| log.borrow_mut().push(-2),
        );
        assert_eq!(result, 0x55);
        assert_eq!(*log.borrow(), vec![0x568500, -1]);

        log.borrow_mut().clear();
        let result = sub_568558(
            0x77,
            1,
            |address| {
                assert_eq!(address, 0x568500);
                log.borrow_mut().push(0x568500);
            },
            || -> i32 { panic!("flag is set") },
            |a2| log.borrow_mut().push(i64::from(a2)),
        );
        assert_eq!(result, 0);
        assert_eq!(*log.borrow(), vec![0x568500, 0x77]);
    }

    #[test]
    fn sub_570760_falls_back_on_negative_timeout() {
        let result = sub_570760(
            5,
            10,
            || 0x55,
            |_, _, _| -> i32 { panic!("negative difference") },
            1,
            2,
            3,
        );
        assert_eq!(result, 0x55);

        let result = sub_570760(
            10,
            5,
            || -> i32 { panic!("non-negative difference") },
            |a, b, c| {
                assert_eq!((a, b, c), (1, 2, 3));
                0x66
            },
            1,
            2,
            3,
        );
        assert_eq!(result, 0x66);

        let result = sub_570760(
            10,
            10,
            || -> i32 { panic!("zero difference") },
            |_, _, _| 0x67,
            0,
            0,
            0,
        );
        assert_eq!(result, 0x67);
    }

    #[test]
    fn sub_587ec0_scans_32_entries_for_key() {
        let mut entries = [None; 32];
        entries[5] = Some(0x500usize);
        entries[30] = Some(0x600usize);
        let calls = Cell::new(0);
        let result = sub_587ec0(
            &entries,
            |pointer| {
                calls.set(calls.get() + 1);
                if pointer == 0x500 {
                    10
                } else {
                    11
                }
            },
            11,
        );
        assert_eq!(result, 30);
        assert_eq!(calls.get(), 2);

        let result = sub_587ec0(&entries, |_| 0, 99);
        assert_eq!(result, -1);
    }

    #[test]
    fn sub_505fb0_sets_ready_flag_and_creates_when_enabled() {
        let mut ready = 0x55;
        let mut handle = 0x66;
        sub_505fb0(0, 0x11, 0x22, &mut ready, &mut handle, |_, _, _, _| {
            panic!("disabled")
        });
        assert_eq!((ready, handle), (0x55, 0x66));

        sub_505fb0(0x80, 0x11, 0x22, &mut ready, &mut handle, |a, b, c, d| {
            assert_eq!((a, b, c, d), (0x11, 16, 0x22, 64));
            0x333
        });
        assert_eq!(ready, 1);
        assert_eq!(handle, 0x333);
    }

    #[test]
    fn sub_508c20_runs_setup_then_returns_tail() {
        let log = RefCell::new(Vec::new());
        let result = sub_508c20(
            0x77,
            |this| log.borrow_mut().push(this as i64),
            || {
                log.borrow_mut().push(100);
                0x88
            },
        );
        assert_eq!(result, 0x88);
        assert_eq!(*log.borrow(), vec![0x77, 100]);
    }

    #[test]
    fn sub_58a041_lazy_binds_or_returns_error() {
        let mut slot = 0x1234;
        let result = sub_58a041(
            7,
            &mut slot,
            |_| -> i32 { panic!("cached") },
            |target, a1| {
                assert_eq!((target, a1), (0x1234, 7));
                0x99
            },
        );
        assert_eq!(result, 0x99);
        assert_eq!(slot, 0x1234);

        let mut slot = -1;
        let result = sub_58a041(
            7,
            &mut slot,
            |_| -> i32 { panic!("sentinel") },
            |_, _| -> i32 { panic!("sentinel means unavailable") },
        );
        assert_eq!(result, LINE_E_UNEXPECTED);
        assert_eq!(slot, -1);

        let mut slot = 0;
        let result = sub_58a041(
            7,
            &mut slot,
            |cache| {
                *cache = 0x5678;
                0
            },
            |target, a1| {
                assert_eq!((target, a1), (0x5678, 7));
                -5
            },
        );
        assert_eq!(result, -5);
        assert_eq!(slot, 0x5678);

        let mut slot = 0;
        let result = sub_58a041(
            7,
            &mut slot,
            |_| LINE_E_UNEXPECTED,
            |_, _| -> i32 { panic!("resolver failed") },
        );
        assert_eq!(result, LINE_E_UNEXPECTED);
        assert_eq!(slot, -1);
    }

    #[test]
    fn sub_58b52d_lazy_binds_two_arguments() {
        let mut slot = 0;
        let result = sub_58b52d(
            0x11,
            0x22,
            &mut slot,
            |cache| {
                *cache = 0x7777;
                0
            },
            |target, a1, a2| {
                assert_eq!((target, a1, a2), (0x7777, 0x11, 0x22));
                0x33
            },
        );
        assert_eq!(result, 0x33);
        assert_eq!(slot, 0x7777);

        let mut slot = 0;
        let result = sub_58b52d(
            0x11,
            0x22,
            &mut slot,
            |_| LINE_E_UNEXPECTED,
            |_, _, _| -> i32 { panic!("resolver failed") },
        );
        assert_eq!(result, LINE_E_UNEXPECTED);
        assert_eq!(slot, -1);
    }

    #[test]
    fn sub_554070_forwards_zero_second_argument() {
        let result = sub_554070(0x1234, |a1, a2| {
            assert_eq!((a1, a2), (0x1234, 0));
            0x99
        });
        assert_eq!(result, 0x99);
    }

    #[test]
    fn sub_554140_forwards_zero_second_argument() {
        let result = sub_554140(0x1234, |a1, a2| {
            assert_eq!((a1, a2), (0x1234, 0));
            0x9A
        });
        assert_eq!(result, 0x9A);
    }

    #[test]
    fn sub_5701d0_adds_168_to_its_argument() {
        let result = sub_5701d0(0x100, |a1| {
            assert_eq!(a1, 0x1A8);
            0x77
        });
        assert_eq!(result, 0x77);
    }

    #[test]
    fn sub_545c20_forwards_null_and_global_size() {
        let result = sub_545c20(0x33, 0x44, |a, b, c| {
            assert_eq!((a, b, c), (0usize, 0x33, 0x44));
            0x1000usize
        });
        assert_eq!(result, 0x1000);
    }

    #[test]
    fn sub_557370_passes_callback_address() {
        let result = sub_557370(0x77, |this, callback| {
            assert_eq!((this, callback), (0x77, 0x557350));
            0x88
        });
        assert_eq!(result, 0x88);
    }

    #[test]
    fn sub_56fec0_returns_true_only_when_cleanup_succeeds() {
        assert!(sub_56fec0(|| 0));
        assert!(!sub_56fec0(|| 10093));
    }

    #[test]
    fn sub_546790_waits_with_alertable_true() {
        let result = sub_546790(0x64, |milliseconds, alertable| {
            assert_eq!((milliseconds, alertable), (0x64, true));
            0
        });
        assert_eq!(result, 0);
    }

    #[test]
    fn sub_503ef0_returns_the_tick_count() {
        assert_eq!(sub_503ef0(|| 0x1234_5678), 0x1234_5678);
    }

    #[test]
    fn sub_546ba0_returns_the_last_error() {
        assert_eq!(sub_546ba0(|| 5), 5);
    }

    #[test]
    fn sub_545c40_forwards_its_argument() {
        assert_eq!(
            sub_545c40(0x77, |value| {
                assert_eq!(value, 0x77);
                0x88
            }),
            0x88
        );
    }

    #[test]
    fn sub_554300_prepends_zero() {
        let result = sub_554300(0x11, 0x22, |a, b, c| {
            assert_eq!((a, b, c), (0, 0x11, 0x22));
            0x33
        });
        assert_eq!(result, 0x33);
    }

    #[test]
    fn sub_54a434_appends_two_zero_arguments() {
        let result = sub_54a434(1, 2, 3, 4, |a, b, c, d, e, f| {
            assert_eq!((a, b, c, d, e, f), (1, 2, 3, 4, 0, 0));
            0x55
        });
        assert_eq!(result, 0x55);
    }

    #[test]
    fn sub_55f2a0_touches_then_returns_one() {
        let touched = Cell::new(0);
        let result = sub_55f2a0(|| touched.set(touched.get() + 1));
        assert_eq!(result, 1);
        assert_eq!(touched.get(), 1);
    }
}
