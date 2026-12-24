//! Retail 4.50 function alignment batch 248 (p2-r89).
//!
//! Every entry was selected from `docs/data/function_inventory.json` with
//! `status=untouched`, `is_lib=false`, `is_thunk=false` and `decompiled_ok=true`.
//! Before writing, each canonical name was also checked against the first
//! column of `docs/FUNCTION_ALIGNMENT.md`, every other ledger snippet, and all
//! `fn` names under `crates/**/*.rs`.  The implementations are behaviour
//! models built from the matching Hex-Rays body in `re/decompiled/all/`; the
//! original EA is recorded above each item.
//!
//! Calling out to external retail routines is represented by closures so the
//! argument order, call count and observable state transitions are testable.
//! Floating point and integer constants are taken from the decompiled body or
//! from the pairfinal dump at the noted virtual address.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x00401060 - allocation followed by fixed-size table initialisation
// ---------------------------------------------------------------------------

/// `sub_401060`: allocate `a1` bytes, publish the pointer in
/// `dword_5C38E4`, and run `sub_401020` only when allocation succeeded.
pub fn sub_401060_alloc_r89(
    a1: i32,
    published: &mut u32,
    alloc: impl FnOnce(i32) -> u32,
    init: impl FnOnce() -> u32,
) -> u32 {
    let result = alloc(a1);
    *published = result;
    if result != 0 {
        init()
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// 0x004017D0 - object selector indexes the dword table at 0x5ABC0C
// ---------------------------------------------------------------------------

/// `sub_4017D0`: `sub_429A00(a3, dword_5ABC0C[*(u32 *)(a1 + 1744)], a1, a2)`.
pub fn sub_4017d0_table_dispatch_r89(
    a1: i32,
    a2: i32,
    a3: i32,
    selector: usize,
    table: &[u32],
    call: impl FnOnce(i32, u32, i32, i32) -> i32,
) -> i32 {
    let table_value = table.get(selector).copied().unwrap_or(0);
    call(a3, table_value, a1, a2)
}

// ---------------------------------------------------------------------------
// 0x00401B30 - slot-dependent notification and flag clear
// ---------------------------------------------------------------------------

/// `sub_401B30`: index a 0x50-byte-stride dword table by field `a1+1736`.
/// A nonzero entry clears bit 3 at `a1+1733`, calls `sub_526D90`, and for the
/// current racer returns `sub_42F150` instead of the racer pointer.
pub fn sub_401b30_notify_r89(
    a1: i32,
    slot_index: usize,
    slot_table: &[i32],
    flags: &mut u8,
    current_id: i32,
    mut notify: impl FnMut(),
    mut on_current: impl FnMut() -> i32,
) -> i32 {
    let result = 80i32.wrapping_mul(slot_index as i32);
    let slot = slot_table.get(slot_index * 20).copied().unwrap_or(0);
    if slot != 0 {
        *flags &= !8;
        notify();
        if a1 == current_id {
            return on_current();
        }
        return a1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0041FD40 - stream handle setup and failure rollback
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub41fd40StateR89 {
    pub handle_5cea7c: u32,
    pub result_5ceb90: i32,
}

/// `sub_41FD40`: when `dword_7C3C18 == 0 && dword_5AEBF8 != 0`, wait 300 ms,
/// add 204800 to the clock result, allocate a handle, try to arm a stream at
/// that deadline, and release the handle if the arm result is negative.
pub fn sub_41fd40_setup_r89(
    flag_7c3c18: i32,
    enabled_5aebf8: i32,
    this_id: u32,
    mut prepare: impl FnMut(u32, i32),
    mut clock: impl FnMut() -> u32,
    mut alloc_handle: impl FnMut() -> u32,
    mut arm_stream: impl FnMut(u32) -> i32,
    mut release: impl FnMut(),
    state: &mut Sub41fd40StateR89,
) {
    if flag_7c3c18 == 0 && enabled_5aebf8 != 0 {
        prepare(this_id, 300);
        let deadline = clock().wrapping_add(204_800);
        state.handle_5cea7c = alloc_handle();
        state.result_5ceb90 = arm_stream(deadline);
        if state.result_5ceb90 < 0 {
            release();
            state.handle_5cea7c = 0;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0042A990 - copy the configured prefix and append "fesfx"
// ---------------------------------------------------------------------------

/// `sub_42A990`: copy the string returned by `sub_4FC9D0` byte-for-byte, append
/// the retail literal at 0x5922F5 (`"fesfx"`), then call
/// `sub_4206F0(path, 0, 16)`.
pub fn sub_42a990_probe_path_r89(prefix: &str, mut call: impl FnMut(&str, i32, i32) -> i32) -> i32 {
    let mut path = String::with_capacity(prefix.len() + 5);
    path.push_str(prefix);
    path.push_str("fesfx");
    call(&path, 0, 16)
}

// ---------------------------------------------------------------------------
// 0x0042E680 - indexed profile byte comparison and retry counter
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub42e680StateR89 {
    pub current_5cf08c: i32,
    pub counter_5ae974: u32,
    pub profile_7c4ce4: i32,
}

/// `sub_42E680`: select a new profile, compare
/// `*(u8 *)(profile_table[kind] + old)` with the byte at the new index, reset
/// the retry counter when the bytes differ, then bump the counter by 10 and
/// invoke `sub_54B630` while it is below 64.
pub fn sub_42e680_select_r89(
    selection: i32,
    state: &mut Sub42e680StateR89,
    profiles: &[[u8; 3]],
    mut set_branch: impl FnMut(bool),
    mut touch: impl FnMut() -> i32,
    mut reset_peer: impl FnMut(i32),
) -> i32 {
    let mut result = state.current_5cf08c;
    if state.current_5cf08c != selection {
        set_branch(selection >= 3);
        let old_byte = profiles
            .get(state.profile_7c4ce4.max(0) as usize)
            .and_then(|row| row.get(state.current_5cf08c.max(0) as usize))
            .copied();
        let new_byte = profiles
            .get(state.profile_7c4ce4.max(0) as usize)
            .and_then(|row| row.get(selection.max(0) as usize))
            .copied();
        if old_byte != new_byte {
            state.counter_5ae974 = 0;
            touch();
            reset_peer(-1);
            touch();
        }
        result = selection;
        state.current_5cf08c = selection;
    }
    let v2 = state.counter_5ae974;
    if state.counter_5ae974 < 64 {
        state.counter_5ae974 = state.counter_5ae974.wrapping_add(10);
        if v2.wrapping_add(10) > 64 {
            state.counter_5ae974 = 64;
        }
        return touch();
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0042F080 - scaled level callback and two slot stores
// ---------------------------------------------------------------------------

/// `sub_42F080`: store `a1` in slot `a2` of `0x5CF334`, invoke
/// `sub_42E1F0(dword_5CF0D4, 67, (127 * dword_7C3D00) >> 7, 64)`, and store the
/// result in slot `a2` of `0x5CF32C`.
pub fn sub_42f080_store_r89(
    a1: i32,
    a2: usize,
    table_5cf334: &mut [i32],
    table_5cf32c: &mut [i32],
    base_5cf0d4: i32,
    level_7c3d00: i32,
    mut call: impl FnMut(i32, i32, i32, i32) -> i32,
) -> i32 {
    table_5cf334[a2] = a1;
    let scaled = (127i32.wrapping_mul(level_7c3d00)) >> 7;
    let result = call(base_5cf0d4, 67, scaled, 64);
    table_5cf32c[a2] = result;
    result
}

// ---------------------------------------------------------------------------
// 0x00438AC0 - reset and optional QFS load
// ---------------------------------------------------------------------------

/// `sub_438AC0`: clear `dword_64F9C8`, call `sub_4F7340`, and when
/// `dword_82581C == 0` call `sub_432F80(a0Qfs)` followed by `sub_54C4A0`,
/// publishing that final result in `dword_64F9C8`.
pub fn sub_438ac0_init_r89(
    flag_82581c: i32,
    qfs: u32,
    state: &mut i32,
    mut probe: impl FnMut() -> i32,
    mut load_qfs: impl FnMut(u32),
    mut finish: impl FnMut() -> i32,
) -> i32 {
    *state = 0;
    let mut result = probe();
    if flag_82581c == 0 {
        load_qfs(qfs);
        result = finish();
        *state = result;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00438BA0 - three-call setup wrapper
// ---------------------------------------------------------------------------

/// `sub_438BA0`: `sub_438B30(); sub_437E80(0); return sub_41E6F0();`.
pub fn sub_438ba0_sequence_r89(
    mut first: impl FnMut(),
    mut second: impl FnMut(i32),
    tail: impl FnOnce() -> i32,
) -> i32 {
    first();
    second(0);
    tail()
}

// ---------------------------------------------------------------------------
// 0x0043A650 - copy eight shadow globals when object kind is 8
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub43a650GlobalsR89 {
    pub c39e0: u32,
    pub c39e4: u32,
    pub c39d8: u32,
    pub c39dc: u32,
    pub flt5b0950: u32,
    pub flt5b0954: u32,
    pub flt680f98: u32,
    pub flt680f9c: u32,
}

/// `sub_43A650`: after `sub_539F80`, if the object at
/// `dword_661950[index]` is non-null and its first dword is 8, copy the eight
/// source dwords at 0x660F98..0x660FB4 into their shadow slots; always clear
/// `dword_660F70[index]` and return `index`.
pub fn sub_43a650_copy_kind8_r89(
    index: usize,
    mut call: impl FnMut(),
    object_kinds: &[i32],
    source: [u32; 8],
    dst: &mut Sub43a650GlobalsR89,
    flags: &mut [i32],
) -> i32 {
    call();
    let kind = object_kinds.get(index).copied().unwrap_or(0);
    if kind == 8 {
        dst.c39e0 = source[0];
        dst.c39e4 = source[1];
        dst.c39d8 = source[2];
        dst.c39dc = source[3];
        dst.flt5b0950 = source[4];
        dst.flt5b0954 = source[5];
        dst.flt680f98 = source[6];
        dst.flt680f9c = source[7];
    }
    if let Some(flag) = flags.get_mut(index) {
        *flag = 0;
    }
    index as i32
}

// ---------------------------------------------------------------------------
// 0x00462830 - set bit 0 when the probe succeeds and field 2 is not -1
// ---------------------------------------------------------------------------

/// `sub_462830`: clear bit 0 of `flags`, ask `sub_451060` for its
/// `(result, field2)` pair, and set bit 0 only for `result != 0 && field2 != -1`.
pub fn sub_462830_flag_r89(flags: &mut u8, probe: impl FnOnce() -> (i32, i32)) -> i32 {
    *flags &= !1;
    let (result, field2) = probe();
    if result == 0 || field2 == -1 {
        return 0;
    }
    *flags |= 1;
    1
}

// ---------------------------------------------------------------------------
// 0x0046C930 / 0x005469D0 / 0x005542E0 / 0x005572A0 - small forwarders
// ---------------------------------------------------------------------------

/// `sub_46C930`: `return sub_51A360();`.
pub fn sub_46c930_forward_r89(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_5469D0`: `return delay_();`.
pub fn sub_5469d0_delay_r89(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_5542E0`: `return sub_554240(a1, a2, a3);`.
pub fn sub_5542e0_forward_r89(
    a1: i32,
    a2: i32,
    a3: i32,
    call: impl FnOnce(i32, i32, i32) -> i32,
) -> i32 {
    call(a1, a2, a3)
}

/// `sub_5572A0`: `return (*(int (**)(int))(*(u32 *)(a1 + 12) + 64))(a2);`.
/// The closure is the function pointer loaded from vtable slot `+64`.
pub fn sub_5572a0_virtual_r89(a2: i32, slot_plus_64: impl FnOnce(i32) -> i32) -> i32 {
    slot_plus_64(a2)
}

// ---------------------------------------------------------------------------
// 0x004734F0 - 50-entry cache backed by the 0x471EE0/0x471F20 iterator
// ---------------------------------------------------------------------------

/// `sub_4734F0`: reject indexes outside `0..=49`; return the cached non-zero
/// value, otherwise walk the iterator (starting with `sub_471EE0`, advancing
/// with `sub_471F20`) until index `a1` or a null entry is reached and cache it.
pub fn sub_4734f0_lookup_r89(
    a1: i32,
    cache: &mut [i32; 50],
    mut first: impl FnMut() -> i32,
    mut next: impl FnMut() -> i32,
) -> i32 {
    if !(0..50).contains(&a1) {
        return 0;
    }
    let index = a1 as usize;
    if cache[index] != 0 {
        return cache[index];
    }
    let mut v5 = first();
    let mut v3 = 0i32;
    while v5 != 0 && v3 != a1 {
        v5 = next();
        v3 += 1;
    }
    cache[index] = v5;
    v5
}

// ---------------------------------------------------------------------------
// 0x00504B00 - ordered startup calls preserved through numeric event ids
// ---------------------------------------------------------------------------

/// `sub_504B00`: `finit` then eight fixed calls, returning `dword_9E7FD4()`.
/// The x87 `finit` state transition is not modelled; ids 0..=7 cover the
/// eight sub_calls in decompiled order.
pub fn sub_504b00_sequence_r89(mut event: impl FnMut(i32), last: impl FnOnce() -> i32) -> i32 {
    for id in 0..8 {
        event(id);
    }
    last()
}

// ---------------------------------------------------------------------------
// 0x00506720 - packed signed-16-bit rotation matrix arithmetic
// ---------------------------------------------------------------------------

/// `sub_506720`: unpack four signed 16-bit words from the two input dwords and
/// emit the nine Q12 matrix dwords using the decompiled imul/add order.  All
/// products and sums wrap like 32-bit x86 `imul`/`add`, and `>> 12` is signed.
pub fn sub_506720_packed_matrix_r89(packed: [i32; 2]) -> ([i32; 9], i32) {
    let w0 = (packed[0] as i16) as i32;
    let w1 = ((packed[0] >> 16) as i16) as i32;
    let w2 = (packed[1] as i16) as i32;
    let w3 = ((packed[1] >> 16) as i16) as i32;

    let v3 = w0.wrapping_mul(2);
    let v4 = w1.wrapping_mul(2);
    let v5 = w2.wrapping_mul(2);
    let v6 = w3.wrapping_mul(v3);
    let v7 = w3.wrapping_mul(v4);
    let v8 = w3.wrapping_mul(v5);
    let v9 = w0.wrapping_mul(v3);
    let v10 = w0.wrapping_mul(v4);
    let v11 = w0.wrapping_mul(v5);
    let v12 = w1.wrapping_mul(v4);
    let v13 = w1.wrapping_mul(v5);
    let v14 = w2.wrapping_mul(v5);
    let one = 0x1000_0000i32;
    let mut out = [0i32; 9];
    out[0] = one.wrapping_sub(v12).wrapping_sub(v14) >> 12;
    out[1] = v8.wrapping_add(v10) >> 12;
    out[2] = v11.wrapping_sub(v7) >> 12;
    out[3] = v10.wrapping_sub(v8) >> 12;
    out[4] = one.wrapping_sub(v9).wrapping_sub(v14) >> 12;
    out[5] = v6.wrapping_add(v13) >> 12;
    out[6] = v7.wrapping_add(v11) >> 12;
    out[7] = v13.wrapping_sub(v6) >> 12;
    out[8] = one.wrapping_sub(v9).wrapping_sub(v12) >> 12;
    (out, out[8])
}

// ---------------------------------------------------------------------------
// 0x00508610 - input replay magic patch
// ---------------------------------------------------------------------------

fn read_u32_le_r89(bytes: &[u8], offset: usize) -> Option<u32> {
    let raw: [u8; 4] = bytes.get(offset..offset + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(raw))
}

/// `sub_508610`: when the 16-byte marker at `a2+2276` is
/// `1E BE 46 7F`, call `sub_40A500` for a replacement dword, read a 16-bit
/// width/height from `a3+12..16`, scan `width * height` dwords starting at
/// `a3 + 18 + a3[0]`, replace each dword `FF BE 96 64` with the replacement,
/// then stamp that dword into sixteen slots at `a2+2276+4*j`.  The final loop
/// leaves `result == 15`.
pub fn sub_508610_magic_patch_r89(
    result: i32,
    a2: Option<&mut [u8]>,
    a3: Option<&mut [u8]>,
    prepare: impl FnOnce(i32, &mut i32, &mut i32),
) -> i32 {
    let (Some(a2), Some(a3)) = (a2, a3) else {
        return result;
    };
    if a2.len() < 2340 || a3.len() < 16 {
        return result;
    }
    if a2[2276..2280] != [30, 0xBE, 70, 127] {
        return result;
    }
    let mut replacement_value = 0i32;
    let mut replacement_dword = 0i32;
    prepare(result, &mut replacement_value, &mut replacement_dword);
    let width = a3[12] as usize + ((a3[13] as usize) << 8);
    let height = a3[14] as usize + ((a3[15] as usize) << 8);
    let count = width.saturating_mul(height);
    let start = 18usize.saturating_add(a3[0] as usize);
    for i in 0..count {
        let pos = start + 4 * i;
        if pos + 4 > a3.len() {
            break;
        }
        if a3[pos..pos + 4] == [100, 0x96, 0xBE, 0xFF] {
            a3[pos..pos + 4].copy_from_slice(&(replacement_dword as u32).to_le_bytes());
        }
    }
    let value_bytes = (replacement_value as u32).to_le_bytes();
    let mut last = 0i32;
    for j in 0..16usize {
        let pos = 2276 + 4 * j;
        a2[pos..pos + 4].copy_from_slice(&value_bytes);
        last = j as i32;
    }
    last
}

// ---------------------------------------------------------------------------
// 0x0050FE20 / 0x00510400 - registry-style query construction
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryQueryR89 {
    pub title: [u8; 64],
    pub flag: u16,
    pub value: i32,
    pub count: u16,
    pub ids: [u16; 13],
    pub zero_dwords: Option<[i32; 13]>,
}

impl RegistryQueryR89 {
    fn new(title: &[u8], value: i32) -> Self {
        let mut title_bytes = [0u8; 64];
        let copy_len = title.len().min(title_bytes.len());
        title_bytes[..copy_len].copy_from_slice(&title[..copy_len]);
        let mut ids = [0u16; 13];
        for (i, id) in ids.iter_mut().enumerate() {
            *id = (i + 1) as u16;
        }
        Self {
            title: title_bytes,
            flag: 1,
            value,
            count: 13,
            ids,
            zero_dwords: None,
        }
    }
}

/// `sub_510400`: copy `"NFS High Stakes"` (0x59e50b) into a 64-byte local
/// record, set `flag=1`, `value=a1`, `count=13`, fill 13 ids `1..=13`, clear
/// the 13 dwords at offset 0x90, then return `dword_825EF8(record, cb, 0)`.
pub fn sub_510400_query_r89(a1: i32, mut call: impl FnMut(&RegistryQueryR89, i32) -> i32) -> i32 {
    let mut query = RegistryQueryR89::new(b"NFS High Stakes", a1);
    query.zero_dwords = Some([0i32; 13]);
    call(&query, 0)
}

/// `sub_50FE20`: build the same 64-byte record when `*a1 != 0`, call
/// `dword_825EF4(record, sub_5104D0, 0)`, and on a nonzero result return
/// `sub_5104D0(result, record)`.  For a zero key value the pointer value
/// passed in `a1` is returned unchanged.
pub fn sub_50fe20_query_r89(
    pointer_value: i32,
    key_value: i32,
    mut call: impl FnMut(&RegistryQueryR89) -> i32,
    mut finalize: impl FnMut(i32, &RegistryQueryR89) -> i32,
) -> i32 {
    let mut result = pointer_value;
    if key_value != 0 {
        let query = RegistryQueryR89::new(b"NFS High Stakes", key_value);
        result = call(&query);
        if result != 0 {
            return finalize(result, &query);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00510B60 - 32-byte aligned bump allocator with linked-list tail write
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BumpAllocatorR89 {
    pub cursor_828fd8: u32,
    pub base_828fd0: u32,
    pub limit_828fd4: u32,
    pub head_828fe0: u32,
    pub tail_828fe4: u32,
    /// Modelled write `*(u32 *)tail = allocated_start`.
    pub tail_writes: Vec<(u32, u32)>,
}

/// `sub_510B60`: return the current cursor, advance it by `a2 + 31`, align it
/// down to a 32-byte boundary, and succeed only when `cursor - base <= limit`.
/// The first allocation sets the head; later ones write their start into the
/// first dword of the previous tail allocation and advance the tail.
pub fn sub_510b60_bump_alloc_r89(
    state: &mut BumpAllocatorR89,
    a2: u32,
    on_error: impl FnOnce(),
) -> (u32, bool) {
    let allocated = state.cursor_828fd8;
    state.cursor_828fd8 = allocated.wrapping_add(a2).wrapping_add(31) & !0x1f;
    if state.cursor_828fd8.wrapping_sub(state.base_828fd0) <= state.limit_828fd4 {
        if state.head_828fe0 != 0 {
            state.tail_writes.push((state.tail_828fe4, allocated));
        } else {
            state.head_828fe0 = allocated;
        }
        state.tail_828fe4 = allocated;
        (allocated, true)
    } else {
        on_error();
        (allocated, false)
    }
}

// ---------------------------------------------------------------------------
// 0x00511580 - fixed startup/shutdown call order
// ---------------------------------------------------------------------------

/// `sub_511580`: fixed call order using event ids
/// `[0,1,2,1,3,1,4,1,5,6]`, where `4F7340` is id 1; returns `sub_510A00()`.
pub fn sub_511580_sequence_r89(mut event: impl FnMut(i32), last: impl FnOnce() -> i32) -> i32 {
    for id in [0i32, 1, 2, 1, 3, 1, 4, 1, 5, 6] {
        event(id);
    }
    last()
}

// ---------------------------------------------------------------------------
// 0x00517360 - control gate, payload copy and delay/return selection
// ---------------------------------------------------------------------------

/// `sub_517360`: return 0 when either gate (`dword_8535D4`, `dword_8535BC`)
/// is clear.  Otherwise copy a non-null 0x50-byte payload into the local
/// 21-dword record (setting `a3=0`), call `sub_4E4FC0(&dword_8535E0, a3)`, and
/// either wait (`delay_`) and return 1, or return that call's zero result.
/// `a1 == 0` goes straight to the wait path.  The copied record is exposed to
/// the callback as `Some([i32; 20])` because the Hex-Rays body does not show
/// how `v5` reaches the callee.
pub fn sub_517360_submit_r89(
    a1: i32,
    payload: Option<[i32; 20]>,
    a3: i32,
    a4: i32,
    gate_8535d4: i32,
    gate_8535bc: i32,
    mut submit: impl FnMut(Option<[i32; 20]>, i32) -> i32,
    mut wait: impl FnMut(),
) -> i32 {
    if gate_8535d4 == 0 || gate_8535bc == 0 {
        return 0;
    }
    if a1 == 0 {
        wait();
        return 1;
    }
    let mut effective_a3 = a3;
    let mut record = None;
    if let Some(bytes) = payload {
        let mut copied = bytes;
        copied[19] = a4;
        record = Some(copied);
        effective_a3 = 0;
    }
    let result = submit(record, effective_a3);
    if result != 0 {
        wait();
        return 1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x005218E0 - mode-dependent frame budget gate
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub5218e0StateR89 {
    pub mode_7c4bec: i32,
    pub budget_8574d0: u32,
    pub spent_8574f4: u32,
    pub extra_8574f8: u32,
    pub slots_8574d4: [u32; 4],
    pub tail_8574d8: u32,
    pub branch_7c4d40: i32,
    pub net_state_82651c: i32,
    pub active_player_7c4d24: i32,
    pub gate_5bf270: i32,
    pub counter_857500: u8,
}

impl Sub5218e0StateR89 {
    fn slot_limit(&self, a1: i32) -> u32 {
        self.slots_8574d4
            .get(a1.max(0) as usize)
            .copied()
            .unwrap_or(0)
    }
}

/// `sub_5218E0`: exact mode switch for the frame budget gate.  Modes 0/1
/// compare the accumulated budget against `slots_8574d4[0]`; modes 2/3/4
/// either use the per-slot branch or the network/player branch, and can halve
/// the retry counter through `byte_857500`.
pub fn sub_5218e0_gate_r89(state: &mut Sub5218e0StateR89, a1: i32) -> i32 {
    let mut v1 = state.counter_857500;
    let result;
    match state.mode_7c4bec {
        0 => {
            result = if state.spent_8574f4.wrapping_add(state.budget_8574d0) > state.slot_limit(0) {
                0
            } else {
                1
            };
        }
        1 => {
            if a1 != 0 {
                result = 0;
            } else if state.spent_8574f4.wrapping_add(state.budget_8574d0) > state.slot_limit(0) {
                result = 0;
            } else {
                result = 1;
            }
        }
        2 | 3 | 4 => {
            let v2 = state.budget_8574d0.wrapping_add(state.extra_8574f8);
            if state.branch_7c4d40 != 0 {
                result = if v2 <= state.slot_limit(a1) { 1 } else { 0 };
            } else {
                let mut candidate = state.net_state_82651c;
                if state.net_state_82651c != 1 {
                    if a1 == state.active_player_7c4d24 {
                        if v1 > 4 {
                            candidate = 1;
                            v1 >>= 1;
                        } else if v2 <= state.slot_limit(a1) {
                            candidate = 1;
                        } else {
                            let v5 = state.slot_limit(0).min(state.tail_8574d8);
                            if v5 >= state.spent_8574f4.wrapping_add(state.budget_8574d0) {
                                candidate = 1;
                            } else {
                                candidate = 0;
                            }
                        }
                    } else {
                        candidate = 0;
                    }
                } else if state.active_player_7c4d24 != 0 {
                    candidate = 0;
                } else if state.gate_5bf270 == 0 || a1 == 0 {
                    if a1 == 0 && (v1 as u32) > state.extra_8574f8 {
                        v1 >>= 1;
                        candidate = 1;
                    } else if state.spent_8574f4.wrapping_add(state.budget_8574d0)
                        <= state.slot_limit(0)
                    {
                        candidate = 1;
                    } else {
                        candidate = 0;
                    }
                }
                result = candidate;
            }
        }
        _ => result = 0,
    }
    state.counter_857500 = v1;
    result
}

// ---------------------------------------------------------------------------
// 0x00525B60 - seven observable fields of the eight-dword build call
// ---------------------------------------------------------------------------

/// `sub_525B60`: when `dword_853B64 <= dword_853B5C`, fill the fully assigned
/// fields of the eight-dword call record (`result`, 127, 64, mode-dependent
/// selector, `dword_5CF110`, `a2`, `a3`), store `a3` in `dword_87EE6C[a2]`
/// and call `sub_525210(record)`.  Slot 7 is never written by the decompiled
/// body, hence it is `None`.  On the other branch the input `result` returns.
pub fn sub_525b60_build_args_r89(
    result: i32,
    a2: i32,
    a3: i32,
    tick_853b64: i32,
    deadline_853b5c: i32,
    mode_7c4bec: i32,
    global_5cf110: i32,
    table_87ee6c: &mut [i32],
    call: impl FnOnce([Option<i32>; 8]) -> i32,
) -> i32 {
    if tick_853b64 <= deadline_853b5c {
        let selector = if mode_7c4bec == 1 {
            if a2 != 0 {
                49_152
            } else {
                0x3FFF
            }
        } else {
            0
        };
        let args = [
            Some(result),
            Some(127),
            Some(64),
            Some(selector),
            Some(global_5cf110),
            Some(a2),
            Some(a3),
            None,
        ];
        if let Some(slot) = table_87ee6c.get_mut(a2.max(0) as usize) {
            *slot = a3;
        }
        call(args)
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// 0x00529E60 - mask recomputation with 600-row cache invalidation
// ---------------------------------------------------------------------------

/// `sub_529E60`: apply `v4 &= 0xFF000000` when the per-slot flag equals 1;
/// if the result differs from `dword_87F5E4[a1]` or `dword_660F70[a1]` is set,
/// clear both bytes of column `a1` in each of 600 128-byte rows; always store
/// and return the new mask.
pub fn sub_529e60_rewrite_mask_r89(
    a1: usize,
    computed: i32,
    slot_flags_661968: &[i32],
    masks_87f5e4: &mut [i32],
    dirty_660f70: &[i32],
    rows_87f7e0: &mut [u8],
) -> i32 {
    let mut v4 = computed;
    if slot_flags_661968.get(a1).copied().unwrap_or(0) == 1 {
        v4 &= 0xFF00_0000u32 as i32;
    }
    let old = masks_87f5e4.get(a1).copied().unwrap_or(0);
    let dirty = dirty_660f70.get(a1).copied().unwrap_or(0) != 0;
    if v4 != old || dirty {
        for i in 0..600usize {
            let pos = 128 * i + 2 * a1;
            if pos + 1 < rows_87f7e0.len() {
                rows_87f7e0[pos] = 0;
                rows_87f7e0[pos + 1] = 0;
            }
        }
    }
    if let Some(slot) = masks_87f5e4.get_mut(a1) {
        *slot = v4;
    }
    v4
}

// ---------------------------------------------------------------------------
// 0x0052BCA0 - all-racers-finished gate
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacerGateR89 {
    pub flags_504: u8,
    pub state_684: i32,
    pub time_544: i32,
    pub slot_488: i32,
}

/// `sub_52BCA0`: count racers satisfying
/// `(flags504 & 1) != 0 && state684 == 3 && time544 + 448 < tick` OR
/// `(mode == 4 && word_8264FC[slot488] != 0)`.  Only a non-empty count that
/// equals the table length triggers `sub_52C0C0` and returns 1.
pub fn sub_52bca0_all_qualify_r89(
    racers: &[RacerGateR89],
    tick_853b5c: i32,
    mode_7c4bec: i32,
    word_8264fc: &[u16],
    mut on_success: impl FnMut(),
) -> i32 {
    let mut qualified = 0usize;
    for racer in racers {
        let first = (racer.flags_504 & 1) != 0
            && racer.state_684 == 3
            && racer.time_544.wrapping_add(448) < tick_853b5c;
        let second = mode_7c4bec == 4
            && word_8264fc
                .get(racer.slot_488.max(0) as usize)
                .copied()
                .unwrap_or(0)
                != 0;
        if first || second {
            qualified += 1;
        }
    }
    if racers.len() != qualified || qualified == 0 {
        return 0;
    }
    on_success();
    1
}

// ---------------------------------------------------------------------------
// 0x00537/0x0052F9 - two identical float-producing context guards
// ---------------------------------------------------------------------------

fn eval_precision_scalar_r89(
    a1: i32,
    precision: &mut i32,
    mut begin: impl FnMut(i32),
    mut sample: impl FnMut(i32, i32) -> f32,
    mut finish: impl FnMut(i32),
) -> f64 {
    let old = *precision;
    *precision = 16;
    begin(*precision);
    begin(*precision);
    let value = sample(a1, *precision);
    finish(*precision);
    *precision = old;
    value as f64
}

/// `sub_52F9D0`: save `dword_5C3998`, set it to 16, call `sub_552550` twice,
/// call `sub_552840(..., a1, &v4, ...)`, call `sub_469130`, restore the saved
/// value and return the sampled float as a double.
pub fn sub_52f9d0_eval_r89(
    a1: i32,
    precision: &mut i32,
    begin: impl FnMut(i32),
    sample: impl FnMut(i32, i32) -> f32,
    finish: impl FnMut(i32),
) -> f64 {
    eval_precision_scalar_r89(a1, precision, begin, sample, finish)
}

/// `sub_52FA80`: identical second implementation of the precision-16 scalar
/// sampling sequence.
pub fn sub_52fa80_eval_r89(
    a1: i32,
    precision: &mut i32,
    begin: impl FnMut(i32),
    sample: impl FnMut(i32, i32) -> f32,
    finish: impl FnMut(i32),
) -> f64 {
    eval_precision_scalar_r89(a1, precision, begin, sample, finish)
}

// ---------------------------------------------------------------------------
// 0x00536A10 / 0x005374F0 / 0x00537820 / 0x005378D0 - renderer forwards
// ---------------------------------------------------------------------------

/// `sub_536A10`: forward to `sub_536110(result, a2, -1, a3)` only when the
/// incoming result is non-negative; otherwise return that result unchanged.
pub fn sub_536a10_conditional_forward_r89(
    result: i32,
    a2: i32,
    a3: i32,
    call: impl FnOnce(i32, i32, i32, i32) -> i32,
) -> i32 {
    if result >= 0 {
        call(result, a2, -1, a3)
    } else {
        result
    }
}

/// `sub_5374F0`: tail-call `sub_537150(a1, a2, a3, a4, a5, a6, a6, a5)`.
pub fn sub_5374f0_reorder_forward_r89(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    call: impl FnOnce([i32; 8]) -> i16,
) -> i16 {
    call([a1, a2, a3, a4, a5, a6, a6, a5])
}

/// `sub_5378D0`: pass all eight arguments unchanged to `sub_537150`.
pub fn sub_5378d0_forward_r89(args: [i32; 8], call: impl FnOnce([i32; 8]) -> i16) -> i16 {
    call(args)
}

/// `sub_537820`: when `dword_8287C0 & 1` is set, bracket the render call with
/// `sub_469170(6, 1)` and `sub_469170(6, 0)`; render with `a3+a2` and `a4+a1`.
pub fn sub_537820_render_r89(
    args: [i32; 8],
    flags_8287c0: i32,
    mut begin: impl FnMut(i32, i32),
    mut render: impl FnMut([i32; 8]) -> i16,
    mut end: impl FnMut(i32, i32) -> i16,
) -> i16 {
    let bracket = (flags_8287c0 & 1) != 0;
    if bracket {
        begin(6, 1);
    }
    let mut forwarded = args;
    forwarded[2] = args[2].wrapping_add(args[1]);
    forwarded[3] = args[3].wrapping_add(args[0]);
    let result = render(forwarded);
    if bracket {
        return end(6, 0);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0054CE80 / 0x00586A40 - pairfinal 0x5C6884 folded sine table helpers
// ---------------------------------------------------------------------------

/// `sub_54CE80`: folded-table angle helper.  The index is selected by bit 8
/// (negating the low byte), the value sign by bit 9; the second fold uses
/// `v1 + 256`, shifts right by 2, multiplies by the lower-six-bit angle scaled
/// by 411774, shifts right by 21 and adds the first fold.
pub fn sub_54ce80_angle_r89(a1: i32, table: &[i32; 256]) -> i32 {
    let v1 = a1 >> 6;
    let edi = fold_table_5c6884_r89(v1, table);
    let esi = (a1 & 0x3f).wrapping_mul(411_774) >> 9;
    let second = fold_table_5c6884_r89(v1.wrapping_add(256), table) >> 2;
    let product = second.wrapping_mul(esi) >> 21;
    edi.wrapping_add(product)
}

/// `sub_586A40`: fold the table value for `a1 >> 6`, then blend `a2` with
/// `0x10000 - folded` and `0x10000 + folded`, shift each unsigned product right
/// 16 and clamp each result to 127.  Returns `(low, high, folded)`, matching
/// `*a4`, `*a3`, and eax.
pub fn sub_586a40_mix_r89(a1: i32, a2: i32, table: &[i32; 256]) -> (u32, u32, i32) {
    let folded = fold_table_5c6884_r89(a1 >> 6, table);
    let low = (a2 as u32).wrapping_mul(0x1_0000u32.wrapping_sub(folded as u32)) >> 16;
    let low = low.min(127);
    let high = (a2 as u32).wrapping_mul((folded as u32).wrapping_add(0x1_0000)) >> 16;
    let high = high.min(127);
    (low, high, folded)
}

fn fold_table_5c6884_r89(value: i32, table: &[i32; 256]) -> i32 {
    let bits = value as u32;
    let bit8 = (bits >> 8) & 1;
    let bit9 = (bits >> 9) & 1;
    let low = bits & 0xff;
    let index = if bit8 != 0 {
        (0u32.wrapping_sub(low) & 0xff) as usize
    } else {
        low as usize
    };
    let raw = table[index];
    if bit9 != 0 {
        raw.wrapping_neg()
    } else {
        raw
    }
}

// ---------------------------------------------------------------------------
// 0x00551B00 - renderer backend selection
// ---------------------------------------------------------------------------

/// `sub_551B00`: resolve a negative `dword_5C441C` to 3 when `dword_5C3958`
/// is nonzero, otherwise 1; call `sub_56B140(off_5C4420[mode], this)`; when
/// the mode is 3 also call the MMX state clear (`_m_empty`).
pub fn sub_551b00_dispatch_r89(
    mode: &mut i32,
    flag_5c3958: i32,
    renderers: &[u32],
    this_id: u32,
    mut call: impl FnMut(u32, u32) -> i32,
    mut empty: impl FnMut(),
) -> i32 {
    if *mode < 0 {
        *mode = if flag_5c3958 != 0 { 3 } else { 1 };
    }
    let renderer = renderers.get((*mode).max(0) as usize).copied().unwrap_or(0);
    let result = call(renderer, this_id);
    if *mode == 3 {
        empty();
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0055C010 - shutdown/teardown ordering with command hook override
// ---------------------------------------------------------------------------

/// `sub_55C010`: call `sub_54CA30(a1, a2)`; a non-null `dword_5C685C` hook
/// returns immediately.  Otherwise an active window calls `sub_54F100`; in
/// state 7 a non-null `dword_5C3994` is passed to `sub_551E40` and cleared,
/// then `sub_56ADE0` runs, state returns to 0 and `dword_5C39BC` is nulled.
pub fn sub_55c010_teardown_r89(
    a1: i32,
    a2: i32,
    mut base: impl FnMut(i32, i32) -> i32,
    has_hook: bool,
    mut hook: impl FnMut() -> i32,
    has_window: bool,
    mut window_tick: impl FnMut() -> i32,
    state_5c3908: &mut i32,
    aux_5c3994: &mut u32,
    tail_5c39bc: &mut u32,
    mut cleanup: impl FnMut(u32),
    mut finalize: impl FnMut() -> i32,
) -> i32 {
    let mut result = base(a1, a2);
    if has_hook {
        return hook();
    }
    if has_window {
        result = window_tick();
    }
    if *state_5c3908 == 7 {
        if *aux_5c3994 != 0 {
            cleanup(*aux_5c3994);
            *aux_5c3994 = 0;
        }
        result = finalize();
        *state_5c3908 = 0;
        *tail_5c39bc = 0;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0055F0E0 - handle poll and fallback thread-message path
// ---------------------------------------------------------------------------

/// `sub_55F0E0`: call `sub_5469F0(dword_9EEB40)`; when it returns null and
/// `dword_9EEB68 != 0`, clear `*(u32 *)(dword_9EEB68 + 56)`, post
/// `(idThread, 0x4C8, 0, 0)`, and return `sub_546A20(dword_9EEB40)`.
pub fn sub_55f0e0_acquire_r89(
    object: u32,
    thread_object: u32,
    thread_id: i32,
    thread_fields: &mut [u32],
    mut query: impl FnMut(u32) -> u32,
    mut post: impl FnMut(i32, u32, i32, i32),
    mut reset: impl FnMut(u32) -> u32,
) -> u32 {
    let result = query(object);
    if result == 0 && thread_object != 0 {
        if let Some(field) = thread_fields.get_mut(14) {
            *field = 0;
        }
        post(thread_id, 0x4C8, 0, 0);
        return reset(object);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00573950 - select one of eight 35-dword driver rows
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverTableStateR89 {
    pub selected_5c3d1c: usize,
    pub row: [u32; 35],
}

/// `sub_573950`: values `>= 8` wrap to index 0; copy all 35 dwords of the
/// selected row (the slots from `0x5C3D18`/`0x5C3D20` through `0x5C3DA8`)
/// and return the final dword (also stored in `dword_9E7FA4`).
pub fn sub_573950_select_driver_r89(
    requested: u32,
    table: &[[u32; 35]; 8],
) -> (DriverTableStateR89, u32) {
    let selected = if requested >= 8 {
        0
    } else {
        requested as usize
    };
    let row = table[selected];
    (
        DriverTableStateR89 {
            selected_5c3d1c: selected,
            row,
        },
        row[34],
    )
}

// ---------------------------------------------------------------------------
// 0x00586AB0 - 3556-byte record byte-3 setter
// ---------------------------------------------------------------------------

/// `sub_586AB0`: address `&unk_9F55AC + 3556 * a1`, store `a2` at byte 3, then
/// call `sub_565724(record)` and return its result.
pub fn sub_586ab0_record_byte_r89(
    records: &mut [u8],
    a1: usize,
    a2: u8,
    tail: impl FnOnce(usize) -> i32,
) -> Option<i32> {
    let offset = 3556usize.checked_mul(a1)?;
    let record = records.get_mut(offset..offset.checked_add(3556)?)?;
    record[3] = a2;
    Some(tail(offset))
}

// ---------------------------------------------------------------------------
// Pairfinal table and tests
// ---------------------------------------------------------------------------

/// 256 little-endian dwords read from pairfinal VA `0x5C6884` (relocated
/// module base); these are the exact table values consumed by the folded
/// angle helpers above.
pub const PAIRFINAL_TABLE_5C6884_R89: [i32; 256] = [
    0, 402, 804, 1206, 1608, 2010, 2412, 2814, 3215, 3617, 4018, 4420, 4821, 5222, 5622, 6023,
    6423, 6823, 7223, 7623, 8022, 8421, 8819, 9218, 9616, 10013, 10410, 10807, 11204, 11600, 11995,
    12390, 12785, 13179, 13573, 13966, 14359, 14751, 15142, 15533, 15923, 16313, 16702, 17091,
    17479, 17866, 18253, 18638, 19024, 19408, 19792, 20175, 20557, 20938, 21319, 21699, 22078,
    22456, 22833, 23210, 23586, 23960, 24334, 24707, 25079, 25450, 25820, 26189, 26557, 26925,
    27291, 27656, 28020, 28383, 28745, 29105, 29465, 29824, 30181, 30538, 30893, 31247, 31600,
    31952, 32302, 32651, 32999, 33346, 33692, 34036, 34379, 34721, 35061, 35400, 35738, 36074,
    36409, 36743, 37075, 37406, 37736, 38064, 38390, 38716, 39039, 39361, 39682, 40002, 40319,
    40636, 40950, 41263, 41575, 41885, 42194, 42501, 42806, 43110, 43412, 43712, 44011, 44308,
    44603, 44897, 45189, 45480, 45768, 46055, 46340, 46624, 46906, 47186, 47464, 47740, 48015,
    48288, 48558, 48828, 49095, 49360, 49624, 49886, 50145, 50403, 50659, 50914, 51166, 51416,
    51665, 51911, 52155, 52398, 52639, 52877, 53114, 53348, 53581, 53811, 54040, 54266, 54491,
    54713, 54933, 55152, 55368, 55582, 55794, 56004, 56212, 56417, 56621, 56822, 57022, 57219,
    57414, 57606, 57797, 57986, 58172, 58356, 58538, 58718, 58895, 59070, 59243, 59414, 59583,
    59749, 59913, 60075, 60235, 60392, 60547, 60700, 60850, 60998, 61144, 61288, 61429, 61568,
    61705, 61839, 61971, 62100, 62228, 62353, 62475, 62596, 62714, 62829, 62942, 63053, 63162,
    63268, 63371, 63473, 63571, 63668, 63762, 63854, 63943, 64030, 64114, 64197, 64276, 64353,
    64428, 64501, 64571, 64638, 64703, 64766, 64826, 64884, 64939, 64992, 65043, 65091, 65136,
    65179, 65220, 65258, 65294, 65327, 65358, 65386, 65412, 65436, 65457, 65475, 65491, 65505,
    65516, 65524, 65531, 65534,
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn small_forwarders_preserve_arguments_and_return_values() {
        assert_eq!(sub_5542e0_forward_r89(11, 22, 33, |a, b, c| a + b + c), 66);
        assert_eq!(sub_46c930_forward_r89(|| 0x1234), 0x1234);
        assert_eq!(sub_5469d0_delay_r89(|| 31), 31);

        let mut seen = [0i32; 4];
        let ret = sub_536a10_conditional_forward_r89(55, 66, 77, |a, b, c, d| {
            seen = [a, b, c, d];
            880
        });
        assert_eq!((ret, seen), (880, [55, 66, -1, 77]));
        assert_eq!(
            sub_536a10_conditional_forward_r89(-5, 1, 2, |_, _, _, _| 99),
            -5
        );

        let mut order = [0i32; 8];
        let _ = sub_5374f0_reorder_forward_r89(1, 2, 3, 4, 5, 6, |args| {
            order = args;
            7
        });
        assert_eq!(order, [1, 2, 3, 4, 5, 6, 6, 5]);
        let args = [10, 20, 30, 40, 50, 60, 70, 80];
        let mut forwarded = [0i32; 8];
        let ret = sub_5378d0_forward_r89(args, |a| {
            forwarded = a;
            -3
        });
        assert_eq!((ret, forwarded), (-3, args));
    }

    #[test]
    fn virtual_slot_and_table_dispatch_match_arguments() {
        assert_eq!(sub_5572a0_virtual_r89(9, |v| v * v), 81);
        let table = [0x10u32, 0x20, 0x30, 0x40];
        let mut seen = (0i32, 0u32, 0i32, 0i32);
        let ret = sub_4017d0_table_dispatch_r89(101, 202, 303, 2, &table, |a, b, c, d| {
            seen = (a, b, c, d);
            404
        });
        assert_eq!((ret, seen), (404, (303, 0x30, 101, 202)));
    }

    #[test]
    fn alloc_and_bump_allocator_match_pairfinal_state() {
        let mut published = 0u32;
        let mut init_called = 0;
        let ret = sub_401060_alloc_r89(
            64,
            &mut published,
            |n| {
                assert_eq!(n, 64);
                0x1234
            },
            || {
                init_called += 1;
                0x77
            },
        );
        assert_eq!((ret, published, init_called), (0x77, 0x1234, 1));
        published = 9;
        init_called = 0;
        let ret = sub_401060_alloc_r89(
            64,
            &mut published,
            |_| 0,
            || {
                init_called += 1;
                5
            },
        );
        assert_eq!((ret, published, init_called), (0, 0, 0));

        let mut bump = BumpAllocatorR89 {
            cursor_828fd8: 0x53ddca0,
            base_828fd0: 0x53a1a10,
            limit_828fd4: 0x7fff9c,
            head_828fe0: 0x53a48a0,
            tail_828fe4: 0x53a48a0,
            tail_writes: Vec::new(),
        };
        let mut errored = false;
        let (addr, ok) = sub_510b60_bump_alloc_r89(&mut bump, 16, || errored = true);
        assert_eq!((addr, ok, errored), (0x53ddca0, true, false));
        assert_eq!(bump.cursor_828fd8, 0x53ddcc0);
        assert_eq!(bump.tail_writes, vec![(0x53a48a0, 0x53ddca0)]);
        assert_eq!(bump.tail_828fe4, 0x53ddca0);
        assert_eq!(bump.head_828fe0, 0x53a48a0);

        let mut fresh = BumpAllocatorR89 {
            cursor_828fd8: 0x1000,
            base_828fd0: 0x1000,
            limit_828fd4: 0x20,
            head_828fe0: 0,
            tail_828fe4: 0,
            tail_writes: Vec::new(),
        };
        let (addr, ok) = sub_510b60_bump_alloc_r89(&mut fresh, 1, || panic!("no error"));
        assert_eq!((addr, ok), (0x1000, true));
        assert_eq!((fresh.cursor_828fd8, fresh.head_828fe0), (0x1020, 0x1000));
        let mut errored = false;
        let (addr, ok) = sub_510b60_bump_alloc_r89(&mut fresh, 1, || errored = true);
        assert_eq!((addr, ok, errored), (0x1020, false, true));
    }

    #[test]
    fn record_byte_and_flag_update_follow_layout() {
        let mut records = vec![0u8; 3556 * 3];
        let mut tail_offset = 0usize;
        let ret = sub_586ab0_record_byte_r89(&mut records, 2, 0xA5, |offset| {
            tail_offset = offset;
            900
        });
        assert_eq!((ret, tail_offset), (Some(900), 7112));
        assert_eq!(records[7112 + 3], 0xA5);
        assert_eq!(&records[..7112], &vec![0u8; 7112][..]);
        assert_eq!(sub_586ab0_record_byte_r89(&mut records, 4, 1, |_| 0), None);

        let mut flags = 0xFFu8;
        let ret = sub_462830_flag_r89(&mut flags, || (1, 5));
        assert_eq!((ret, flags), (1, 0xFF));
        let ret = sub_462830_flag_r89(&mut flags, || (0, 5));
        assert_eq!((ret, flags), (0, 0xFE));
        let ret = sub_462830_flag_r89(&mut flags, || (1, -1));
        assert_eq!((ret, flags), (0, 0xFE));
    }

    #[test]
    fn scaled_query_and_partial_packet_match_arguments() {
        let mut t334 = [0i32; 4];
        let mut t32c = [0i32; 4];
        let mut call_args = (0i32, 0i32, 0i32, 0i32);
        // pairfinal: dword_7C3D00 = 100, dword_5CF0D4 = 0xFFFFFFFF.
        let ret = sub_42f080_store_r89(0x20, 2, &mut t334, &mut t32c, -1, 100, |a, b, c, d| {
            call_args = (a, b, c, d);
            0x7ABC
        });
        assert_eq!(ret, 0x7ABC);
        assert_eq!(call_args, (-1, 67, 99, 64));
        assert_eq!((t334[2], t32c[2]), (0x20, 0x7ABC));

        let mut slots = [0i32; 4];
        let mut got = [None; 8];
        // pairfinal: dword_853B64=512 <= dword_853B5C=559; mode=0; 5CF110=7.
        let ret = sub_525b60_build_args_r89(0x111, 3, 0x2A, 512, 559, 0, 7, &mut slots, |a| {
            got = a;
            0x77
        });
        assert_eq!((ret, slots[3]), (0x77, 0x2A));
        assert_eq!(
            got,
            [
                Some(0x111),
                Some(127),
                Some(64),
                Some(0),
                Some(7),
                Some(3),
                Some(0x2A),
                None
            ]
        );
        let ret = sub_525b60_build_args_r89(0x111, 0, 0x2A, 600, 559, 1, 7, &mut slots, |_| {
            panic!("expired call must not invoke the tail")
        });
        assert_eq!(ret, 0x111);
    }

    #[test]
    fn copy_globals_on_kind8_and_clear_600_rows() {
        let mut dst = Sub43a650GlobalsR89::default();
        let mut flags = [1, 2, 3];
        let mut called = 0;
        let ret = sub_43a650_copy_kind8_r89(
            1,
            || called += 1,
            &[0, 8, 1],
            [0xA, 0xB, 0xC, 0xD, 0xE, 0xF, 0x10, 0x11],
            &mut dst,
            &mut flags,
        );
        assert_eq!((ret, called, flags), (1, 1, [1, 0, 3]));
        assert_eq!(
            [
                dst.c39e0,
                dst.c39e4,
                dst.c39d8,
                dst.c39dc,
                dst.flt5b0950,
                dst.flt5b0954,
                dst.flt680f98,
                dst.flt680f9c
            ],
            [0xA, 0xB, 0xC, 0xD, 0xE, 0xF, 0x10, 0x11]
        );
        let mut unchanged = Sub43a650GlobalsR89::default();
        let mut flags2 = [9];
        let ret = sub_43a650_copy_kind8_r89(0, || {}, &[7], [1; 8], &mut unchanged, &mut flags2);
        assert_eq!(
            (ret, flags2, unchanged),
            (0, [0], Sub43a650GlobalsR89::default())
        );

        let mut rows = vec![0xAAu8; 600 * 128 + 4];
        let mut masks = [0i32; 4];
        let ret = sub_529e60_rewrite_mask_r89(
            2,
            0x1234_5678,
            &[0, 0, 1, 0],
            &mut masks,
            &[0; 4],
            &mut rows,
        );
        assert_eq!((ret, masks[2]), (0x1200_0000, 0x1200_0000));
        for i in [0usize, 1, 599] {
            assert_eq!(&rows[128 * i + 4..128 * i + 6], &[0, 0]);
        }
        assert_eq!(rows[0], 0xAA);
        assert_eq!(rows[128 + 3], 0xAA);
        // Same mask, not dirty: no further clearing.
        let ret = sub_529e60_rewrite_mask_r89(
            2,
            0x1200_0000,
            &[0, 0, 1, 0],
            &mut masks,
            &[0; 4],
            &mut rows,
        );
        assert_eq!(ret, 0x1200_0000);
        rows[4] = 0x55;
        let _ = sub_529e60_rewrite_mask_r89(
            2,
            0x1200_0000,
            &[0, 0, 1, 0],
            &mut masks,
            &[0, 0, 0, 0],
            &mut rows,
        );
        assert_eq!(rows[4], 0x55);
        let _ = sub_529e60_rewrite_mask_r89(
            2,
            0x1200_0000,
            &[0, 0, 1, 0],
            &mut masks,
            &[0, 0, 1, 0],
            &mut rows,
        );
        assert_eq!(rows[4], 0);
    }

    #[test]
    fn racer_gate_and_packed_matrix_match_decompiled_formulas() {
        let racers = [RacerGateR89 {
            flags_504: 1,
            state_684: 3,
            time_544: 100,
            slot_488: 2,
        }];
        let mut hits = 0;
        let mut table = [0u16; 4];
        let ret = sub_52bca0_all_qualify_r89(&racers, 549, 0, &table, || hits += 1);
        assert_eq!((ret, hits), (1, 1));
        let ret = sub_52bca0_all_qualify_r89(&racers, 548, 0, &table, || hits += 1);
        assert_eq!((ret, hits), (0, 1));
        table[2] = 1;
        let ret = sub_52bca0_all_qualify_r89(&racers, 0, 4, &table, || hits += 1);
        assert_eq!((ret, hits), (1, 2));
        table[2] = 0;
        let ret = sub_52bca0_all_qualify_r89(&racers, 0, 4, &table, || hits += 1);
        assert_eq!((ret, hits), (0, 2));
        let ret = sub_52bca0_all_qualify_r89(&[], 999, 0, &table, || hits += 1);
        assert_eq!((ret, hits), (0, 2));
        // pairfinal: one racer, flags=5, state684=0, tick=559, mode=0.
        let pairfinal = [RacerGateR89 {
            flags_504: 5,
            state_684: 0,
            time_544: 0,
            slot_488: 0,
        }];
        assert_eq!(
            sub_52bca0_all_qualify_r89(&pairfinal, 559, 0, &table, || hits += 1),
            0
        );
        assert_eq!(hits, 2);

        let (matrix, last) = sub_506720_packed_matrix_r89([0, 0]);
        assert_eq!(matrix, [65536, 0, 0, 0, 65536, 0, 0, 0, 65536]);
        assert_eq!(last, 65536);
        let (matrix, last) = sub_506720_packed_matrix_r89([(2i32 << 16) | 1, (4i32 << 16) | 3]);
        assert_eq!(last, matrix[8]);
        // Manually evaluated from the decompiled imul/add chain: w=[1,2,3,4].
        assert_eq!(matrix, [65535, 0, -1, -1, 65535, 0, 0, 0, 65535]);
    }

    #[test]
    fn probe_path_and_registry_queries_match_layout() {
        let mut path_seen = String::new();
        let mut cb_args = (0i32, 0i32);
        let ret = sub_42a990_probe_path_r89("C:\\NFS4\\", |path, a, b| {
            path_seen = path.to_string();
            cb_args = (a, b);
            0x321
        });
        assert_eq!((ret, cb_args), (0x321, (0, 16)));
        assert_eq!(path_seen, "C:\\NFS4\\fesfx");

        let mut seen_query = RegistryQueryR89 {
            title: [0; 64],
            flag: 0,
            value: 0,
            count: 0,
            ids: [0; 13],
            zero_dwords: None,
        };
        let mut last_arg = -1;
        let ret = sub_510400_query_r89(-7, |query, last| {
            seen_query = query.clone();
            last_arg = last;
            0xBEEF
        });
        assert_eq!((ret, last_arg), (0xBEEF, 0));
        assert_eq!(&seen_query.title[..15], b"NFS High Stakes");
        assert_eq!(seen_query.flag, 1);
        assert_eq!(seen_query.value, -7);
        assert_eq!(seen_query.count, 13);
        assert_eq!(seen_query.ids, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
        assert_eq!(seen_query.zero_dwords, Some([0i32; 13]));

        let called = Cell::new(0);
        let ret = sub_50fe20_query_r89(
            0x1234_5678,
            0,
            |_| {
                called.set(called.get() + 1);
                1
            },
            |_, _| {
                called.set(called.get() + 1);
                2
            },
        );
        assert_eq!((ret, called.get()), (0x1234_5678, 0));
        let mut finalize_args = (0i32, 0i32);
        let ret = sub_50fe20_query_r89(
            0x1234_5678,
            42,
            |query| {
                assert_eq!(query.value, 42);
                assert_eq!(query.zero_dwords, None);
                0x99
            },
            |handle, query| {
                finalize_args = (handle, query.value);
                0x55
            },
        );
        assert_eq!((ret, finalize_args), (0x55, (0x99, 42)));
        let ret = sub_50fe20_query_r89(0x1234_5678, 42, |_| 0, |_, _| panic!("must not finalize"));
        assert_eq!(ret, 0);
    }

    #[test]
    fn driver_row_selection_and_precision_helpers() {
        let mut table = [[0u32; 35]; 8];
        for (r, row) in table.iter_mut().enumerate() {
            for (c, value) in row.iter_mut().enumerate() {
                *value = (r * 1000 + c) as u32;
            }
        }
        let (state, last) = sub_573950_select_driver_r89(3, &table);
        assert_eq!(state.selected_5c3d1c, 3);
        assert_eq!(state.row[0], 3000);
        assert_eq!(state.row[34], 3034);
        assert_eq!(last, 3034);
        for requested in [8u32, 9, u32::MAX] {
            let (state, _) = sub_573950_select_driver_r89(requested, &table);
            assert_eq!(state.selected_5c3d1c, 0);
            assert_eq!(state.row[0], 0);
            assert_eq!(state.row[34], 34);
        }

        let mut precision = 0i32;
        let events = RefCell::new(Vec::<String>::new());
        let ret = sub_52f9d0_eval_r89(
            77,
            &mut precision,
            |p| events.borrow_mut().push(format!("again:{p}")),
            |a1, p| {
                events.borrow_mut().push(format!("sample:{a1}:{p}"));
                2.5f32
            },
            |p| events.borrow_mut().push(format!("finish:{p}")),
        );
        assert_eq!(ret, 2.5f64);
        assert_eq!(precision, 0);
        assert_eq!(
            *events.borrow(),
            vec![
                "again:16".to_string(),
                "again:16".to_string(),
                "sample:77:16".to_string(),
                "finish:16".to_string()
            ]
        );

        let mut precision = 5i32;
        let events = RefCell::new(Vec::<String>::new());
        let ret = sub_52fa80_eval_r89(
            88,
            &mut precision,
            |p| events.borrow_mut().push(format!("again:{p}")),
            |a1, p| {
                events.borrow_mut().push(format!("sample:{a1}:{p}"));
                -1.25f32
            },
            |p| events.borrow_mut().push(format!("finish:{p}")),
        );
        assert_eq!(ret, -1.25f64);
        assert_eq!(precision, 5);
        assert_eq!(events.borrow().len(), 4);
        assert_eq!(events.borrow()[2], "sample:88:16");
    }

    #[test]
    fn handle_acquire_and_renderer_mode_choices() {
        let mut fields = [7u32; 16];
        let events = RefCell::new(Vec::<String>::new());
        // pairfinal has dword_9EEB40=0 and dword_9EEB68=0: no fallback.
        let ret = sub_55f0e0_acquire_r89(
            0,
            0,
            3,
            &mut fields,
            |v| {
                events.borrow_mut().push(format!("query:{v}"));
                0
            },
            |_, _, _, _| events.borrow_mut().push("post".into()),
            |_| {
                events.borrow_mut().push("reset".into());
                99
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(*events.borrow(), vec!["query:0".to_string()]);
        assert_eq!(fields, [7u32; 16]);

        events.borrow_mut().clear();
        let ret = sub_55f0e0_acquire_r89(
            0xABC,
            0xDEF,
            7,
            &mut fields,
            |_| 0,
            |id, msg, w, l| {
                events
                    .borrow_mut()
                    .push(format!("post:{id}:{msg:#x}:{w}:{l}"))
            },
            |obj| {
                events.borrow_mut().push(format!("reset:{obj}"));
                0x55
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(fields[14], 0);
        assert_eq!(
            *events.borrow(),
            vec!["post:7:0x4c8:0:0".to_string(), "reset:2748".to_string()]
        );
        let ret = sub_55f0e0_acquire_r89(
            0xABC,
            0xDEF,
            7,
            &mut fields,
            |_| 0x88,
            |_, _, _, _| panic!("non-null handle must win"),
            |_| panic!("non-null handle must win"),
        );
        assert_eq!(ret, 0x88);

        let mut mode = 3i32;
        let renderers = [10u32, 20, 30, 40];
        let mut calls = Vec::new();
        let mut empty_count = 0;
        // pairfinal: dword_5C441C=3, dword_5C3958=1.
        let ret = sub_551b00_dispatch_r89(
            &mut mode,
            1,
            &renderers,
            0x99,
            |r, t| {
                calls.push((r, t));
                0x321
            },
            || empty_count += 1,
        );
        assert_eq!((ret, mode, empty_count), (0x321, 3, 1));
        assert_eq!(calls, vec![(40, 0x99)]);

        let mut mode = -1i32;
        let mut got = Vec::new();
        let _ = sub_551b00_dispatch_r89(
            &mut mode,
            1,
            &renderers,
            5,
            |r, _| {
                got.push(r);
                1
            },
            || {},
        );
        assert_eq!((mode, got.as_slice()), (3, &[40u32][..]));
        let mut mode = -1i32;
        let mut got = Vec::new();
        let _ = sub_551b00_dispatch_r89(
            &mut mode,
            0,
            &renderers,
            5,
            |r, _| {
                got.push(r);
                1
            },
            || {},
        );
        assert_eq!((mode, got.as_slice()), (1, &[20u32][..]));
    }

    #[test]
    fn notify_and_teardown_order_match_control_flow() {
        let mut slot_table = [0i32; 80];
        slot_table[40] = 1; // slot_index 2 -> byte offset 160 -> dword index 40
        let mut flags = 0xFFu8;
        let events = RefCell::new(Vec::<String>::new());
        let ret = sub_401b30_notify_r89(
            50,
            2,
            &slot_table,
            &mut flags,
            99,
            || events.borrow_mut().push("notify".into()),
            || {
                events.borrow_mut().push("current".into());
                0x777
            },
        );
        assert_eq!((ret, flags), (50, 0xF7));
        assert_eq!(*events.borrow(), vec!["notify"]);
        let ret = sub_401b30_notify_r89(
            99,
            2,
            &slot_table,
            &mut flags,
            99,
            || events.borrow_mut().push("notify2".into()),
            || {
                events.borrow_mut().push("current2".into());
                0x777
            },
        );
        assert_eq!((ret, flags), (0x777, 0xF7));
        assert_eq!(*events.borrow(), vec!["notify", "notify2", "current2"]);
        let mut flags2 = 0xFFu8;
        let ret = sub_401b30_notify_r89(
            50,
            0,
            &slot_table,
            &mut flags2,
            99,
            || panic!("empty slot"),
            || 5,
        );
        assert_eq!((ret, flags2), (0, 0xFF));

        let mut state = 7i32;
        let mut aux = 0x99u32;
        let mut tail = 0x1234u32;
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_55c010_teardown_r89(
            10,
            20,
            |a, b| {
                log.borrow_mut().push(format!("base:{a}:{b}"));
                1
            },
            false,
            || panic!("hook off"),
            true,
            || {
                log.borrow_mut().push("window".into());
                2
            },
            &mut state,
            &mut aux,
            &mut tail,
            |v| log.borrow_mut().push(format!("cleanup:{v:#x}")),
            || {
                log.borrow_mut().push("finalize".into());
                3
            },
        );
        assert_eq!((ret, state, aux, tail), (3, 0, 0, 0));
        assert_eq!(
            *log.borrow(),
            vec![
                "base:10:20".to_string(),
                "window".to_string(),
                "cleanup:0x99".to_string(),
                "finalize".to_string()
            ]
        );
        let mut state = 7;
        let mut aux = 0x99;
        let mut tail = 0x1234;
        let ret = sub_55c010_teardown_r89(
            1,
            2,
            |_, _| 1,
            true,
            || 0x333,
            true,
            || panic!("hook must return early"),
            &mut state,
            &mut aux,
            &mut tail,
            |_| panic!("hook must return early"),
            || panic!("hook must return early"),
        );
        assert_eq!((ret, state, aux, tail), (0x333, 7, 0x99, 0x1234));

        let render_log = RefCell::new(Vec::<String>::new());
        let ret = sub_537820_render_r89(
            [10, 20, 30, 40, 50, 60, 70, 80],
            1,
            |s, v| render_log.borrow_mut().push(format!("begin:{s}:{v}")),
            |args| {
                render_log.borrow_mut().push(format!("render:{args:?}"));
                0x123
            },
            |s, v| {
                render_log.borrow_mut().push(format!("end:{s}:{v}"));
                0x456
            },
        );
        assert_eq!(ret, 0x456);
        assert_eq!(
            *render_log.borrow(),
            vec![
                "begin:6:1".to_string(),
                "render:[10, 20, 50, 50, 50, 60, 70, 80]".to_string(),
                "end:6:0".to_string()
            ]
        );
        let ret = sub_537820_render_r89(
            [1, 2, 3, 4, 5, 6, 7, 8],
            8,
            |_, _| panic!("bit 0 clear"),
            |args| {
                assert_eq!(args[2], 5);
                assert_eq!(args[3], 5);
                0x789
            },
            |_, _| panic!("bit 0 clear"),
        );
        assert_eq!(ret, 0x789);
    }

    #[test]
    fn iter_lookup_and_gate_state_machine() {
        let mut cache = [0i32; 50];
        let mut first_calls = 0;
        let mut next_calls = 0;
        let ret = sub_4734f0_lookup_r89(
            3,
            &mut cache,
            || {
                first_calls += 1;
                10
            },
            || {
                next_calls += 1;
                10 * (next_calls + 1)
            },
        );
        assert_eq!(ret, 40);
        assert_eq!((first_calls, next_calls, cache[3]), (1, 3, 40));
        let ret = sub_4734f0_lookup_r89(
            3,
            &mut cache,
            || panic!("cache hit"),
            || panic!("cache hit"),
        );
        assert_eq!(ret, 40);
        assert_eq!(
            sub_4734f0_lookup_r89(-1, &mut cache, || panic!("oob"), || panic!("oob")),
            0
        );
        assert_eq!(
            sub_4734f0_lookup_r89(50, &mut cache, || panic!("oob"), || panic!("oob")),
            0
        );
        cache[4] = 0;
        let mut first_calls = 0;
        let ret = sub_4734f0_lookup_r89(
            4,
            &mut cache,
            || {
                first_calls += 1;
                7
            },
            || 0,
        );
        assert_eq!((ret, cache[4], first_calls), (0, 0, 1));

        // pairfinal initial state: mode=0, budget=0x118, spent=4, slot0=0x119.
        let mut state = Sub5218e0StateR89 {
            mode_7c4bec: 0,
            budget_8574d0: 0x118,
            spent_8574f4: 4,
            extra_8574f8: 0,
            slots_8574d4: [0x119, 0, 0, 0],
            tail_8574d8: 4,
            branch_7c4d40: 0,
            net_state_82651c: 0,
            active_player_7c4d24: 0,
            gate_5bf270: 0,
            counter_857500: 0,
        };
        assert_eq!(sub_5218e0_gate_r89(&mut state, 0), 0);
        // 280+4=284 > 281, so the pairfinal gate is closed.
        let mut state = Sub5218e0StateR89 {
            mode_7c4bec: 1,
            budget_8574d0: 10,
            spent_8574f4: 20,
            extra_8574f8: 0,
            slots_8574d4: [30, 0, 0, 0],
            tail_8574d8: 0,
            branch_7c4d40: 0,
            net_state_82651c: 0,
            active_player_7c4d24: 0,
            gate_5bf270: 0,
            counter_857500: 0,
        };
        assert_eq!(sub_5218e0_gate_r89(&mut state, 0), 1);
        assert_eq!(sub_5218e0_gate_r89(&mut state, 1), 0);

        let mut state = Sub5218e0StateR89 {
            mode_7c4bec: 2,
            budget_8574d0: 10,
            spent_8574f4: 0,
            extra_8574f8: 5,
            slots_8574d4: [0, 15, 0, 0],
            tail_8574d8: 0,
            branch_7c4d40: 1,
            net_state_82651c: 0,
            active_player_7c4d24: 0,
            gate_5bf270: 0,
            counter_857500: 0,
        };
        assert_eq!(sub_5218e0_gate_r89(&mut state, 1), 1);
        state.branch_7c4d40 = 0;
        state.net_state_82651c = 0;
        state.active_player_7c4d24 = 2;
        state.counter_857500 = 5;
        state.extra_8574f8 = 0;
        state.slots_8574d4[2] = 0;
        assert_eq!(sub_5218e0_gate_r89(&mut state, 2), 1);
        assert_eq!(state.counter_857500, 2);

        state.net_state_82651c = 1;
        state.active_player_7c4d24 = 0;
        state.gate_5bf270 = 0;
        state.extra_8574f8 = 3;
        state.counter_857500 = 5;
        assert_eq!(sub_5218e0_gate_r89(&mut state, 0), 1);
        assert_eq!(state.counter_857500, 2);
        state.gate_5bf270 = 1;
        state.active_player_7c4d24 = 0;
        state.budget_8574d0 = 10;
        state.spent_8574f4 = 0;
        state.extra_8574f8 = 0;
        state.slots_8574d4 = [29, 0, 0, 0];
        assert_eq!(sub_5218e0_gate_r89(&mut state, 0), 1);
        assert_eq!(sub_5218e0_gate_r89(&mut state, 1), 1);
        state.budget_8574d0 = 30;
        assert_eq!(sub_5218e0_gate_r89(&mut state, 1), 1);
        assert_eq!(sub_5218e0_gate_r89(&mut state, 0), 1);
        state.gate_5bf270 = 0;
        assert_eq!(sub_5218e0_gate_r89(&mut state, 1), 0);
    }

    #[test]
    fn audio_setup_and_ui_init_forwarding() {
        let mut state = Sub41fd40StateR89 {
            handle_5cea7c: 0x111,
            result_5ceb90: 9,
        };
        let log = RefCell::new(Vec::<String>::new());
        // pairfinal: dword_7C3C18=0, dword_5AEBF8=1.
        sub_41fd40_setup_r89(
            0,
            1,
            0x99,
            |this, ms| log.borrow_mut().push(format!("prepare:{this}:{ms}")),
            || 1000,
            || {
                log.borrow_mut().push("alloc".into());
                0x555
            },
            |deadline| {
                log.borrow_mut().push(format!("arm:{deadline}"));
                -1
            },
            || log.borrow_mut().push("release".into()),
            &mut state,
        );
        assert_eq!((state.handle_5cea7c, state.result_5ceb90), (0, -1));
        assert_eq!(
            *log.borrow(),
            vec![
                "prepare:153:300".to_string(),
                "alloc".to_string(),
                "arm:205800".to_string(),
                "release".to_string()
            ]
        );
        let mut log2 = Vec::new();
        sub_41fd40_setup_r89(
            0,
            1,
            1,
            |_, _| {},
            || 0,
            || 0x666,
            |_| 5,
            || log2.push("release"),
            &mut state,
        );
        assert_eq!((state.handle_5cea7c, state.result_5ceb90), (0x666, 5));
        assert!(log2.is_empty());
        let mut untouched = state;
        sub_41fd40_setup_r89(
            1,
            1,
            0,
            |_, _| panic!("disabled"),
            || 0,
            || 0,
            |_| 0,
            || {},
            &mut untouched,
        );
        sub_41fd40_setup_r89(
            0,
            0,
            0,
            |_, _| panic!("disabled"),
            || 0,
            || 0,
            |_| 0,
            || {},
            &mut untouched,
        );
        assert_eq!(untouched, state);

        let mut global_state = 99i32;
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_438ac0_init_r89(
            0,
            0xABCD,
            &mut global_state,
            || {
                log.borrow_mut().push("probe".into());
                5
            },
            |qfs| log.borrow_mut().push(format!("qfs:{qfs:#x}")),
            || {
                log.borrow_mut().push("finish".into());
                42
            },
        );
        assert_eq!((ret, global_state), (42, 42));
        assert_eq!(
            *log.borrow(),
            vec![
                "probe".to_string(),
                "qfs:0xabcd".to_string(),
                "finish".to_string()
            ]
        );
        global_state = 7;
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_438ac0_init_r89(
            1,
            0,
            &mut global_state,
            || {
                log.borrow_mut().push("probe".into());
                6
            },
            |_| log.borrow_mut().push("qfs".into()),
            || {
                log.borrow_mut().push("finish".into());
                99
            },
        );
        assert_eq!((ret, global_state), (6, 0));
        assert_eq!(*log.borrow(), vec!["probe".to_string()]);

        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_438ba0_sequence_r89(
            || log.borrow_mut().push("first".into()),
            |v| {
                log.borrow_mut()
                    .push(if v == 0 { "second:0" } else { "second:bad" }.into())
            },
            || {
                log.borrow_mut().push("tail".into());
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(
            *log.borrow(),
            vec![
                "first".to_string(),
                "second:0".to_string(),
                "tail".to_string()
            ]
        );
    }

    #[test]
    fn magic_patch_and_profile_selection() {
        let mut prepared = false;
        let mut a2 = vec![0u8; 2340];
        a2[2276..2280].copy_from_slice(&[30, 0xBE, 70, 127]);
        let mut a3 = vec![0u8; 64];
        a3[0] = 2;
        a3[12..16].copy_from_slice(&[2, 0, 2, 0]);
        let start = 20usize;
        a3[start..start + 4].copy_from_slice(&[100, 0x96, 0xBE, 0xFF]);
        a3[start + 4..start + 8].copy_from_slice(&[1, 2, 3, 4]);
        a3[start + 8..start + 12].copy_from_slice(&[100, 0x96, 0xBE, 0xFF]);
        a3[start + 12..start + 16].copy_from_slice(&[9, 9, 9, 9]);
        let ret = sub_508610_magic_patch_r89(
            0x55,
            Some(&mut a2),
            Some(&mut a3),
            |input, value, dword| {
                assert_eq!(input, 0x55);
                prepared = true;
                *value = 0xCAFE_BABEu32 as i32;
                *dword = 0x1122_3344i32;
            },
        );
        assert!(prepared);
        assert_eq!(ret, 15);
        assert_eq!(&a3[start..start + 4], &[0x44, 0x33, 0x22, 0x11]);
        assert_eq!(&a3[start + 4..start + 8], &[1, 2, 3, 4]);
        assert_eq!(&a3[start + 8..start + 12], &[0x44, 0x33, 0x22, 0x11]);
        assert_eq!(&a3[start + 12..start + 16], &[9, 9, 9, 9]);
        for j in 0..16usize {
            let pos = 2276 + 4 * j;
            assert_eq!(&a2[pos..pos + 4], &[0xBE, 0xBA, 0xFE, 0xCA]);
        }
        // Wrong marker leaves both buffers and the return value untouched.
        let mut untouched_a2 = vec![0u8; 2340];
        let mut untouched_a3 = vec![7u8; 64];
        let before = untouched_a3.clone();
        let ret = sub_508610_magic_patch_r89(
            0x77,
            Some(&mut untouched_a2),
            Some(&mut untouched_a3),
            |_, _, _| panic!("marker mismatch must not prepare"),
        );
        assert_eq!(ret, 0x77);
        assert_eq!(untouched_a3, before);
        assert!(!prepared || untouched_a2.iter().all(|&b| b == 0));
        assert_eq!(
            sub_508610_magic_patch_r89(0x88, None, None, |_, _, _| panic!(
                "null arguments must return input"
            )),
            0x88
        );

        let mut state = Sub42e680StateR89 {
            current_5cf08c: 0,
            counter_5ae974: 64,
            profile_7c4ce4: 0,
        };
        let profiles = [[0x0d, 0x0f, 0x14], [1, 2, 3]];
        // pairfinal: current=0, counter=64, kind=0, profile[0][0]=0x0D.
        let events = RefCell::new(Vec::<String>::new());
        assert_eq!(
            sub_42e680_select_r89(
                0,
                &mut state,
                &profiles,
                |v| events.borrow_mut().push(format!("branch:{v}")),
                || {
                    events.borrow_mut().push("touch".into());
                    1
                },
                |v| events.borrow_mut().push(format!("peer:{v}")),
            ),
            0
        );
        assert!(events.borrow().is_empty());
        assert_eq!(state.counter_5ae974, 64);

        let mut state = Sub42e680StateR89 {
            current_5cf08c: 2,
            counter_5ae974: 10,
            profile_7c4ce4: 0,
        };
        events.borrow_mut().clear();
        let ret = sub_42e680_select_r89(
            1,
            &mut state,
            &profiles,
            |v| events.borrow_mut().push(format!("branch:{v}")),
            || {
                events.borrow_mut().push("touch".into());
                9
            },
            |v| events.borrow_mut().push(format!("peer:{v}")),
        );
        assert_eq!(
            (ret, state.current_5cf08c, state.counter_5ae974),
            (9, 1, 10)
        );
        assert_eq!(
            *events.borrow(),
            vec![
                "branch:false".to_string(),
                "touch".to_string(),
                "peer:-1".to_string(),
                "touch".to_string(),
                "touch".to_string()
            ]
        );

        let mut state = Sub42e680StateR89 {
            current_5cf08c: 0,
            counter_5ae974: 60,
            profile_7c4ce4: 0,
        };
        let ret = sub_42e680_select_r89(0, &mut state, &profiles, |_| {}, || 0x44, |_| {});
        assert_eq!((ret, state.counter_5ae974), (0x44, 64));
    }

    #[test]
    fn fixed_startup_shutdown_sequences_keep_order() {
        let mut ids = Vec::new();
        let ret = sub_511580_sequence_r89(|id| ids.push(id), || 0x123);
        assert_eq!(ret, 0x123);
        assert_eq!(ids, vec![0, 1, 2, 1, 3, 1, 4, 1, 5, 6]);

        let mut ids = Vec::new();
        let ret = sub_504b00_sequence_r89(|id| ids.push(id), || 0x456);
        assert_eq!(ret, 0x456);
        assert_eq!(ids, vec![0, 1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn table_fold_helpers_match_pairfinal_sine_table() {
        assert_eq!(PAIRFINAL_TABLE_5C6884_R89[0], 0);
        assert_eq!(PAIRFINAL_TABLE_5C6884_R89[1], 402);
        assert_eq!(PAIRFINAL_TABLE_5C6884_R89[64], 25079);
        assert_eq!(PAIRFINAL_TABLE_5C6884_R89[128], 46340);
        assert_eq!(PAIRFINAL_TABLE_5C6884_R89[255], 65534);
        for (input, expected) in [
            (0, 0),
            (64, 402),
            (100, 628),
            (128, 804),
            (256, 1608),
            (1024, 6423),
            (4096, 25079),
            (10000, 53638),
            (-1, -7),
            (-64, -402),
            (-100, -629),
        ] {
            assert_eq!(
                sub_54ce80_angle_r89(input, &PAIRFINAL_TABLE_5C6884_R89),
                expected,
                "sub_54CE80 input {input}"
            );
        }
        for (a1, a2, expected) in [
            (0, 100, (100u32, 100u32, 0i32)),
            (64, 100, (99, 100, 402)),
            (100, 100, (99, 100, 402)),
            (256, 100, (97, 102, 1608)),
            (1024, 100, (90, 109, 6423)),
            (4096, 100, (61, 127, 25079)),
            (10000, 100, (18, 127, 53581)),
            (-64, 100, (100, 99, -402)),
            (-100, 100, (101, 98, -804)),
        ] {
            assert_eq!(
                sub_586a40_mix_r89(a1, a2, &PAIRFINAL_TABLE_5C6884_R89),
                expected,
                "sub_586A40 input {a1}/{a2}"
            );
        }
    }

    #[test]
    fn queue_submit_gate_models_payload_and_wait() {
        let mut submitted = None;
        let mut waited = 0;
        let ret = sub_517360_submit_r89(
            1,
            None,
            0x22,
            0x33,
            1,
            1,
            |record, a3| {
                submitted = Some((record, a3));
                0
            },
            || waited += 1,
        );
        assert_eq!((ret, waited), (0, 0));
        assert_eq!(submitted, Some((None, 0x22)));

        let mut payload = [0i32; 20];
        for (i, v) in payload.iter_mut().enumerate() {
            *v = i as i32 + 1;
        }
        let mut submitted = None;
        let ret = sub_517360_submit_r89(
            1,
            Some(payload),
            0x22,
            0x33,
            1,
            1,
            |record, a3| {
                submitted = Some((record, a3));
                7
            },
            || waited += 1,
        );
        assert_eq!((ret, waited), (1, 1));
        let (record, a3) = submitted.expect("callback must run");
        assert_eq!(a3, 0);
        let mut expected = payload;
        expected[19] = 0x33;
        assert_eq!(record, Some(expected));
        waited = 0;
        let mut no_submit = 0;
        let ret = sub_517360_submit_r89(
            0,
            None,
            0,
            0,
            1,
            1,
            |_, _| {
                no_submit += 1;
                0
            },
            || waited += 1,
        );
        assert_eq!((ret, waited, no_submit), (1, 1, 0));
        assert_eq!(
            sub_517360_submit_r89(
                1,
                None,
                0,
                0,
                0,
                1,
                |_, _| panic!("gate"),
                || panic!("gate")
            ),
            0
        );
        assert_eq!(
            sub_517360_submit_r89(
                1,
                None,
                0,
                0,
                1,
                0,
                |_, _| panic!("gate"),
                || panic!("gate")
            ),
            0
        );
    }
}
