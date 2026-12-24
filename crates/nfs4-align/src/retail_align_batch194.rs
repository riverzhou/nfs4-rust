//! Retail 4.50 alignment batch 194 (`0x00401000..0x00480000`).
//!
//! Every function below is still `untouched` in
//! `docs/data/function_inventory.json`, is non-library, non-thunk and has a
//! Hex-Rays output under `re/decompiled/all/`.  Constants tagged "pairfinal"
//! were read from `build/rdc/pairfinal.full.bin` (virtual addresses follow the
//! `pairfinal.full.bin.ranges.json` map).  All assertions are numeric integer,
//! bit or float formulas taken from the decompiled instruction stream; no
//! rendering metric is used.
//!
//! Functions that only forward a call are represented with closure arguments
//! so their argument order / return value can be asserted without the real
//! callee.  Those rows are reported as `partial` in the ledger because the
//! callee itself is not modeled here.

const SUB_401010_NMEMNEED: usize = 0x0040_1010;
const UNK_8AA36C: usize = 0x008A_A36C;
const SUB_4654B0: usize = 0x0046_54B0;

#[inline]
fn read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

#[inline]
fn write_u32_le(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

// ---------------------------------------------------------------------------
// 0x00401020 -- allocator boot + global copy
// ---------------------------------------------------------------------------

/// `sub_401020` (0x00401020): invoke the 8-argument allocator registration
/// with `(8, 32, 0, 0, 0, 0, 1, __nmemneed@0x401010)`, then copy
/// `dword_9E6C4C` into `dword_9E6C50` and return the first result.
///
/// pairfinal: `0x9E6C4C = 0x9E6C50 = 0x052E0040` (86900800).
pub fn sub_401020(
    alloc: impl FnOnce(i32, i32, i32, i32, i32, i32, i32, usize) -> i32,
    dword_9e6c4c: u32,
    dword_9e6c50: &mut u32,
) -> i32 {
    let result = alloc(8, 32, 0, 0, 0, 0, 1, SUB_401010_NMEMNEED);
    *dword_9e6c50 = dword_9e6c4c;
    result
}

// ---------------------------------------------------------------------------
// 0x004010A0 -- tail forward to sub_401060
// ---------------------------------------------------------------------------

/// `sub_4010A0` (0x004010A0): `return sub_401060(a1);`.
pub fn sub_4010a0(a1: usize, call: impl FnOnce(usize) -> i32) -> i32 {
    call(a1)
}

// ---------------------------------------------------------------------------
// 0x00412E80 -- player flag gate plus one-bit state toggle
// ---------------------------------------------------------------------------

/// Runtime state used by [`sub_412e80`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub412e80State {
    /// `dword_5ACE20` — pairfinal: 1.
    pub dword_5ace20: u32,
    /// `dword_7C4BEC` — pairfinal: 0.
    pub dword_7c4bec: u32,
}

/// `sub_412E80` (0x00412E80): `v2 = flags0 & 0x20`; when
/// `dword_7C4BEC == 1` also OR in `flags1 & 0x20`.  A set gate forces
/// `dword_5ACE20 = 1` and calls `sub_5251B0()`; otherwise
/// `v0 = (dword_5ACE20 == 0); dword_5ACE20 = v0;` and the result selects
/// `sub_5251B0()` (when `v0`) or `sub_5251C0()`.
pub fn sub_412e80(
    flags0: u32,
    flags1: u32,
    state: &mut Sub412e80State,
    notify_1b0: impl FnOnce() -> i32,
    notify_1c0: impl FnOnce() -> i32,
) -> i32 {
    let mut v2 = flags0 & 0x20;
    if state.dword_7c4bec == 1 {
        v2 |= flags1 & 0x20;
    }
    if v2 != 0 {
        state.dword_5ace20 = 1;
        return notify_1b0();
    }
    let v0 = state.dword_5ace20 == 0;
    state.dword_5ace20 = u32::from(v0);
    if v0 {
        notify_1b0()
    } else {
        notify_1c0()
    }
}

// ---------------------------------------------------------------------------
// 0x00402000 -- racer list node linking
// ---------------------------------------------------------------------------

/// `sub_402000` (0x00402000): when bit 2 of `a2[504]` is set call the
/// `sub_4017D0(a1, a2, a3)` hook, then `sub_401DC0(a2)`, store the two
/// cross links at `+2580` and return `a2`.
pub fn sub_402000(
    a1: &mut [u8],
    a2: &mut [u8],
    a3: i32,
    mut on_flag: impl FnMut(usize, usize, i32),
    mut init: impl FnMut(usize),
) -> usize {
    let a1_ptr = a1.as_ptr() as usize;
    let a2_ptr = a2.as_ptr() as usize;
    if a2[504] & 4 != 0 {
        on_flag(a1_ptr, a2_ptr, a3);
    }
    init(a2_ptr);
    write_u32_le(a2, 2580, a1_ptr as u32);
    write_u32_le(a1, 2580, a2_ptr as u32);
    a2_ptr
}

// ---------------------------------------------------------------------------
// 0x004038A0 -- tail forward to sub_403430
// ---------------------------------------------------------------------------

/// `sub_4038A0` (0x004038A0): `return sub_403430(a1);`.
pub fn sub_4038a0(a1: usize, call: impl FnOnce(usize) -> i32) -> i32 {
    call(a1)
}

// ---------------------------------------------------------------------------
// 0x0040A2C0 / 0x0040CD10 -- zero-argument forwarders
// ---------------------------------------------------------------------------

/// `sub_40A2C0` (0x0040A2C0): `return sub_40A1A0();`.
pub fn sub_40a2c0(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_40CD10` (0x0040CD10): `return sub_40CD20();`.
pub fn sub_40cd10(call: impl FnOnce() -> i32) -> i32 {
    call()
}

// ---------------------------------------------------------------------------
// 0x00410270 -- member reset sized 76
// ---------------------------------------------------------------------------

/// `sub_410270` (0x00410270): `return sub_547C8C(this, 76);`.
pub fn sub_410270(this: usize, call: impl FnOnce(usize, i32) -> i32) -> i32 {
    call(this, 76)
}

// ---------------------------------------------------------------------------
// 0x00413EF0 -- four-argument audio command wrapper
// ---------------------------------------------------------------------------

/// `sub_413EF0` (0x00413EF0): `return sub_413550(0, 0, 0, a1);`.
pub fn sub_413ef0(a1: i32, call: impl FnOnce(i32, i32, i32, i32) -> i32) -> i32 {
    call(0, 0, 0, a1)
}

// ---------------------------------------------------------------------------
// 0x004160C0 -- forward (a1, a2), return a2
// ---------------------------------------------------------------------------

/// `sub_4160C0` (0x004160C0): `sub_415FE0(a1, a2); return a2;`.
pub fn sub_4160c0(a1: usize, a2: usize, call: impl FnOnce(usize, usize)) -> usize {
    call(a1, a2);
    a2
}

// ---------------------------------------------------------------------------
// 0x004293F0 -- argument permutation before sub_546F60
// ---------------------------------------------------------------------------

/// `sub_4293F0` (0x004293F0): `sub_546F60(a3, a2, a1, a2)` — note the second
/// argument is passed twice.
pub fn sub_4293f0(
    a1: usize,
    a2: usize,
    a3: usize,
    call: impl FnOnce(usize, usize, usize, usize) -> i32,
) -> i32 {
    call(a3, a2, a1, a2)
}

// ---------------------------------------------------------------------------
// 0x00429EF0 -- flag-gated audio call argument
// ---------------------------------------------------------------------------

/// `sub_429EF0` (0x00429EF0): `v1 = byte_5AEBF1 ? dword_7C3CFC : 0`, then
/// `sub_4200A0(98, v1, this, 0)`.
///
/// pairfinal: `byte_5AEBF1 = 1`, `dword_7C3CFC = 100`.
pub fn sub_429ef0(
    this: usize,
    byte_5aebf1: u8,
    dword_7c3cfc: i32,
    call: impl FnOnce(i32, i32, usize, i32) -> i32,
) -> i32 {
    let v1 = if byte_5aebf1 != 0 { dword_7c3cfc } else { 0 };
    call(98, v1, this, 0)
}

// ---------------------------------------------------------------------------
// 0x00431AB0 -- callee result pass-through with zero collapse
// ---------------------------------------------------------------------------

/// `sub_431AB0` (0x00431AB0): `v2 = sub_431820(this); return v2 != 0 ? v2 : 0;`
/// which is the identity on the callee result (negative values included).
pub fn sub_431ab0(this: usize, call: impl FnOnce(usize) -> i32) -> i32 {
    let v2 = call(this);
    if v2 != 0 {
        v2
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00431CF0 -- conditional release and zeroing of a three-dword object
// ---------------------------------------------------------------------------

/// `sub_431CF0` (0x00431CF0): null pointer returns the argument; otherwise a
/// non-zero `+4` handle is released and the object's three dwords are cleared,
/// then `sub_545B30()` supplies the result.
pub fn sub_431cf0(
    ptr: Option<&mut [u32; 3]>,
    mut release: impl FnMut(u32),
    finish: impl FnOnce() -> i32,
) -> i32 {
    match ptr {
        None => 0,
        Some(words) => {
            if words[1] != 0 {
                release(words[1]);
                words[1] = 0;
                words[0] = 0;
                words[2] = 0;
            }
            finish()
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0043A930 / 0x0043A960 -- identical two-argument forwarders
// ---------------------------------------------------------------------------

/// `sub_43A930` (0x0043A930): `return sub_547340(0, a2);` (`a1` unused).
pub fn sub_43a930(a2: i32, call: impl FnOnce(i32, i32) -> i32) -> i32 {
    call(0, a2)
}

/// `sub_43A960` (0x0043A960): second copy of `sub_547340(0, a2)`.
pub fn sub_43a960(a2: i32, call: impl FnOnce(i32, i32) -> i32) -> i32 {
    call(0, a2)
}

// ---------------------------------------------------------------------------
// 0x00448520 -- indirect call through `*(a1 + 1416)`
// ---------------------------------------------------------------------------

/// `sub_448520` (0x00448520): invoke the callback stored at `a1+1416` with
/// `a1` as its only argument and return its value.
pub fn sub_448520(a1: usize, callback: impl FnOnce(usize) -> i32) -> i32 {
    callback(a1)
}

// ---------------------------------------------------------------------------
// 0x0044F0E0 -- tail forward to sub_445C30
// ---------------------------------------------------------------------------

/// `sub_44F0E0` (0x0044F0E0): `return sub_445C30(this);`.
pub fn sub_44f0e0(this: usize, call: impl FnOnce(usize) -> i32) -> i32 {
    call(this)
}

// ---------------------------------------------------------------------------
// 0x0044F220 -- selection loop plus bit-mask XOR dispatch
// ---------------------------------------------------------------------------

/// Globals used by `sub_44F220` (all are values from the 4.50 runtime block).
#[derive(Debug, Clone, Default)]
pub struct Sub44f220State {
    /// `word_82650C` — pairfinal: 1.
    pub word_82650c: u16,
    /// `dword_82651C` — pairfinal: 0.
    pub dword_82651c: u32,
    /// `dword_826566` — upper 16 bits are the table length; pairfinal `0x10000`.
    pub dword_826566: u32,
    /// `dword_826524[]` — ids indexed from 1.
    pub dword_826524: Vec<u32>,
    /// `dword_82656A` — pairfinal: 0.
    pub dword_82656a: u32,
    /// `word_8264DA` — set to 1 when the fallback path runs.
    pub word_8264da: u16,
}

/// `sub_44F220` (0x0044F220):
/// * if `word_82650C != 0 && dword_82651C == 1`, for `i = 1..(dword_826566>>16)`
///   call `sub_4FB400(a3, a2)` for every table entry that differs from `a1`;
/// * if `*(u32*)(a2+4) != 1`, or `(1 << dword_82656A) ^ a2[1] == 0`, run
///   `sub_4E4FC0(a3, a2)` and set `word_8264DA = 1`; the XOR value is the
///   return value otherwise.  In the XOR path the low byte of `a3` is first
///   replaced by the low byte of `dword_82656A` (x86 shift masks the count).
pub fn sub_44f220<Skip, Fallback>(
    a1: u32,
    a2: &[u8],
    a3: i32,
    state: &mut Sub44f220State,
    mut skip: Skip,
    mut fallback: Fallback,
) -> i32
where
    Skip: FnMut(i32, usize),
    Fallback: FnMut(i32, usize) -> i32,
{
    let a2_ptr = a2.as_ptr() as usize;
    if state.word_82650c != 0 && state.dword_82651c == 1 {
        let count = state.dword_826566 >> 16;
        let mut i = 1u32;
        while i < count {
            let entry = state.dword_826524.get(i as usize).copied().unwrap_or(0);
            if entry != a1 {
                skip(a3, a2_ptr);
            }
            i += 1;
        }
    }
    if read_u32_le(a2, 4) != 1 {
        let result = fallback(a3, a2_ptr);
        state.word_8264da = 1;
        return result;
    }
    let xor_value = 1i32.wrapping_shl(state.dword_82656a) ^ i32::from(a2[1]);
    if xor_value != 0 {
        return xor_value;
    }
    let modified_a3 = (a3 & !0xFF) | (i32::from(state.dword_82656a as u8));
    let result = fallback(modified_a3, a2_ptr);
    state.word_8264da = 1;
    result
}

// ---------------------------------------------------------------------------
// 0x00451750..0x00451860 -- seven copies of the same three-argument shuffle
// ---------------------------------------------------------------------------

/// `sub_451750` (0x00451750): `return sub_4516E0(a1, a3, a2);`.
pub fn sub_451750(
    a1: usize,
    a2: usize,
    a3: usize,
    call: impl FnOnce(usize, usize, usize) -> i32,
) -> i32 {
    call(a1, a3, a2)
}

/// `sub_451770` (0x00451770): `return sub_4516E0(a1, a3, a2);`.
pub fn sub_451770(
    a1: usize,
    a2: usize,
    a3: usize,
    call: impl FnOnce(usize, usize, usize) -> i32,
) -> i32 {
    call(a1, a3, a2)
}

/// `sub_4517A0` (0x004517A0): `return sub_4516E0(a1, a3, a2);`.
pub fn sub_4517a0(
    a1: usize,
    a2: usize,
    a3: usize,
    call: impl FnOnce(usize, usize, usize) -> i32,
) -> i32 {
    call(a1, a3, a2)
}

/// `sub_4517D0` (0x004517D0): `return sub_4516E0(a1, a3, a2);`.
pub fn sub_4517d0(
    a1: usize,
    a2: usize,
    a3: usize,
    call: impl FnOnce(usize, usize, usize) -> i32,
) -> i32 {
    call(a1, a3, a2)
}

/// `sub_451800` (0x00451800): `return sub_4516E0(a1, a3, a2);`.
pub fn sub_451800(
    a1: usize,
    a2: usize,
    a3: usize,
    call: impl FnOnce(usize, usize, usize) -> i32,
) -> i32 {
    call(a1, a3, a2)
}

/// `sub_451830` (0x00451830): `return sub_4516E0(a1, a3, a2);`.
pub fn sub_451830(
    a1: usize,
    a2: usize,
    a3: usize,
    call: impl FnOnce(usize, usize, usize) -> i32,
) -> i32 {
    call(a1, a3, a2)
}

/// `sub_451860` (0x00451860): `return sub_4516E0(a1, a3, a2);`.
pub fn sub_451860(
    a1: usize,
    a2: usize,
    a3: usize,
    call: impl FnOnce(usize, usize, usize) -> i32,
) -> i32 {
    call(a1, a3, a2)
}

// ---------------------------------------------------------------------------
// 0x004519C0 -- walk enumerator indices until a zero result, always return 1
// ---------------------------------------------------------------------------

/// `sub_4519C0` (0x004519C0): call `sub_451120(nullptr, i, buffer)` for
/// `i = 0, 1, ...`; stop at the first zero result, calling `sub_452380()` after
/// every non-zero one.  Returns 1.
pub fn sub_4519c0(
    mut load: impl FnMut(usize, &mut [u32; 27]) -> i32,
    mut action: impl FnMut(),
) -> i32 {
    let mut buffer = [0u32; 27];
    let mut i = 0usize;
    loop {
        if load(i, &mut buffer) == 0 {
            break;
        }
        action();
        i += 1;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x004520F0 -- integer half converted through f32 to f64
// ---------------------------------------------------------------------------

/// `sub_4520F0` (0x004520F0): probe `sub_4510F0(nullptr, &a1, &local, 0)`;
/// on zero return `2.0`, otherwise call `sub_473450()`, read
/// `v5 = sub_475E50()`, compute `v5 / 2` with signed truncating integer
/// division, convert to f32 and widen to double.
pub fn sub_4520f0(
    a1: i32,
    mut probe: impl FnMut(i32) -> i32,
    side_effect: impl FnOnce(),
    half_source: impl FnOnce() -> i32,
) -> f64 {
    if probe(a1) == 0 {
        return 2.0;
    }
    side_effect();
    let v5 = half_source();
    let v9 = v5 / 2;
    f64::from(v9 as f32)
}

// ---------------------------------------------------------------------------
// 0x00452560 / 0x00453580 -- forwarding wrappers
// ---------------------------------------------------------------------------

/// `sub_452560` (0x00452560): `return sub_452480(a1, a2, a3, a4);`.
pub fn sub_452560(
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    call: impl FnOnce(usize, usize, usize, usize) -> i32,
) -> i32 {
    call(a1, a2, a3, a4)
}

/// `sub_453580` (0x00453580): `return sub_530080(this);` (64-bit result).
pub fn sub_453580(this: usize, call: impl FnOnce(usize) -> i64) -> i64 {
    call(this)
}

// ---------------------------------------------------------------------------
// 0x00459DF0 / 0x00460960 -- global-offset argument helpers
// ---------------------------------------------------------------------------

/// `sub_459DF0` (0x00459DF0): `return sub_5469D0(this, dword_6813C0);`.
///
/// pairfinal: `dword_6813C0 = 3512`.
pub fn sub_459df0(this: usize, dword_6813c0: u32, call: impl FnOnce(usize, u32) -> i32) -> i32 {
    call(this, dword_6813c0)
}

/// `sub_460960` (0x00460960): `return sub_4EC710(this, dword_6817F0 + 10);`.
///
/// pairfinal: `dword_6817F0 = 0`, so the argument is 10.
pub fn sub_460960(this: usize, dword_6817f0: u32, call: impl FnOnce(usize, u32) -> i32) -> i32 {
    call(this, dword_6817f0.wrapping_add(10))
}

// ---------------------------------------------------------------------------
// 0x0045E5A0 -- release call with size 16, then free, return 1
// ---------------------------------------------------------------------------

/// `sub_45E5A0` (0x0045E5A0): `sub_54D970(this, 16); plib_free_(); return 1;`.
pub fn sub_45e5a0(this: usize, release: impl FnOnce(usize, u32), free: impl FnOnce()) -> i32 {
    release(this, 16);
    free();
    1
}

// ---------------------------------------------------------------------------
// 0x00460580 -- tint wave derived from the frame counter
// ---------------------------------------------------------------------------

/// `sub_460580` (0x00460580), pairfinal derivative:
/// * `dword_68179E = 0` → `v6 = a2 - 0`;
/// * `dword_8287C0 = 8` (bit 0 clear);
/// * `dword_9E6D54 = 4066` → `2*4066 % 512 = 452`, `511 - 452 = 59`;
/// * tint word `v7 = (59 << 24) + 0xFFFFFF = 0x3BFFFFFF`.
///
/// When `a1 == 0` or bit 0 of `dword_8287C0` is set only the base draw
/// (`sub_536A10(a3, v6)`) runs; otherwise the base draw is followed by
/// `sub_536110(v7, v6)`.
pub fn sub_460580(
    a1: i32,
    a2: i32,
    a3: i32,
    dword_68179e: u32,
    dword_8287c0: u32,
    dword_9e6d54: u32,
    mut base_draw: impl FnMut(i32, i32) -> i32,
    mut tint_draw: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let v6 = a2.wrapping_sub((dword_68179e >> 17) as i32);
    if a1 == 0 || dword_8287c0 & 1 != 0 {
        return base_draw(a3, v6);
    }
    let wave = (2u32.wrapping_mul(dword_9e6d54) % 512) % 512;
    let v4 = if wave < 256 { wave } else { 511 - wave };
    let v7 = ((v4 << 24) as i32).wrapping_add(0x00FF_FFFF);
    base_draw(a3, v6);
    tint_draw(v7, v6)
}

// ---------------------------------------------------------------------------
// 0x00461060 -- pick a reusable handler for the first matching record
// ---------------------------------------------------------------------------

/// A record in `dword_681DD4[]` with the two accessed fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub461060Entry {
    pub address: usize,
    /// field at `+1100`
    pub field_1100: u32,
    /// field at `+492`
    pub field_492: u32,
}

/// The subject record whose `+1100` output and `+492` key are read/written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub461060Subject {
    pub field_1100: u32,
    pub field_492: u32,
}

/// `sub_461060` (0x00461060): scan `entries` in order; the first record with
/// non-zero `+1100` and `+492 == subject.+492` supplies
/// `sub_460F40(record)`; when no record matches, `sub_460FC0()` supplies the
/// result.  The result is stored into `subject.+1100` and returned.
///
/// pairfinal: `dword_681DD8 = 0` (`dword_681DD4` is not dereferenced), so the
/// captured snapshot follows the fresh-result branch.
pub fn sub_461060(
    subject: &mut Sub461060Subject,
    entries: &[Sub461060Entry],
    mut reuse: impl FnMut(usize) -> i32,
    fresh: impl FnOnce() -> i32,
) -> i32 {
    for entry in entries {
        if entry.field_1100 != 0 && entry.field_492 == subject.field_492 {
            let result = reuse(entry.address);
            subject.field_1100 = result as u32;
            return result;
        }
    }
    let result = fresh();
    subject.field_1100 = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x00461320 -- forward the float at a1[207] plus the constant parameter block
// ---------------------------------------------------------------------------

/// `sub_461320` (0x00461320): `sub_509BE0(a1, a2, a3, a1[207], &unk_8AA36C)`.
/// `a1[207]` is the f32 at byte offset `0x33C`; the last argument is the
/// static address `0x8AA36C`.
pub fn sub_461320(
    a1: &mut [i32],
    a2: usize,
    a3: usize,
    call: impl FnOnce(usize, usize, usize, i32, usize) -> i32,
) -> i32 {
    let a1_ptr = a1.as_ptr() as usize;
    let v = a1[207];
    call(a1_ptr, a2, a3, v, UNK_8AA36C)
}

// ---------------------------------------------------------------------------
// 0x00462600 -- store a 64-bit result at +88, return 0
// ---------------------------------------------------------------------------

/// `sub_462600` (0x00462600): `*(u32*)(a1 + 88) = sub_530080(a2); return 0;`.
pub fn sub_462600(a1: &mut [u8], a2: usize, call: impl FnOnce(usize) -> u32) -> i32 {
    let result = call(a2);
    write_u32_le(a1, 88, result);
    0
}

// ---------------------------------------------------------------------------
// 0x00462900 -- clear/set flag bit 0 from table lookup and v2[2] != -1
// ---------------------------------------------------------------------------

/// `sub_462900` (0x00462900): load a table with
/// `sub_451060(&dword_7C4B80, &dword_7C4CE0, v2, 0)`, clear bit 0 at `a1+8`,
/// then set it again and call `sub_477220()` only when the lookup result is
/// non-zero and `v2[2] != -1`.  Always returns 0.
pub fn sub_462900(
    a1: &mut [u8],
    mut load: impl FnMut(&mut [i32; 1721]) -> i32,
    on_hit: impl FnOnce(),
) -> i32 {
    let mut v2 = [0i32; 1721];
    let v4 = load(&mut v2);
    a1[8] &= !1u8;
    if v4 != 0 && v2[2] != -1 {
        a1[8] |= 1u8;
        on_hit();
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00464450 / 0x00465500 -- reset pair and handler registration
// ---------------------------------------------------------------------------

/// `sub_464450` (0x00464450): `sub_476B20(); sub_464200(a1); return 0;`.
pub fn sub_464450(a1: usize, before: impl FnOnce(), after: impl FnOnce(usize)) -> i32 {
    before();
    after(a1);
    0
}

/// `sub_465500` (0x00465500): register the constant handler
/// `sub_4654B0@0x004654B0` for `this` via `sub_482030` and return 2.
pub fn sub_465500(this: usize, register: impl FnOnce(usize, usize)) -> i32 {
    register(this, SUB_4654B0);
    2
}

// ---------------------------------------------------------------------------
// 0x004690D0 -- indirect five-argument dispatch
// ---------------------------------------------------------------------------

/// `sub_4690D0` (0x004690D0): call `dword_9E8008(a1, a2, a3, a4, a5)` and
/// return its value.  pairfinal maps `dword_9E8008` to a code pointer, so this
/// row stays `partial` until that target is identified.
pub fn sub_4690d0(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    call: impl FnOnce(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    call(a1, a2, a3, a4, a5)
}

// ---------------------------------------------------------------------------
// 0x00472B20 / 0x00472DC0 / 0x00472E30 / 0x004738B0 / 0x004739E0
// ---------------------------------------------------------------------------

/// `sub_472B20` (0x00472B20): `return sub_472AF0(sub_473450(a1));` (BOOL).
pub fn sub_472b20(
    a1: i32,
    lookup: impl FnOnce(i32) -> i32,
    finish: impl FnOnce(i32) -> bool,
) -> bool {
    let v2 = lookup(a1);
    finish(v2)
}

/// `sub_472DC0` (0x00472DC0): `v1 = sub_472920(a1); return sub_472DE0(a1, v1);`.
pub fn sub_472dc0(
    a1: i32,
    lookup: impl FnOnce(i32) -> i32,
    finish: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    let v1 = lookup(a1);
    finish(a1, v1)
}

/// `sub_472E30` (0x00472E30): `return sub_472E00(sub_473450(a1));`.
pub fn sub_472e30(
    a1: i32,
    lookup: impl FnOnce(i32) -> i32,
    finish: impl FnOnce(i32) -> i32,
) -> i32 {
    let v2 = lookup(a1);
    finish(v2)
}

/// `sub_4738B0` (0x004738B0): `v2 = sub_4734F0(a1); return v2 != 0 && sub_4737A0(v2);`.
/// The second call is skipped when the lookup returns zero.
pub fn sub_4738b0(
    a1: i32,
    lookup: impl FnOnce(i32) -> i32,
    finish: impl FnOnce(i32) -> bool,
) -> bool {
    let v2 = lookup(a1);
    v2 != 0 && finish(v2)
}

/// `sub_4739E0` (0x004739E0): `return sub_452030(this);`.
pub fn sub_4739e0(this: usize, call: impl FnOnce(usize) -> i32) -> i32 {
    call(this)
}

// ---------------------------------------------------------------------------
// 0x00473C20 / 0x00473C80 / 0x00473CD0 -- gated lookup + global flag test
// ---------------------------------------------------------------------------

/// `sub_473C20` (0x00473C20): if `dword_7C3C18 != 0` return false; otherwise
/// run `sub_4A1820(a2, buffer)` and return `result == 0 && sub_547DE0() != 0`.
///
/// pairfinal: `dword_7C3C18 = 0`.
pub fn sub_473c20(
    _a1: i32,
    a2: i32,
    dword_7c3c18: u32,
    lookup: impl FnOnce(i32, &mut [u8; 260]) -> i32,
    flag: impl FnOnce() -> i32,
) -> bool {
    if dword_7c3c18 != 0 {
        return false;
    }
    let mut buffer = [0u8; 260];
    let v5 = lookup(a2, &mut buffer);
    v5 == 0 && flag() != 0
}

/// `sub_473C80` (0x00473C80): same predicate with `sub_4A18E0(a2, buffer)`
/// (no early `dword_7C3C18` gate).
pub fn sub_473c80(
    _a1: i32,
    a2: i32,
    lookup: impl FnOnce(i32, &mut [u8; 260]) -> i32,
    flag: impl FnOnce() -> i32,
) -> bool {
    let mut buffer = [0u8; 260];
    let v5 = lookup(a2, &mut buffer);
    v5 == 0 && flag() != 0
}

/// `sub_473CD0` (0x00473CD0): same predicate with `sub_4A1880(a2, buffer)`.
pub fn sub_473cd0(
    _a1: i32,
    a2: i32,
    lookup: impl FnOnce(i32, &mut [u8; 260]) -> i32,
    flag: impl FnOnce() -> i32,
) -> bool {
    let mut buffer = [0u8; 260];
    let v5 = lookup(a2, &mut buffer);
    v5 == 0 && flag() != 0
}

// ---------------------------------------------------------------------------
// 0x00475AB0 -- format into the record buffer at +16
// ---------------------------------------------------------------------------

/// `sub_475AB0` (0x00475AB0): `result = sub_475A70(); if (result != 0)
/// return sprintf_(result + 16, a1, 256); return result;`.
pub fn sub_475ab0(
    a1: i32,
    lookup: impl FnOnce() -> usize,
    format: impl FnOnce(usize, i32, usize) -> i32,
) -> i32 {
    let result = lookup();
    if result != 0 {
        return format(result + 16, a1, 256);
    }
    result as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_401020_passes_the_eight_allocator_arguments_and_copies_pairfinal_global() {
        let mut slot = 0u32;
        let result = sub_401020(
            |a, b, c, d, e, f, g, h| {
                assert_eq!((a, b, c, d, e, f, g), (8, 32, 0, 0, 0, 0, 1));
                assert_eq!(h, 0x401010);
                0x1234_5678
            },
            0x052E_0040,
            &mut slot,
        );
        assert_eq!(result, 0x1234_5678);
        assert_eq!(slot, 0x052E_0040);
        assert_eq!(0x052E_0040u32, 86_900_800);
    }

    #[test]
    fn tiny_forwarders_preserve_values_and_argument_order() {
        assert_eq!(
            sub_4010a0(0x1111, |a| {
                assert_eq!(a, 0x1111);
                7
            }),
            7
        );
        assert_eq!(
            sub_4038a0(0x2222, |a| {
                assert_eq!(a, 0x2222);
                8
            }),
            8
        );
        assert_eq!(sub_40a2c0(|| 9), 9);
        assert_eq!(sub_40cd10(|| 10), 10);
        assert_eq!(
            sub_410270(0x3333, |p, n| {
                assert_eq!((p, n), (0x3333, 76));
                11
            }),
            11
        );
        assert_eq!(
            sub_413ef0(0x44, |a, b, c, d| {
                assert_eq!((a, b, c, d), (0, 0, 0, 0x44));
                12
            }),
            12
        );
        assert_eq!(
            sub_4160c0(0x55, 0x66, |a, b| assert_eq!((a, b), (0x55, 0x66))),
            0x66
        );
        assert_eq!(
            sub_4293f0(0x10, 0x20, 0x30, |a, b, c, d| {
                assert_eq!((a, b, c, d), (0x30, 0x20, 0x10, 0x20));
                13
            }),
            13
        );
        assert_eq!(
            sub_43a930(0x77, |a, b| {
                assert_eq!((a, b), (0, 0x77));
                14
            }),
            14
        );
        assert_eq!(
            sub_43a960(0x78, |a, b| {
                assert_eq!((a, b), (0, 0x78));
                15
            }),
            15
        );
        assert_eq!(
            sub_44f0e0(0x9999, |a| {
                assert_eq!(a, 0x9999);
                16
            }),
            16
        );
        assert_eq!(
            sub_448520(0xABCD, |a| {
                assert_eq!(a, 0xABCD);
                17
            }),
            17
        );
        assert_eq!(
            sub_4739e0(0xCAFE, |a| {
                assert_eq!(a, 0xCAFE);
                19
            }),
            19
        );
    }

    #[test]
    fn sub_412e80_flag_gate_and_toggle_match_pairfinal_state() {
        // pairfinal snapshot: dword_5ACE20=1, dword_7C4BEC=0.
        let mut state = Sub412e80State {
            dword_5ace20: 1,
            dword_7c4bec: 0,
        };
        let called = std::cell::RefCell::new(Vec::new());
        let r = sub_412e80(
            0x20,
            0,
            &mut state,
            || {
                called.borrow_mut().push("1b0");
                91
            },
            || {
                called.borrow_mut().push("1c0");
                92
            },
        );
        assert_eq!(r, 91);
        assert_eq!(*called.borrow(), ["1b0"]);
        assert_eq!(state.dword_5ace20, 1);

        called.borrow_mut().clear();
        let r = sub_412e80(
            0,
            0,
            &mut state,
            || {
                called.borrow_mut().push("1b0");
                91
            },
            || {
                called.borrow_mut().push("1c0");
                92
            },
        );
        assert_eq!(r, 92);
        assert_eq!(*called.borrow(), ["1c0"]);
        assert_eq!(state.dword_5ace20, 0);

        called.borrow_mut().clear();
        let r = sub_412e80(
            0,
            0,
            &mut state,
            || {
                called.borrow_mut().push("1b0");
                91
            },
            || {
                called.borrow_mut().push("1c0");
                92
            },
        );
        assert_eq!(r, 91);
        assert_eq!(*called.borrow(), ["1b0"]);
        assert_eq!(state.dword_5ace20, 1);

        // With dword_7C4BEC==1 the second player's bit 5 joins the gate.
        let mut state1 = Sub412e80State {
            dword_5ace20: 0,
            dword_7c4bec: 1,
        };
        called.borrow_mut().clear();
        let r = sub_412e80(
            0,
            0x20,
            &mut state1,
            || {
                called.borrow_mut().push("1b0");
                93
            },
            || {
                called.borrow_mut().push("1c0");
                94
            },
        );
        assert_eq!(r, 93);
        assert_eq!(*called.borrow(), ["1b0"]);
        assert_eq!(state1.dword_5ace20, 1);

        // With selector 0 the second player's flag is ignored.
        let mut state0 = Sub412e80State {
            dword_5ace20: 1,
            dword_7c4bec: 0,
        };
        called.borrow_mut().clear();
        let r = sub_412e80(
            0,
            0x20,
            &mut state0,
            || {
                called.borrow_mut().push("1b0");
                93
            },
            || {
                called.borrow_mut().push("1c0");
                94
            },
        );
        assert_eq!(r, 94);
        assert_eq!(*called.borrow(), ["1c0"]);
        assert_eq!(state0.dword_5ace20, 0);
    }

    #[test]
    fn sub_402000_gates_on_bit2_and_links_both_nodes() {
        let mut a1 = vec![0u8; 2584];
        let mut a2 = vec![0u8; 2584];
        a2[504] = 4;
        let mut flagged = Vec::new();
        let mut inits = 0;
        let p1 = a1.as_ptr() as usize;
        let p2 = a2.as_ptr() as usize;
        let returned = sub_402000(
            &mut a1,
            &mut a2,
            0x1234,
            |x, y, z| flagged.push((x, y, z)),
            |_| inits += 1,
        );
        assert_eq!(returned, p2);
        assert_eq!(flagged, [(p1, p2, 0x1234)]);
        assert_eq!(inits, 1);
        assert_eq!(read_u32_le(&a2, 2580), p1 as u32);
        assert_eq!(read_u32_le(&a1, 2580), p2 as u32);

        let mut a3 = vec![0u8; 2584];
        let mut a4 = vec![0u8; 2584];
        a4[504] = 0xFB; // bit 2 clear
        let mut flagged2 = 0;
        let p3 = a3.as_ptr() as usize;
        let p4 = a4.as_ptr() as usize;
        assert_eq!(
            sub_402000(&mut a3, &mut a4, 9, |_, _, _| flagged2 += 1, |_| {}),
            p4
        );
        assert_eq!(flagged2, 0);
        assert_eq!(read_u32_le(&a4, 2580), p3 as u32);
        assert_eq!(read_u32_le(&a3, 2580), p4 as u32);
    }

    #[test]
    fn sub_429ef0_selects_the_pairfinal_audio_argument() {
        let mut seen = Vec::new();
        let r = sub_429ef0(0x1000, 1, 100, |a, b, c, d| {
            seen.push((a, b, c, d));
            55
        });
        assert_eq!(r, 55);
        assert_eq!(seen, [(98, 100, 0x1000, 0)]);
        seen.clear();
        let r = sub_429ef0(0x2000, 0, 100, |a, b, c, d| {
            seen.push((a, b, c, d));
            56
        });
        assert_eq!(r, 56);
        assert_eq!(seen, [(98, 0, 0x2000, 0)]);
    }

    #[test]
    fn sub_431ab0_and_sub_431cf0_follow_the_decompiled_branches() {
        assert_eq!(sub_431ab0(1, |_| -7), -7);
        assert_eq!(sub_431ab0(1, |_| 0), 0);
        assert_eq!(sub_431ab0(1, |_| 0x1234), 0x1234);

        let mut words = [5u32, 0x900, 7];
        let mut released = Vec::new();
        let r = sub_431cf0(Some(&mut words), |h| released.push(h), || 42);
        assert_eq!(r, 42);
        assert_eq!(released, [0x900]);
        assert_eq!(words, [0, 0, 0]);

        let mut words2 = [5u32, 0, 7];
        let mut released2 = Vec::new();
        let r = sub_431cf0(Some(&mut words2), |h| released2.push(h), || 43);
        assert_eq!(r, 43);
        assert!(released2.is_empty());
        assert_eq!(words2, [5, 0, 7]);

        let r = sub_431cf0(None, |_| panic!("must not release"), || 44);
        assert_eq!(r, 0);
    }

    #[test]
    fn sub_44f220_reproduces_the_pairfinal_gate_and_xor_mask() {
        // pairfinal snapshot values: word_82650C=1, dword_82651C=0, dword_826566=0x10000.
        let mut state = Sub44f220State {
            word_82650c: 1,
            dword_82651c: 0,
            dword_826566: 0x10000,
            dword_826524: vec![0, 0x100, 0x200],
            dword_82656a: 0,
            word_8264da: 0,
        };
        let mut skips = Vec::new();
        let mut fallback_calls = 0;
        let a2 = [0xAAu8, 0x02, 0, 0, 1, 0, 0, 0];
        let r = sub_44f220(
            0x100,
            &a2,
            0x1122_3344,
            &mut state,
            |a, b| skips.push((a, b)),
            |_, _| {
                fallback_calls += 1;
                999
            },
        );
        // (1 << 0) ^ 0x02 == 3, no fallback, loop skipped because 82651C==0.
        assert_eq!(r, 3);
        assert_eq!(fallback_calls, 0);
        assert!(skips.is_empty());
        assert_eq!(state.word_8264da, 0);

        // dword_82656A=1 → (1 << 1) ^ 0x02 == 0 → fallback, low byte of a3 replaced.
        state.dword_82656a = 1;
        let a2_ptr = a2.as_ptr() as usize;
        let mut fallback_args = Vec::new();
        let r = sub_44f220(
            0x100,
            &a2,
            0x1122_3344,
            &mut state,
            |_, _| panic!("gate closed"),
            |a3, ptr| {
                fallback_args.push((a3, ptr));
                77
            },
        );
        assert_eq!(r, 77);
        assert_eq!(fallback_args, [(0x1122_3301, a2_ptr)]);
        assert_eq!(state.word_8264da, 1);

        // `*(a2+4) != 1` takes the fallback before the low-byte rewrite.
        state.word_8264da = 0;
        let a2_other = [0xAAu8, 0x02, 0, 0, 2, 0, 0, 0];
        let mut args2 = Vec::new();
        let r = sub_44f220(
            0x100,
            &a2_other,
            -3,
            &mut state,
            |_, _| panic!("gate closed"),
            |a3, _| {
                args2.push(a3);
                88
            },
        );
        assert_eq!(r, 88);
        assert_eq!(args2, [-3]);
        assert_eq!(state.word_8264da, 1);

        // Selection loop: length 3<<16, dword_826524=[0,0x100,0x200].
        let mut loop_state = Sub44f220State {
            word_82650c: 1,
            dword_82651c: 1,
            dword_826566: 3 << 16,
            dword_826524: vec![0, 0x100, 0x200],
            dword_82656a: 0,
            word_8264da: 0,
        };
        let a2_ok = [0u8, 2, 0, 0, 1, 0, 0, 0];
        let mut calls = Vec::new();
        let r = sub_44f220(
            0x100,
            &a2_ok,
            0x55,
            &mut loop_state,
            |a, b| calls.push((a, b)),
            |_, _| panic!("xor nonzero"),
        );
        assert_eq!(r, 3);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0], (0x55, a2_ok.as_ptr() as usize));
    }

    #[test]
    fn seven_shuffling_wrappers_pass_a1_a3_a2_and_forward_the_result() {
        macro_rules! check_shuffle {
            ($f:ident) => {
                assert_eq!(
                    $f(0xA1, 0xA2, 0xA3, |a, b, c| {
                        assert_eq!((a, b, c), (0xA1, 0xA3, 0xA2));
                        0x5A
                    }),
                    0x5A
                );
            };
        }
        check_shuffle!(sub_451750);
        check_shuffle!(sub_451770);
        check_shuffle!(sub_4517a0);
        check_shuffle!(sub_4517d0);
        check_shuffle!(sub_451800);
        check_shuffle!(sub_451830);
        check_shuffle!(sub_451860);
    }

    #[test]
    fn sub_4519c0_enumerates_until_zero_and_sub_4520f0_halves_integer() {
        let mut asks = Vec::new();
        let mut actions = 0;
        let r = sub_4519c0(
            |i, buffer| {
                asks.push(i);
                assert_eq!(buffer.len(), 27);
                if i < 2 {
                    1
                } else {
                    0
                }
            },
            || actions += 1,
        );
        assert_eq!(r, 1);
        assert_eq!(asks, [0, 1, 2]);
        assert_eq!(actions, 2);

        let mut sides = 0;
        let r = sub_4520f0(
            9,
            |a| {
                assert_eq!(a, 9);
                0
            },
            || sides += 1,
            || 7,
        );
        assert_eq!(r, 2.0);
        assert_eq!(sides, 0);
        let r = sub_4520f0(
            9,
            |a| {
                assert_eq!(a, 9);
                1
            },
            || sides += 1,
            || 7,
        );
        assert_eq!(r, 3.0);
        assert_eq!(sides, 1);
        let r = sub_4520f0(9, |_| 1, || {}, || 5);
        assert_eq!(r, 2.0);
        let r = sub_4520f0(9, |_| 1, || {}, || -3);
        assert_eq!(r, -1.0);
        // The wrapper widens a float32 result.
        let r = sub_4520f0(9, |_| 1, || {}, || 16_777_217);
        assert_eq!(r, 8_388_608.0);
    }

    #[test]
    fn sub_452560_and_sub_453580_forward_all_arguments() {
        assert_eq!(
            sub_452560(1, 2, 3, 4, |a, b, c, d| {
                assert_eq!((a, b, c, d), (1, 2, 3, 4));
                99
            }),
            99
        );
        assert_eq!(
            sub_453580(0x1234, |a| {
                assert_eq!(a, 0x1234);
                0x0000_0001_0000_0002
            }),
            0x0000_0001_0000_0002
        );
    }

    #[test]
    fn global_offset_helpers_match_pairfinal_values() {
        assert_eq!(
            sub_459df0(0x1000, 3512, |a, b| {
                assert_eq!((a, b), (0x1000, 3512));
                21
            }),
            21
        );
        assert_eq!(
            sub_460960(0x1000, 0, |a, b| {
                assert_eq!((a, b), (0x1000, 10));
                22
            }),
            22
        );
        assert_eq!(
            sub_460960(0x1000, 0xFFFF_FFF6, |_a, b| {
                assert_eq!(b, 0);
                23
            }),
            23
        );

        let order = std::cell::RefCell::new(Vec::new());
        let r = sub_45e5a0(
            0x2000,
            |p, n| {
                assert_eq!((p, n), (0x2000, 16));
                order.borrow_mut().push("release");
            },
            || order.borrow_mut().push("free"),
        );
        assert_eq!(r, 1);
        assert_eq!(*order.borrow(), ["release", "free"]);
    }

    #[test]
    fn sub_460580_tint_wave_matches_pairfinal_globals() {
        let mut base = Vec::new();
        let mut tint = Vec::new();
        let r = sub_460580(
            1,
            0x1234,
            0x77,
            0,
            8,
            4066,
            |a, b| {
                base.push((a, b));
                31
            },
            |a, b| {
                tint.push((a, b));
                32
            },
        );
        assert_eq!(r, 32);
        assert_eq!(base, [(0x77, 0x1234)]);
        assert_eq!(tint, [(0x3BFF_FFFF, 0x1234)]);
        // Explicitly re-derive the wave from the pairfinal value.
        let wave = (2 * 4066 % 512) % 512;
        assert_eq!(wave, 452);
        assert_eq!(511 - wave, 59);
        assert_eq!(((59u32) << 24) + 0xFF_FFFF, 0x3BFF_FFFF);

        // Plain draw path: a1 == 0.
        base.clear();
        tint.clear();
        assert_eq!(
            sub_460580(
                0,
                0x10,
                0x42,
                0,
                8,
                4066,
                |a, b| {
                    base.push((a, b));
                    33
                },
                |_, _| panic!("tint must not run")
            ),
            33
        );
        assert_eq!(base, [(0x42, 0x10)]);
        assert!(tint.is_empty());

        // Bit 0 of dword_8287C0 suppresses the tint pass too.
        base.clear();
        assert_eq!(
            sub_460580(
                1,
                0x10,
                0x42,
                0,
                9,
                4066,
                |a, b| {
                    base.push((a, b));
                    34
                },
                |_, _| panic!("tint must not run")
            ),
            34
        );
        assert_eq!(base, [(0x42, 0x10)]);

        // Shift of dword_68179E: 0x40000 >> 17 == 2.
        base.clear();
        assert_eq!(
            sub_460580(
                1,
                10,
                0x42,
                0x0004_0000,
                8,
                0,
                |a, b| {
                    base.push((a, b));
                    35
                },
                |v, b| {
                    tint.push((v, b));
                    36
                }
            ),
            36
        );
        assert_eq!(base, [(0x42, 8)]);
        assert_eq!(tint, [(0x00FF_FFFF, 8)]);

        // Half-wave values: wave 200 stays, wave 200 gives 200<<24 + 0xFFFFFF.
        let mut wave_tints = Vec::new();
        assert_eq!(
            sub_460580(
                1,
                1,
                1,
                0,
                8,
                100,
                |_, _| 1,
                |v, _| {
                    wave_tints.push(v);
                    37
                }
            ),
            37
        );
        assert_eq!(wave_tints, [0xC8FF_FFFFu32 as i32]);
        wave_tints.clear();
        assert_eq!(
            sub_460580(
                1,
                1,
                1,
                0,
                8,
                200,
                |_, _| 1,
                |v, _| {
                    wave_tints.push(v);
                    38
                }
            ),
            38
        );
        assert_eq!(wave_tints, [0x6FFF_FFFF]);
    }

    #[test]
    fn sub_461060_selects_reuse_or_fresh_result_and_writes_field_1100() {
        // pairfinal: dword_681DD8 == 0 → empty entry list → fresh result.
        let mut subject = Sub461060Subject {
            field_1100: 0xDEAD,
            field_492: 0x77,
        };
        let mut reused = Vec::new();
        let r = sub_461060(
            &mut subject,
            &[],
            |a| {
                reused.push(a);
                1
            },
            || 41,
        );
        assert_eq!(r, 41);
        assert!(reused.is_empty());
        assert_eq!(subject.field_1100, 41);

        let entries = [
            Sub461060Entry {
                address: 0x1000,
                field_1100: 0,
                field_492: 0x77,
            },
            Sub461060Entry {
                address: 0x2000,
                field_1100: 5,
                field_492: 0x76,
            },
            Sub461060Entry {
                address: 0x3000,
                field_1100: 9,
                field_492: 0x77,
            },
        ];
        subject.field_1100 = 0;
        let r = sub_461060(
            &mut subject,
            &entries,
            |a| {
                reused.push(a);
                42
            },
            || panic!("must reuse"),
        );
        assert_eq!(r, 42);
        assert_eq!(reused, [0x3000]);
        assert_eq!(subject.field_1100, 42);
    }

    #[test]
    fn sub_461320_passes_the_offset_33c_float_and_static_parameter_block() {
        let mut a1 = vec![0i32; 208];
        a1[207] = 0x1234_5678;
        let ptr = a1.as_ptr() as usize;
        let r = sub_461320(&mut a1, 0x2000, 0x3000, |p, a2, a3, v, k| {
            assert_eq!(p, ptr);
            assert_eq!((a2, a3), (0x2000, 0x3000));
            assert_eq!(v, 0x1234_5678);
            assert_eq!(k, 0x8AA36C);
            51
        });
        assert_eq!(r, 51);
        assert_eq!(207 * 4, 0x33C);
    }

    #[test]
    fn sub_462600_stores_the_result_at_offset_88() {
        let mut a1 = [0xAAu8; 92];
        let r = sub_462600(&mut a1, 0x4000, |p| {
            assert_eq!(p, 0x4000);
            0x1122_3344
        });
        assert_eq!(r, 0);
        assert_eq!(&a1[88..92], &[0x44, 0x33, 0x22, 0x11]);
        assert!(a1[..88].iter().all(|&b| b == 0xAA));
    }

    #[test]
    fn sub_462900_clears_and_conditionally_sets_bit0_of_byte_8() {
        // v4 != 0 and v2[2] != -1 → set bit0 and call the hook.
        let mut a1 = [0xFFu8; 12];
        let mut hits = 0;
        let r = sub_462900(
            &mut a1,
            |v2| {
                v2[2] = 0;
                1
            },
            || hits += 1,
        );
        assert_eq!(r, 0);
        assert_eq!(a1[8], 0xFF);
        assert_eq!(hits, 1);

        // v4 != 0 but v2[2] == -1 → bit0 stays clear.
        a1[8] = 0xFF;
        let r = sub_462900(
            &mut a1,
            |v2| {
                assert!(v2.iter().all(|&x| x == 0));
                v2[2] = -1;
                1
            },
            || hits += 1,
        );
        assert_eq!(r, 0);
        assert_eq!(a1[8], 0xFE);
        assert_eq!(hits, 1);

        // v4 == 0 even with v2[2] != -1 → bit0 stays clear.
        a1[8] = 0xFF;
        let r = sub_462900(
            &mut a1,
            |v2| {
                v2[2] = 7;
                0
            },
            || hits += 1,
        );
        assert_eq!(r, 0);
        assert_eq!(a1[8], 0xFE);
        assert_eq!(hits, 1);
        // Other bits of byte 8 are preserved (0xFF with bit0 cleared).
        assert_eq!(a1[8] & 0xFE, 0xFE);
    }

    #[test]
    fn sub_464450_and_sub_465500_keep_call_order_and_constant_handler() {
        let order = std::cell::RefCell::new(Vec::new());
        let r = sub_464450(
            0x900,
            || order.borrow_mut().push(0),
            |a| {
                assert_eq!(a, 0x900);
                order.borrow_mut().push(1)
            },
        );
        assert_eq!(r, 0);
        assert_eq!(*order.borrow(), [0, 1]);

        let r = sub_465500(0x800, |this, handler| {
            assert_eq!(this, 0x800);
            assert_eq!(handler, 0x4654B0);
        });
        assert_eq!(r, 2);
    }

    #[test]
    fn sub_4690d0_forwards_five_arguments() {
        assert_eq!(
            sub_4690d0(1, 2, 3, 4, 5, |a, b, c, d, e| {
                assert_eq!((a, b, c, d, e), (1, 2, 3, 4, 5));
                61
            }),
            61
        );
    }

    #[test]
    fn sub_472b20_sub_472dc0_sub_472e30_sub_4738b0_compose_lookups() {
        assert!(sub_472b20(
            5,
            |a| {
                assert_eq!(a, 5);
                7
            },
            |v| {
                assert_eq!(v, 7);
                true
            }
        ));
        assert!(!sub_472b20(5, |_| 7, |_| false));

        assert_eq!(
            sub_472dc0(
                5,
                |a| {
                    assert_eq!(a, 5);
                    -4
                },
                |a, b| {
                    assert_eq!((a, b), (5, -4));
                    71
                }
            ),
            71
        );
        assert_eq!(
            sub_472e30(
                5,
                |a| {
                    assert_eq!(a, 5);
                    12
                },
                |v| {
                    assert_eq!(v, 12);
                    72
                }
            ),
            72
        );

        let mut finish = 0;
        assert!(!sub_4738b0(
            5,
            |_| 0,
            |_| {
                finish += 1;
                true
            }
        ));
        assert_eq!(finish, 0);
        assert!(sub_4738b0(
            5,
            |_| 0x800,
            |v| {
                assert_eq!(v, 0x800);
                finish += 1;
                true
            }
        ));
        assert_eq!(finish, 1);
    }

    #[test]
    fn sub_473c20_sub_473c80_sub_473cd0_gate_lookup_and_flag() {
        // sub_473c20 with the pairfinal gate value dword_7C3C18 == 0.
        let mut looked = 0;
        assert!(sub_473c20(
            1,
            0x77,
            0,
            |a2, buf| {
                assert_eq!(a2, 0x77);
                assert_eq!(buf.len(), 260);
                looked += 1;
                0
            },
            || 1
        ));
        assert_eq!(looked, 1);
        assert!(!sub_473c20(1, 0x77, 0, |_, _| 0, || 0));
        let mut flag_called = 0;
        assert!(!sub_473c20(
            1,
            0x77,
            0,
            |_, _| 5,
            || {
                flag_called += 1;
                1
            }
        ));
        assert_eq!(flag_called, 0);
        // Non-zero gate returns false without calling either closure.
        assert!(!sub_473c20(
            1,
            0x77,
            1,
            |_, _| panic!("gate must short-circuit"),
            || panic!("gate must short-circuit")
        ));

        assert!(sub_473c80(
            1,
            0x88,
            |a2, buf| {
                assert_eq!(a2, 0x88);
                assert_eq!(buf.len(), 260);
                0
            },
            || 2
        ));
        assert!(!sub_473c80(1, 0x88, |_, _| 0, || 0));
        assert!(!sub_473c80(1, 0x88, |_, _| -1, || 2));

        assert!(sub_473cd0(
            1,
            0x99,
            |a2, buf| {
                assert_eq!(a2, 0x99);
                assert_eq!(buf.len(), 260);
                0
            },
            || 3
        ));
        assert!(!sub_473cd0(1, 0x99, |_, _| 4, || 3));
    }

    #[test]
    fn sub_475ab0_formats_at_plus_16_only_when_the_lookup_is_nonzero() {
        let r = sub_475ab0(
            0x55,
            || 0x1000,
            |dst, a1, size| {
                assert_eq!((dst, a1, size), (0x1010, 0x55, 256));
                7
            },
        );
        assert_eq!(r, 7);
        let r = sub_475ab0(0x55, || 0, |_, _, _| panic!("must not format"));
        assert_eq!(r, 0);
    }
}
