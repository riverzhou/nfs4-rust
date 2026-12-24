//! Retail 4.50 function alignment batch 243.
//!
//! All entries come from the untouched, non-library, non-thunk,
//! `decompiled_ok` rows in `docs/data/function_inventory.json` inside the
//! reserved window `0x00560000..0x00570000`.  Each section names the original
//! entry and ports the deterministic arithmetic stated by the Hex-Rays body in
//! `re/decompiled/all/`.  Parts that end in a Windows/engine callback are
//! modelled as a decision or pure arithmetic step and are reported as
//! `partial` in the ledger; closed formulas are reported as `verified`.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x005609DE: two 7-bit-lane buffers mixed into two output dwords per step
// ---------------------------------------------------------------------------

/// `sub_5609DE` @ `0x005609DE`.
///
/// The initial average is used before the loop; every iteration consumes
/// `a[i + 1]` and `b[i + 1]` and emits the low/high packed dwords from the
/// decompiled shifts (`>> 9`, `>> 1`, `<< 8`) with the fixed 0x7F lane masks.
pub fn sub_5609de_mix(a: &[u32], b: &[u32], count: usize) -> Vec<u32> {
    assert!(a.len() >= count + 1, "need count + 1 dwords in a");
    assert!(b.len() >= count + 1, "need count + 1 dwords in b");
    let mut out = Vec::with_capacity(count * 2);
    let mut cur = (a[0].wrapping_add(b[0]) >> 1) & 0x7f7f_7f7f;
    for i in 0..count {
        let prev = cur;
        cur = (a[i + 1].wrapping_add(b[i + 1]) >> 1) & 0x7f7f_7f7f;
        let v9 = (cur << 8) & 0x7f00_0000;
        let packed = (0x007f_0000 & (cur >> 8)) | v9 | (cur & 0x0000_7f7f);
        let sum = prev.wrapping_add(packed);
        let low = (0x007f_0000 & (sum >> 9)) | (prev & 0x7f00_7f7f);
        let high = v9 | (0x007f_7f7f & (sum >> 1));
        out.push(low);
        out.push(high);
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00560B18: process bootstrap version fields
// ---------------------------------------------------------------------------

/// `sub_560B18` @ `0x00560B18`, version unpacking fragment.
///
/// The body stores `GetVersion()` in `dword_5C61DF` and derives
/// `HIWORD(version)`, the two low bytes and `byte1 | (byte0 << 8)`.
pub fn sub_560b18_version_fields(version: u32) -> [u32; 5] {
    let lo = version & 0xff;
    let b1 = (version >> 8) & 0xff;
    [version, version >> 16, lo, b1, b1 | (lo << 8)]
}

/// TLS allocation failure only exits the process when no bootstrap handle was
/// supplied (`a1 == 0`); otherwise the zero result is returned.
pub fn sub_560b18_tls_failure_exits(tls_ok: bool, a1: u32) -> Option<bool> {
    if tls_ok {
        None
    } else {
        Some(a1 == 0)
    }
}

// ---------------------------------------------------------------------------
// 0x00563DC8: voice pan/volume field derivation
// ---------------------------------------------------------------------------

/// `sub_563DC8` @ `0x00563DC8`, signed volume scaling.
///
/// The body clamps the signed byte to -128..127, multiplies by `a6` and
/// divides by 127 with C truncation before storing the low byte.
pub fn sub_563dc8_volume_scale(volume: i32, factor: i32) -> i32 {
    let clamped = volume.clamp(-128, 127);
    factor.wrapping_mul(clamped) / 127
}

/// `sub_563DC8` pan centre branch: `(pan - 64) * gain + 64`, then add
/// `volume - 64` and clamp to 0..127 before the byte store.
pub fn sub_563dc8_pan_center(base_pan: i32, gain: i32, volume: i32) -> i32 {
    let centered = (base_pan - 64).wrapping_mul(gain).wrapping_add(64);
    centered.wrapping_add(volume).wrapping_sub(64).clamp(0, 127)
}

// ---------------------------------------------------------------------------
// 0x00564154: sound command list header bytes and region gate
// ---------------------------------------------------------------------------

/// `sub_564154` @ `0x00564154`.
///
/// `*(u32*)(a2 + 2) >> 24` and `*(u32*)(a2 + 3) >> 24` are bytes 5 and 6 of
/// the little-endian command buffer.  They provide the x/y coordinate tested
/// against the inclusive rectangle before dispatching a record.
pub fn sub_564154_header_point(header: &[u8]) -> (u8, u8) {
    assert!(header.len() >= 7, "command header needs bytes 5 and 6");
    (header[5], header[6])
}

/// Inclusive bounds test used by `sub_564154`: y in [v27, v28] and x in
/// [v29, v30], all comparisons signed 32-bit after zero extension of bytes.
pub fn sub_564154_in_window(x: u8, y: u8, ymin: u8, ymax: u8, xmin: u8, xmax: u8) -> bool {
    y >= ymin && y <= ymax && x >= xmin && x <= xmax
}

// ---------------------------------------------------------------------------
// 0x00564690: two-global gate around the active sound path
// ---------------------------------------------------------------------------

/// `sub_564690` @ `0x00564690`.
///
/// When `dword_9F0348 == null` or `dword_5C397C == 0` it tail-calls
/// `nullsub_5`; otherwise it runs `sub_564590` and `sub_5646C0`.
pub fn sub_564690_dispatch<T>(
    database_present: bool,
    sample_rate: u32,
    fallback: impl FnOnce() -> T,
    active: impl FnOnce() -> T,
) -> T {
    if !database_present || sample_rate == 0 {
        fallback()
    } else {
        active()
    }
}

// ---------------------------------------------------------------------------
// 0x00564704 / 0x00564868 / 0x005649F0: single-argument tail forwarders
// ---------------------------------------------------------------------------

/// `sub_564704` @ `0x00564704`: `return sub_564705(a1)`.
pub fn sub_564704_forward<T>(a1: T, callee: impl FnOnce(T) -> T) -> T {
    callee(a1)
}

/// `sub_564868` @ `0x00564868`: `return sub_564869(a1)`.
pub fn sub_564868_forward<T>(a1: T, callee: impl FnOnce(T) -> T) -> T {
    callee(a1)
}

/// `sub_5649F0` @ `0x005649F0`: `return sub_5649F1(a1)`.
pub fn sub_5649f0_forward<T>(a1: T, callee: impl FnOnce(T) -> T) -> T {
    callee(a1)
}

// ---------------------------------------------------------------------------
// 0x00564B1C: two-pass voice slot selector
// ---------------------------------------------------------------------------

/// One 25-dword voice slot: byte +12 state, byte +14 priority, dword +4 time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub564b1cSlot {
    pub state: u8,
    pub time: u32,
    pub priority: u8,
    pub eligible: bool,
}

/// `sub_564B1C` @ `0x00564B1C`, slot ordering.
///
/// Pass one repeatedly takes the eligible, idle, not-yet-used slot with the
/// smallest `+4` time (strict `<`, so an index tie keeps the earlier slot).
/// When the mask cannot fill the request, pass two takes the slot with the
/// smallest `(priority byte +14, time +4)` among all remaining eligible slots.
/// Returns `None` when fewer than `count` slots can be selected.
pub fn sub_564b1c_select(mask: u32, count: usize, slots: &[Sub564b1cSlot]) -> Option<Vec<usize>> {
    let mut order = Vec::with_capacity(count);
    let mut used = vec![false; slots.len()];
    for _ in 0..count {
        let mut best: Option<(u32, usize)> = None;
        for (i, slot) in slots.iter().enumerate() {
            if i >= 32 || used[i] || !slot.eligible {
                continue;
            }
            if mask & (1u32 << i) == 0 || slot.state != 0 {
                continue;
            }
            if best.is_none_or(|(time, _)| slot.time < time) {
                best = Some((slot.time, i));
            }
        }
        match best {
            Some((_, i)) => {
                used[i] = true;
                order.push(i);
            }
            None => break,
        }
    }
    while order.len() < count {
        let mut best: Option<((u8, u32), usize)> = None;
        for (i, slot) in slots.iter().enumerate() {
            if i >= 32 || used[i] || !slot.eligible {
                continue;
            }
            if mask & (1u32 << i) == 0 {
                continue;
            }
            let key = (slot.priority, slot.time);
            if best.is_none_or(|(k, _)| key < k) {
                best = Some((key, i));
            }
        }
        match best {
            Some((_, i)) => {
                used[i] = true;
                order.push(i);
                if order.len() >= count {
                    break;
                }
            }
            None => break,
        }
    }
    if order.len() == count {
        Some(order)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x00565598: byte-axis stepping poll loop
// ---------------------------------------------------------------------------

/// `sub_565598` @ `0x00565598`, deterministic axis stepping.
///
/// Each iteration decrements the budget, adds the per-axis signed step only
/// when that byte still differs from its target, then performs the I/O
/// callback.  This model returns `(iterations, reached)`; the callback and the
/// device packet assembly are the unmodelled `partial` tail.
pub fn sub_565598_advance(
    current: &mut [i8; 2],
    target: [i8; 2],
    step: [i8; 2],
    limit: u32,
) -> (u32, bool) {
    let mut sent = 0u32;
    while (current[0] != target[0] || current[1] != target[1]) && sent < limit {
        if current[0] != target[0] {
            current[0] = current[0].wrapping_add(step[0]);
        }
        if current[1] != target[1] {
            current[1] = current[1].wrapping_add(step[1]);
        }
        sent += 1;
    }
    (sent, current[0] == target[0] && current[1] == target[1])
}

// ---------------------------------------------------------------------------
// 0x00565774: direction bytes against previous and target coordinates
// ---------------------------------------------------------------------------

/// Result of `sub_565774`: bytes +4/+5 hold the target pair, +6/+7 the signed
/// direction deltas.  The pre-existing bytes +1/+2 are the compared values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub565774State {
    pub previous: [i8; 2],
    pub target: [i8; 2],
    pub direction: [i8; 2],
}

/// `sub_565774` @ `0x00565774`: `direction.x = previous.x < target.x ? 1 : -1`,
/// `direction.y = previous.y >= target.y ? -1 : 1`, then `sub_565724`.
pub fn sub_565774_update(previous: [i8; 2], target: [i32; 2]) -> Sub565774State {
    let dx = if (previous[0] as i32) < target[0] {
        1
    } else {
        -1
    };
    let dy = if (previous[1] as i32) >= target[1] {
        -1
    } else {
        1
    };
    Sub565774State {
        previous,
        target: [target[0] as i8, target[1] as i8],
        direction: [dx, dy],
    }
}

// ---------------------------------------------------------------------------
// 0x00565EC4: voice record initialisation stores
// ---------------------------------------------------------------------------

fn b243_put_u16_le(out: &mut [u8], offset: usize, value: u16) {
    out[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn b243_put_u32_le(out: &mut [u8], offset: usize, value: u32) {
    out[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn get_dword_le(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn get_word_le(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

/// `sub_565EC4` @ `0x00565EC4`, the deterministic field block written into the
/// selected 100-byte voice record from the `a3`/`a4` command buffers.
///
/// Fields not stored by the decompiled body are left untouched, matching the
/// original sparse stores.
pub fn sub_565ec4_init_fields(a3: &[u8], a4: &[u8], out: &mut [u8; 100]) {
    assert!(a3.len() >= 16, "a3 command buffer too short");
    assert!(a4.len() >= 16, "a4 command buffer too short");
    out[10] = 0xff;
    out[15] = a3[7];
    b243_put_u32_le(out, 20, 0);
    let a3_word5 = get_dword_le(a3, 5);
    b243_put_u32_le(out, 28, (a3_word5 >> 24) << 16);
    b243_put_u32_le(out, 32, 0);
    b243_put_u32_le(out, 36, 0x007f_0000);
    b243_put_u32_le(out, 40, 0x7fff_ffff);
    out[44] = a4[7];
    out[46] = a4[8];
    out[47] = a3[9];
    out[48] = 1;
    out[49] = 0;
    out[50] = 0;
    out[51] = 1;
    out[52] = a4[9];
    out[53] = a3[10];
    out[54] = 0;
    out[55] = 0;
    out[61] = a3[7];
    for offset in [64usize, 68, 72, 76, 80, 84] {
        b243_put_u32_le(out, offset, 0);
    }
    let scaled = (100i32).wrapping_mul(a4[10] as i8 as i32) as i16;
    b243_put_u16_le(out, 90, scaled as u16);
    b243_put_u16_le(out, 92, get_word_le(a4, 4));
    b243_put_u16_le(out, 94, 0);
    b243_put_u16_le(out, 96, get_word_le(a3, 12));
}

// ---------------------------------------------------------------------------
// 0x00566710: device state dispatch
// ---------------------------------------------------------------------------

/// Branch chosen by `sub_566710` from the device byte at `+5`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub566710Mode {
    Curve,
    CurveAlt,
    StateOne,
    External,
    Direct,
}

/// `sub_566710` @ `0x00566710`: state 0/2 selects the curve reader according
/// to byte `+6`, state 1 clears / stores the pair, state 3 calls the external
/// handler, and every other value goes straight to `sub_565774`.
pub fn sub_566710_classify(state: u8, alt: bool) -> Sub566710Mode {
    match state {
        0 | 2 => {
            if alt {
                Sub566710Mode::CurveAlt
            } else {
                Sub566710Mode::Curve
            }
        }
        1 => Sub566710Mode::StateOne,
        3 => Sub566710Mode::External,
        _ => Sub566710Mode::Direct,
    }
}

// ---------------------------------------------------------------------------
// 0x00566970: directory creation wrapper
// ---------------------------------------------------------------------------

/// `sub_566970` @ `0x00566970`: `CreateDirectoryA(a1, nullptr)`.
pub fn sub_566970_create_directory(path: &std::path::Path) -> bool {
    std::fs::create_dir(path).is_ok()
}

// ---------------------------------------------------------------------------
// 0x005669F0: INI integer with environment-derived default
// ---------------------------------------------------------------------------

/// C `atoi` prefix semantics used by `sub_5669F0` on the environment value:
/// leading ASCII space, optional sign, decimal digits; stops at the first
/// non-digit and wraps like 32-bit arithmetic.
pub fn sub_5669f0_atoi_prefix(text: &str) -> i32 {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && (bytes[i] == b' ' || (0x09..=0x0d).contains(&bytes[i])) {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let mut value = 0i32;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        value = value
            .wrapping_mul(10)
            .wrapping_add((bytes[i] - b'0') as i32);
        i += 1;
    }
    if negative {
        value.wrapping_neg()
    } else {
        value
    }
}

/// `sub_5669F0` @ `0x005669F0`: the parsed environment value is only the
/// default passed to `GetPrivateProfileIntA`; an existing INI value wins.
pub fn sub_5669f0_ini_value(env_text: Option<&str>, ini_value: Option<u32>) -> u32 {
    let default = env_text.map(sub_5669f0_atoi_prefix).unwrap_or(0) as u32;
    ini_value.unwrap_or(default)
}

// ---------------------------------------------------------------------------
// 0x00566C50: pipe test and uppercase drive letter
// ---------------------------------------------------------------------------

/// `sub_566C50` @ `0x00566C50`: the loop rejects any path containing `|`;
/// otherwise `GetFullPathNameA` + `CharUpperA` is followed by the check
/// `len > 1 && buffer[1] == ':'`, returning `toupper(buffer[0])`.
pub fn sub_566c50_drive_letter(path: &[u8]) -> Option<u8> {
    if path.contains(&b'|') {
        return None;
    }
    let normalized: Vec<u8> = path.iter().map(u8::to_ascii_uppercase).collect();
    if normalized.len() <= 1 || normalized[1] != b':' {
        return None;
    }
    Some(normalized[0])
}

// ---------------------------------------------------------------------------
// 0x00566F90: CreateFileA flag decoding
// ---------------------------------------------------------------------------

/// Decoded `dwDesiredAccess`, `dwShareMode`, `dwCreationDisposition` and
/// `dwFlagsAndAttributes` for `sub_566F90`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub566f90OpenFlags {
    pub desired_access: u32,
    pub share_mode: u32,
    pub creation_disposition: u32,
    pub flags_and_attributes: u32,
}

/// `sub_566F90` @ `0x00566F90`, bit-to-Win32 flag table.
pub fn sub_566f90_open_flags(flags: u32) -> Sub566f90OpenFlags {
    let mut desired_access = 0u32;
    let mut share_mode = 0u32;
    let mut attributes = 128u32;
    if flags & 0x1 != 0 {
        desired_access = 0x8000_0000;
    }
    if flags & 0x2 != 0 {
        desired_access |= 0x4000_0000;
    }
    if flags & 0x4 != 0 {
        share_mode |= 1;
    }
    if flags & 0x8 != 0 {
        share_mode |= 2;
    }
    let creation_disposition = if flags & 0x10 != 0 {
        if flags & 0x20 != 0 {
            2
        } else {
            1
        }
    } else if flags & 0x20 != 0 {
        5
    } else {
        3
    };
    if flags & 0x100 != 0 {
        attributes = 0x2000_0080;
    }
    if flags & 0x200 != 0 {
        attributes |= 0x0800_0000;
    }
    if flags & 0x400 != 0 {
        attributes |= 0x8000_0000;
    }
    Sub566f90OpenFlags {
        desired_access,
        share_mode,
        creation_disposition,
        flags_and_attributes: attributes,
    }
}

// ---------------------------------------------------------------------------
// 0x005677A0 / 0x00567870 / 0x00567900: file slot seek / tell / close
// ---------------------------------------------------------------------------

/// `sub_5677A0` @ `0x005677A0`: `a2 <= file_size ? (a2 < 0 ? 0 : a2) : size`.
pub fn sub_5677a0_clamp_seek(position: i32, file_size: u32) -> u32 {
    let size = file_size as i32;
    if position <= size {
        if position < 0 {
            0
        } else {
            position as u32
        }
    } else {
        file_size
    }
}

/// `sub_567870` @ `0x00567870`: the `SetFilePointer(..., FILE_CURRENT)` result
/// is stored, and the `0xFFFFFFFF` failure value becomes zero.
pub fn sub_567870_normalize_tell(raw: u32) -> u32 {
    if raw == 0xffff_ffff {
        0
    } else {
        raw
    }
}

/// Handle actions performed by `sub_567900`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub567900Actions {
    pub unmap: bool,
    pub close_mapping: bool,
    pub close_file: bool,
    pub cleared: bool,
}

/// `sub_567900` @ `0x00567900`: invalid ids return zero; otherwise the slot is
/// closed (`-1` mapping/file handles are skipped) and its open byte is cleared.
pub fn sub_567900_close(
    valid_id: bool,
    open: bool,
    mapping_handle: u32,
    file_handle: u32,
) -> (bool, Sub567900Actions) {
    if !valid_id || !open {
        return (false, Sub567900Actions::default());
    }
    let mut actions = Sub567900Actions::default();
    if mapping_handle != u32::MAX {
        actions.unmap = true;
        actions.close_mapping = true;
    }
    if file_handle != u32::MAX {
        actions.close_file = true;
    }
    actions.cleared = true;
    (true, actions)
}

// ---------------------------------------------------------------------------
// 0x00568500: success path installs three callbacks
// ---------------------------------------------------------------------------

/// `sub_568500` @ `0x00568500`: only a nonzero `a1` installs the three
/// callbacks 0x54B488 / 0x54B4AC / 0x54B4F4 after `sub_57CA4C`.
pub fn sub_568500_install_callbacks(a1_nonzero: bool) -> Option<[u32; 3]> {
    if a1_nonzero {
        Some([0x0054_b488, 0x0054_b4ac, 0x0054_b4f4])
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x00568580: broadcast one field to a group of voice slots
// ---------------------------------------------------------------------------

/// One 25-dword voice slot for the `sub_568580` broadcast model.  The body
/// tests dword +0 as signed id, byte +12 as state, byte +55 as group and
/// writes byte `a1 + 53`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub568580Slot {
    pub id: i32,
    pub state: u8,
    pub group: u8,
    pub fields: [u8; 64],
}

/// `sub_568580` @ `0x00568580`: when this slot has a nonzero group, every
/// slot of that group with state 1 and non-negative id receives the value;
/// otherwise only this slot does.  Returns the number of stores.
pub fn sub_568580_broadcast(
    slots: &mut [Sub568580Slot],
    this: usize,
    field_offset: usize,
    value: u8,
) -> usize {
    assert!(
        field_offset < 11,
        "field offset +53 must stay inside 64 bytes"
    );
    let offset = 53 + field_offset;
    let group = slots[this].group;
    if group != 0 {
        let mut writes = 0usize;
        for slot in slots.iter_mut() {
            if slot.group == group && slot.state == 1 && slot.id >= 0 {
                slot.fields[offset] = value;
                writes += 1;
            }
        }
        writes
    } else {
        slots[this].fields[offset] = value;
        1
    }
}

// ---------------------------------------------------------------------------
// 0x00568840 / 0x005688A0 / 0x00568BA0: 64-bit arithmetic helper chains
// ---------------------------------------------------------------------------

/// Unsigned 64-bit by 32-bit quotient used by `sub_5687A0`: 32 restoring
/// iterations produce a 32-bit quotient.
pub fn sub_5687a0_div_u64_u32(high: u32, low: u32, divisor: u32) -> u32 {
    let mut a1 = low;
    let mut a2 = high;
    let mut quotient = 0u32;
    for _ in 0..32 {
        quotient <<= 1;
        let carry = a1 >> 31;
        a2 = (a2 << 1) | carry;
        a1 <<= 1;
        if a2 >= divisor {
            a2 -= divisor;
            quotient |= 1;
        }
    }
    quotient
}

/// `sub_5686B0`: full 64x64 multiply split into low/high dwords.  This is the
/// multiply step used by `sub_568840` and `sub_5688A0`.
pub fn sub_5686b0_mul_u64(a: u64, b: u64) -> (u32, u32) {
    let product = a.wrapping_mul(b);
    (product as u32, (product >> 32) as u32)
}

/// `sub_568AE0`: two's-complement negate of an 8-byte pair.
pub fn sub_568ae0_negate(lo: u32, hi: u32) -> (u32, u32) {
    let value = ((hi as u64) << 32) | lo as u64;
    let negated = value.wrapping_neg();
    (negated as u32, (negated >> 32) as u32)
}

/// `sub_568900`: 64-bit add with carry.
pub fn sub_568900_add(a_lo: u32, a_hi: u32, b_lo: u32, b_hi: u32) -> (u32, u32) {
    let sum = ((a_hi as u64) << 32 | a_lo as u64).wrapping_add((b_hi as u64) << 32 | b_lo as u64);
    (sum as u32, (sum >> 32) as u32)
}

/// `sub_568740`: signed 32x32→64 multiply (absolute values multiplied by
/// `sub_5686B0`, sign XOR then `sub_568AE0`).
pub fn sub_568740_signed_mul(a: i32, b: i32) -> (u32, u32) {
    let negative = (a < 0) ^ (b < 0);
    let product = (a.unsigned_abs() as u64) * (b.unsigned_abs() as u64);
    if negative {
        let negated = product.wrapping_neg();
        (negated as u32, (negated >> 32) as u32)
    } else {
        (product as u32, (product >> 32) as u32)
    }
}

/// `sub_5687E0`: signed 64-bit dividend divided by a signed 32-bit divisor,
/// returning the low 32 bits of the C truncating quotient.
pub fn sub_5687e0_div_i64_i32(hi: u32, lo: u32, divisor: i32) -> i32 {
    let dividend = (((hi as u64) << 32) | lo as u64) as i64;
    (dividend / divisor as i64) as i32
}

/// `sub_568B40`: signed 32-bit value shifted into a 64-bit low/high pair.
pub fn sub_568b40_shl_pair(value: i32, amount: u32) -> (u32, u32) {
    if amount >= 32 {
        (0, (value as u32).wrapping_shl(amount - 32))
    } else if amount != 0 {
        (
            (value as u32).wrapping_shl(amount),
            ((value >> (32 - amount)) as u32),
        )
    } else {
        (value as u32, (value >> 31) as u32)
    }
}

/// `sub_568840` @ `0x00568840`: the recovered unsigned chain begins with the
/// 64-bit-by-32-bit quotient; Hex-Rays lost the register operands of the
/// following multiply/negate/add, so this helper pins only that first step.
pub fn sub_568840_unsigned_quotient(high: u32, low: u32, divisor: u32) -> u32 {
    sub_5687a0_div_u64_u32(high, low, divisor)
}

/// `sub_5688A0` @ `0x005688A0`: signed quotient step shared with the lost
/// multiply/negate/add chain.
pub fn sub_5688a0_signed_quotient(high: u32, low: u32, divisor: i32) -> i32 {
    sub_5687e0_div_i64_i32(high, low, divisor)
}

/// `sub_568BA0` @ `0x00568BA0`: the first `sub_568B40(a1, 16, ...)` shift is
/// explicit; the later call sites retain unresolved compiler temporaries.
pub fn sub_568ba0_shift16(value: i32) -> (u32, u32) {
    sub_568b40_shl_pair(value, 16)
}

// ---------------------------------------------------------------------------
// 0x0056CDD0: three-way ladder dispatch
// ---------------------------------------------------------------------------

/// Branch taken by `sub_56CDD0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub56cdd0Path {
    Primary,
    Secondary,
    Tertiary,
}

/// `sub_56CDD0` @ `0x0056CDD0`: primary gate `sub_56CA30` wins, then
/// `sub_56CA40`, otherwise the fallback.  The triples are the dword indexes
/// `(27,29,28)`, `(27,30,28)` and `(27,28,0)` observed in the calls.
pub fn sub_56cdd0_dispatch(primary: bool, secondary: bool) -> (Sub56cdd0Path, [usize; 3]) {
    if primary {
        (Sub56cdd0Path::Primary, [27, 29, 28])
    } else if secondary {
        (Sub56cdd0Path::Secondary, [27, 30, 28])
    } else {
        (Sub56cdd0Path::Tertiary, [27, 28, 0])
    }
}

// ---------------------------------------------------------------------------
// 0x0056CEC0 / 0x0056E660: 16-bit colour blend arithmetic
// ---------------------------------------------------------------------------

fn blend565_core(dst: u16, weight: u32) -> u16 {
    if weight < 0x1000_0000 {
        return dst;
    }
    let mut v13 = weight;
    if v13 < 0xfc00_0000 {
        let p = dst as u32;
        let term = ((p & 0x07e0) << 8) + (p & 0xf800_001f);
        let product = ((!v13 >> 24) as u64) * term as u64;
        v13 = v13.wrapping_add(
            ((product >> 11) & 0xff00) as u32
                + ((product >> 5) as u8) as u32
                + (((product >> 32) as u32) << 16),
        );
    }
    (((v13 & 0xfc00) >> 5) + ((v13 as u8) >> 3) as u32 + ((v13 & 0x00f8_0000) >> 8)) as u16
}

/// `sub_56CEC0` @ `0x0056CEC0`: format-16 halfword blend formula, including
/// the `weight < 0x10000000` no-store case and the `>= 0xFC000000` pass that
/// still packs the upper colour bits.
pub fn sub_56cec0_blend565(dst: u16, weight: u32) -> u16 {
    blend565_core(dst, weight)
}

/// `sub_56E660` @ `0x0056E660`: the format-16/opaque branch shares the same
/// 565 weight arithmetic before storing through its conversion helper.
pub fn sub_56e660_blend565(dst: u16, weight: u32) -> u16 {
    blend565_core(dst, weight)
}

// ---------------------------------------------------------------------------
// 0x0056D6E0: palette reorder plus per-entry alpha blend
// ---------------------------------------------------------------------------

/// `sub_56D6E0` @ `0x0056D6E0`: unpack 256 dwords into R/G/B triples.
/// The body writes `BYTE2(c)`, `BYTE1(c)`, `BYTE0(c)` at `v19[3*i+3..]`.
pub fn sub_56d6e0_palette_rgb(colors: &[u32; 256]) -> [[u8; 3]; 256] {
    let mut rgb = [[0u8; 3]; 256];
    for (i, color) in colors.iter().enumerate() {
        rgb[i] = [
            ((color >> 16) & 0xff) as u8,
            ((color >> 8) & 0xff) as u8,
            (color & 0xff) as u8,
        ];
    }
    rgb
}

/// One source sample is four bytes `[blue, green, red, alpha]`, the palette
/// triple is `[red, green, blue]`; the result is packed `alpha:red:green:blue`.
pub fn sub_56d6e0_blend_argb(sample: [u8; 4], palette: [u8; 3]) -> u32 {
    let alpha = sample[3] as u32;
    let remaining = 255 - alpha;
    let red = ((sample[2] as u32) + remaining * palette[0] as u32 / 255).min(255);
    let green = ((sample[1] as u32) + remaining * palette[1] as u32 / 255).min(255);
    let blue = ((sample[0] as u32) + remaining * palette[2] as u32 / 255).min(255);
    blue | (green << 8) | (red << 16) | (alpha << 24)
}

/// `sub_56D6E0` @ `0x0056D6E0`, full 16 KiB source buffer to 64 KiB output.
///
/// Every output index `pal + 256 * j` uses sample `pal * 64 + 4 * j`.
/// Alpha zero copies the palette index directly (the `v9 = v5` branch); other
/// alphas blend the four sample bytes toward the palette triple and pass the
/// packed dword through the `sub_5555E0` converter closure.
pub fn sub_56d6e0_convert(
    palette_colors: &[u32; 256],
    source: &[u8],
    convert: impl Fn(u32) -> u8,
) -> Vec<u8> {
    assert!(source.len() >= 256 * 64, "source needs 16384 bytes");
    let palette = sub_56d6e0_palette_rgb(palette_colors);
    let mut out = vec![0u8; 256 * 256];
    for pal in 0..256usize {
        for j in 0..16usize {
            let base = pal * 64 + j * 4;
            let sample = [
                source[base],
                source[base + 1],
                source[base + 2],
                source[base + 3],
            ];
            let value = if sample[3] != 0 {
                convert(sub_56d6e0_blend_argb(sample, palette[pal]))
            } else {
                pal as u8
            };
            out[pal + j * 256] = value;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0056E2E0: critical-section-protected indexed list lookup
// ---------------------------------------------------------------------------

/// `sub_56E2E0` @ `0x0056E2E0`: index zero returns the head, a nonzero index
/// calls `sub_56DDB0(head, index - 1)`, and an empty list returns `None`.
pub fn sub_56e2e0_lookup<T: Clone>(
    head: Option<T>,
    index: u32,
    nth: impl FnOnce(&T, u32) -> Option<T>,
) -> Option<T> {
    let head = head?;
    if index == 0 {
        Some(head)
    } else {
        nth(&head, index - 1)
    }
}

// ---------------------------------------------------------------------------
// 0x0056F680: scatter-gather descriptor total and OR mask
// ---------------------------------------------------------------------------

/// `sub_56F680` @ `0x0056F680`: with one descriptor the first triple is copied
/// directly; with more than one the body accumulates `dword[1]` lengths and
/// ORs `dword[0]` masks over all `count` twelve-byte descriptors.
pub fn sub_56f680_scatter(descriptors: &[(u32, u32)], count: usize) -> (usize, u32) {
    if count == 0 || descriptors.is_empty() {
        return (0, 0);
    }
    if count <= 1 {
        return (descriptors[0].1 as usize, descriptors[0].0);
    }
    let mut total = 0usize;
    let mut mask = 0u32;
    for &(m, len) in descriptors.iter().take(count) {
        mask |= m;
        total = total.wrapping_add(len as usize);
    }
    (total, mask)
}

// ---------------------------------------------------------------------------
// 0x0056F7C0: layer selection with fallback to the scatter path
// ---------------------------------------------------------------------------

/// `sub_56F7C0` @ `0x0056F7C0`: when `sub_56E170(a2)` matches the cached id
/// the `a1 + 36` callback runs; otherwise the id is stored at `a2 + 28`, the
/// indexed entry is fetched, `None` returns zero and an entry calls its own
/// `+8` function with `a2`.
pub fn sub_56f7c0_dispatch<T>(
    same_id: bool,
    entry_present: bool,
    same_path: impl FnOnce() -> T,
    entry_path: impl FnOnce() -> T,
    zero: T,
) -> T {
    if same_id {
        same_path()
    } else if !entry_present {
        zero
    } else {
        entry_path()
    }
}

// ---------------------------------------------------------------------------
// 0x0056F8C0: allocate and zero the 32-byte layer block
// ---------------------------------------------------------------------------

/// `sub_56F8C0` @ `0x0056F8C0`: allocation of 32 bytes; success stores the
/// pointer at `v1 + 52` and zeroes eight dwords via `sub_56DE80`, else zero.
pub fn sub_56f8c0_alloc_layer(alloc_ok: bool) -> Option<[u32; 8]> {
    if alloc_ok {
        Some([0u32; 8])
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x0056F9F0: render target path selection
// ---------------------------------------------------------------------------

/// Path chosen by `sub_56F9F0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub56f9f0Path {
    Zero,
    Layer,
    Scatter,
}

/// `sub_56F9F0` @ `0x0056F9F0`: invalid object or zero field +40 returns zero;
/// a non-null field +52 selects `sub_56F830`, otherwise `sub_56F680`.
pub fn sub_56f9f0_classify(has_object: bool, field40: u32, field52: u32) -> Sub56f9f0Path {
    if !has_object || field40 == 0 {
        Sub56f9f0Path::Zero
    } else if field52 != 0 {
        Sub56f9f0Path::Layer
    } else {
        Sub56f9f0Path::Scatter
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn avg_mix_matches_decompiled_shifts_and_masks() {
        let out = sub_5609de_mix(
            &[0x1020_3040, 0x5060_7080, 0x5060_7080],
            &[0x0102_0304, 0x0506_0708, 0x0506_0708],
            2,
        );
        assert_eq!(out, [0x081d_1922, 0x331d_2a33, 0x2a2e_3b44, 0x332e_3b44]);
        assert_eq!(sub_5609de_mix(&[0; 2], &[0; 2], 1), [0, 0]);
    }

    #[test]
    fn version_fields_and_tls_exit_match_the_decompiled_body() {
        assert_eq!(
            sub_560b18_version_fields(0x0004_0a03),
            [0x0004_0a03, 4, 3, 10, 0x030a]
        );
        assert_eq!(sub_560b18_version_fields(0x0000_0006), [6, 0, 6, 0, 0x0600]);
        assert_eq!(sub_560b18_tls_failure_exits(true, 0), None);
        assert_eq!(sub_560b18_tls_failure_exits(false, 0), Some(true));
        assert_eq!(sub_560b18_tls_failure_exits(false, 1), Some(false));
    }

    #[test]
    fn voice_pan_and_volume_helpers_match_their_clamps() {
        assert_eq!(sub_563dc8_volume_scale(64, 127), 64);
        assert_eq!(sub_563dc8_volume_scale(64, 100), 50);
        assert_eq!(sub_563dc8_volume_scale(200, 100), 100);
        assert_eq!(sub_563dc8_volume_scale(-200, 100), -100);
        assert_eq!(sub_563dc8_volume_scale(127, -127), -127);
        assert_eq!(sub_563dc8_pan_center(64, 1, 64), 64);
        assert_eq!(sub_563dc8_pan_center(64, 90, 127), 127);
        assert_eq!(sub_563dc8_pan_center(32, 1, 64), 32);
        assert_eq!(sub_563dc8_pan_center(64, 90, 0), 0);
        assert_eq!(sub_563dc8_pan_center(127, 90, 100), 127);
    }

    #[test]
    fn sound_command_header_bytes_and_window_bounds() {
        let mut header = [0u8; 8];
        header[5] = 127;
        header[6] = 128;
        let (x, y) = sub_564154_header_point(&header);
        assert_eq!((x, y), (127, 128));
        assert!(sub_564154_in_window(127, 128, 128, 200, 127, 250));
        assert!(!sub_564154_in_window(127, 127, 128, 200, 127, 250));
        assert!(!sub_564154_in_window(126, 128, 128, 200, 127, 250));
        assert!(sub_564154_in_window(250, 200, 128, 200, 127, 250));
    }

    #[test]
    fn small_gate_and_forwarders_preserve_the_arguments() {
        assert_eq!(sub_564690_dispatch(false, 1, || 11, || 22), 11);
        assert_eq!(sub_564690_dispatch(true, 0, || 11, || 22), 11);
        assert_eq!(sub_564690_dispatch(true, 1, || 11, || 22), 22);
        let seen = Cell::new(0u32);
        let value = sub_564704_forward(0x1111u32, |a| {
            seen.set(a);
            a + 7
        });
        assert_eq!((seen.get(), value), (0x1111, 0x1118));
        assert_eq!(sub_564868_forward(0x2222u32, |a| a ^ 0xff), 0x22dd);
        assert_eq!(sub_5649f0_forward(0x3333u32, |a| a.wrapping_add(1)), 0x3334);
    }

    fn slot(state: u8, time: u32, priority: u8, eligible: bool) -> Sub564b1cSlot {
        Sub564b1cSlot {
            state,
            time,
            priority,
            eligible,
        }
    }

    #[test]
    fn scheduler_takes_min_time_then_priority_with_tie_breaking() {
        let slots = [
            slot(0, 50, 5, true),
            slot(0, 10, 9, true),
            slot(1, 1, 1, true),
            slot(0, 20, 3, false),
            slot(0, 30, 2, true),
        ];
        assert_eq!(
            sub_564b1c_select(0b11111, 4, &slots),
            Some(vec![1, 4, 0, 2])
        );
        assert_eq!(sub_564b1c_select(0b11111, 5, &slots), None);
        assert_eq!(sub_564b1c_select(0b00001, 1, &slots), Some(vec![0]));
        assert_eq!(sub_564b1c_select(0b11011, 3, &slots), Some(vec![1, 4, 0]));
        assert_eq!(sub_564b1c_select(0b10000, 1, &slots), Some(vec![4]));
        assert_eq!(sub_564b1c_select(0b01000, 1, &slots), None);
        assert_eq!(sub_564b1c_select(0, 0, &slots), Some(vec![]));
    }

    #[test]
    fn stepping_poll_stops_when_both_bytes_reach_the_target() {
        let mut cur = [0i8, 0];
        assert_eq!(
            sub_565598_advance(&mut cur, [3, -2], [1, -1], 10),
            (3, true)
        );
        assert_eq!(cur, [3, -2]);
        let mut cur = [0i8, 0];
        assert_eq!(
            sub_565598_advance(&mut cur, [3, -2], [1, -1], 2),
            (2, false)
        );
        assert_eq!(cur, [2, -2]);
        let mut cur = [5i8, 6];
        assert_eq!(sub_565598_advance(&mut cur, [5, 6], [1, 1], 5), (0, true));
    }

    #[test]
    fn direction_bytes_match_the_signed_comparisons() {
        assert_eq!(
            sub_565774_update([1, 2], [5, 4]),
            Sub565774State {
                previous: [1, 2],
                target: [5, 4],
                direction: [1, 1],
            }
        );
        let s = sub_565774_update([5, 2], [5, 4]);
        assert_eq!(s.direction, [-1, 1]);
        let s = sub_565774_update([3, 7], [3, 7]);
        assert_eq!(s.direction, [-1, -1]);
        let s = sub_565774_update([-5, -8], [-1, -4]);
        assert_eq!(s.direction, [1, 1]);
    }

    #[test]
    fn voice_record_initialisation_matches_all_decompiled_stores() {
        let mut a3 = [0u8; 16];
        let mut a4 = [0u8; 16];
        a3[7] = 0x11;
        a3[8] = 0xab;
        a3[9] = 0x22;
        a3[10] = 0x33;
        a3[12] = 0x34;
        a3[13] = 0x12;
        a4[4] = 0xef;
        a4[5] = 0xbe;
        a4[7] = 0x44;
        a4[8] = 0x55;
        a4[9] = 0x66;
        a4[10] = 0x7f;
        let mut out = [0xaa; 100];
        sub_565ec4_init_fields(&a3, &a4, &mut out);
        assert_eq!(out[10], 0xff);
        assert_eq!(out[15], 0x11);
        assert_eq!(get_dword_le(&out, 20), 0);
        assert_eq!(get_dword_le(&out, 28), 0x00ab_0000);
        assert_eq!(get_dword_le(&out, 32), 0);
        assert_eq!(get_dword_le(&out, 36), 0x007f_0000);
        assert_eq!(get_dword_le(&out, 40), 0x7fff_ffff);
        assert_eq!(out[44], 0x44);
        assert_eq!(out[46], 0x55);
        assert_eq!(out[47], 0x22);
        assert_eq!((out[48], out[49], out[50], out[51]), (1, 0, 0, 1));
        assert_eq!(out[52], 0x66);
        assert_eq!(out[53], 0x33);
        assert_eq!((out[54], out[55]), (0, 0));
        assert_eq!(out[61], 0x11);
        for offset in [64usize, 68, 72, 76, 80, 84] {
            assert_eq!(get_dword_le(&out, offset), 0);
        }
        assert_eq!(get_word_le(&out, 90), 12_700);
        assert_eq!(get_word_le(&out, 92), 0xbeef);
        assert_eq!(get_word_le(&out, 94), 0);
        assert_eq!(get_word_le(&out, 96), 0x1234);
        assert_eq!(out[11], 0xaa);
    }

    #[test]
    fn device_state_switch_matches_the_nested_cases() {
        assert_eq!(sub_566710_classify(0, false), Sub566710Mode::Curve);
        assert_eq!(sub_566710_classify(2, true), Sub566710Mode::CurveAlt);
        assert_eq!(sub_566710_classify(1, true), Sub566710Mode::StateOne);
        assert_eq!(sub_566710_classify(3, false), Sub566710Mode::External);
        assert_eq!(sub_566710_classify(4, true), Sub566710Mode::Direct);
        assert_eq!(sub_566710_classify(0xff, false), Sub566710Mode::Direct);
    }

    #[test]
    fn create_directory_reports_fresh_true_and_existing_false() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!(
            "nfs4_batch243_mkdir_{}_{}",
            std::process::id(),
            stamp
        ));
        if path.exists() {
            let _ = std::fs::remove_dir(&path);
        }
        assert!(sub_566970_create_directory(&path));
        assert!(!sub_566970_create_directory(&path));
        let _ = std::fs::remove_dir(&path);
    }

    #[test]
    fn atoi_prefix_and_ini_default_selection() {
        assert_eq!(sub_5669f0_atoi_prefix("  -42xyz"), -42);
        assert_eq!(sub_5669f0_atoi_prefix("+7"), 7);
        assert_eq!(sub_5669f0_atoi_prefix("abc"), 0);
        assert_eq!(sub_5669f0_atoi_prefix("2147483647"), i32::MAX);
        assert_eq!(sub_5669f0_ini_value(Some("42"), None), 42);
        assert_eq!(sub_5669f0_ini_value(Some("42"), Some(7)), 7);
        assert_eq!(sub_5669f0_ini_value(None, None), 0);
        assert_eq!(sub_5669f0_ini_value(Some("-3"), None), (-3i32) as u32);
    }

    #[test]
    fn drive_letter_requires_uppercase_drive_colon_and_rejects_pipe() {
        assert_eq!(sub_566c50_drive_letter(b"c:\\game\\x"), Some(b'C'));
        assert_eq!(sub_566c50_drive_letter(b"C:"), Some(b'C'));
        assert_eq!(sub_566c50_drive_letter(b"C"), None);
        assert_eq!(sub_566c50_drive_letter(b"AB:\\x"), None);
        assert_eq!(sub_566c50_drive_letter(b"c|d"), None);
        assert_eq!(sub_566c50_drive_letter(b""), None);
    }

    #[test]
    fn open_flag_decode_matches_the_decompiled_bit_table() {
        assert_eq!(
            sub_566f90_open_flags(0),
            Sub566f90OpenFlags {
                desired_access: 0,
                share_mode: 0,
                creation_disposition: 3,
                flags_and_attributes: 128,
            }
        );
        assert_eq!(
            sub_566f90_open_flags(0x73f),
            Sub566f90OpenFlags {
                desired_access: 0xc000_0000,
                share_mode: 3,
                creation_disposition: 2,
                flags_and_attributes: 0xa800_0080,
            }
        );
        let f = sub_566f90_open_flags(0x30);
        assert_eq!((f.creation_disposition, f.flags_and_attributes), (2, 128));
        assert_eq!(sub_566f90_open_flags(0x20).creation_disposition, 5);
        assert_eq!(sub_566f90_open_flags(0x10).creation_disposition, 1);
        assert_eq!(
            sub_566f90_open_flags(0x100).flags_and_attributes,
            0x2000_0080
        );
        assert_eq!(
            sub_566f90_open_flags(0x200).flags_and_attributes,
            0x0800_0080
        );
        assert_eq!(
            sub_566f90_open_flags(0x400).flags_and_attributes,
            0x8000_0080
        );
        assert_eq!(
            sub_566f90_open_flags(0x300).flags_and_attributes,
            0x2800_0080
        );
        assert_eq!(sub_566f90_open_flags(0x1).desired_access, 0x8000_0000);
        assert_eq!(sub_566f90_open_flags(0x2).desired_access, 0x4000_0000);
        assert_eq!(sub_566f90_open_flags(0x4).share_mode, 1);
        assert_eq!(sub_566f90_open_flags(0x8).share_mode, 2);
    }

    #[test]
    fn seek_clamp_tell_normalise_and_close_actions() {
        assert_eq!(sub_5677a0_clamp_seek(-5, 100), 0);
        assert_eq!(sub_5677a0_clamp_seek(123, 100), 100);
        assert_eq!(sub_5677a0_clamp_seek(100, 100), 100);
        assert_eq!(sub_5677a0_clamp_seek(0, 100), 0);
        assert_eq!(sub_567870_normalize_tell(0xffff_ffff), 0);
        assert_eq!(sub_567870_normalize_tell(0x1234), 0x1234);
        assert_eq!(
            sub_567900_close(false, true, 1, 2),
            (false, Sub567900Actions::default())
        );
        let (ok, actions) = sub_567900_close(true, true, 11, 22);
        assert!(ok);
        assert_eq!(
            actions,
            Sub567900Actions {
                unmap: true,
                close_mapping: true,
                close_file: true,
                cleared: true,
            }
        );
        let (ok, actions) = sub_567900_close(true, true, u32::MAX, u32::MAX);
        assert!(ok);
        assert_eq!(
            actions,
            Sub567900Actions {
                unmap: false,
                close_mapping: false,
                close_file: false,
                cleared: true,
            }
        );
        let (ok, actions) = sub_567900_close(true, true, 7, u32::MAX);
        assert!(ok && actions.unmap && !actions.close_file);
    }

    #[test]
    fn callback_installation_and_group_broadcast() {
        assert_eq!(sub_568500_install_callbacks(false), None);
        assert_eq!(
            sub_568500_install_callbacks(true),
            Some([0x0054_b488, 0x0054_b4ac, 0x0054_b4f4])
        );
        let mut slots = [Sub568580Slot {
            id: 0,
            state: 0,
            group: 0,
            fields: [0u8; 64],
        }; 32];
        slots[5].id = 4;
        slots[5].state = 1;
        slots[5].group = 3;
        slots[6].id = -1;
        slots[6].state = 1;
        slots[6].group = 3;
        slots[7].id = 9;
        slots[7].state = 2;
        slots[7].group = 2;
        slots[9].id = 8;
        slots[9].state = 1;
        slots[9].group = 4;
        assert_eq!(sub_568580_broadcast(&mut slots, 5, 2, 0x77), 1);
        assert_eq!(slots[5].fields[55], 0x77);
        assert_eq!(slots[6].fields[55], 0);
        assert_eq!(slots[9].fields[55], 0);
        slots[0].group = 0;
        assert_eq!(sub_568580_broadcast(&mut slots, 0, 4, 0x99), 1);
        assert_eq!(slots[0].fields[57], 0x99);
    }

    #[test]
    fn arithmetic_helper_chain_steps_match_known_bit_patterns() {
        assert_eq!(sub_5687a0_div_u64_u32(0, 100, 7), 14);
        assert_eq!(sub_5687a0_div_u64_u32(1, 0, 2), 0x8000_0000);
        assert_eq!(sub_5687a0_div_u64_u32(0, 0xffff_ffff, 0xffff_ffff), 1);
        assert_eq!(
            sub_5686b0_mul_u64(0xffff_ffff_ffff_ffff, 2),
            (0xffff_fffe, 0xffff_ffff)
        );
        assert_eq!(sub_5686b0_mul_u64(0x1_0000_0000, 0x1_0000_0000), (0, 0));
        assert_eq!(sub_568ae0_negate(1, 0), (0xffff_ffff, 0xffff_ffff));
        assert_eq!(sub_568ae0_negate(0, 0), (0, 0));
        assert_eq!(sub_568ae0_negate(0, 1), (0, 0xffff_ffff));
        assert_eq!(sub_568900_add(0xffff_ffff, 0, 1, 0), (0, 1));
        assert_eq!(sub_568900_add(0xffff_ffff, 0xffff_ffff, 1, 0), (0, 0));
        assert_eq!(
            sub_568740_signed_mul(-3, 4),
            ((-12i64) as u64 as u32, 0xffff_ffff)
        );
        assert_eq!(sub_568740_signed_mul(-3, -4), (12, 0));
        assert_eq!(sub_5687e0_div_i64_i32(0xffff_ffff, 0xffff_ff9c, 7), -14);
        assert_eq!(sub_5687e0_div_i64_i32(0, 100, 7), 14);
        assert_eq!(sub_568b40_shl_pair(-1, 0), (0xffff_ffff, 0xffff_ffff));
        assert_eq!(sub_568b40_shl_pair(-1, 16), (0xffff_0000, 0xffff_ffff));
        assert_eq!(sub_568b40_shl_pair(0x1234_5678, 4), (0x2345_6780, 1));
        assert_eq!(sub_568840_unsigned_quotient(0, 100, 7), 14);
        assert_eq!(sub_5688a0_signed_quotient(0, 100, 7), 14);
        assert_eq!(sub_568ba0_shift16(0x1234_5678), (0x5678_0000, 0x0000_1234));
    }

    #[test]
    fn three_way_ladder_dispatch() {
        assert_eq!(
            sub_56cdd0_dispatch(true, true),
            (Sub56cdd0Path::Primary, [27, 29, 28])
        );
        assert_eq!(
            sub_56cdd0_dispatch(false, true),
            (Sub56cdd0Path::Secondary, [27, 30, 28])
        );
        assert_eq!(
            sub_56cdd0_dispatch(false, false),
            (Sub56cdd0Path::Tertiary, [27, 28, 0])
        );
    }

    #[test]
    fn colour_blend_pins_the_weight_boundaries_and_shifts() {
        assert_eq!(sub_56cec0_blend565(0x07e0, 0x0fff_ffff), 0x07e0);
        assert_eq!(sub_56cec0_blend565(0x07e0, 0x1000_0000), 0x0740);
        assert_eq!(sub_56cec0_blend565(0x07e0, 0x8000_0000), 0x03e0);
        assert_eq!(sub_56cec0_blend565(0x07e0, 0xc800_0000), 0x01a0);
        assert_eq!(sub_56cec0_blend565(0x07e0, 0xfc00_0000), 0);
        assert_eq!(sub_56cec0_blend565(0x1234, 0x1000_0000), 0x01f2);
        assert_eq!(sub_56cec0_blend565(0x1234, 0x8000_0000), 0x0109);
        assert_eq!(sub_56cec0_blend565(0x1234, 0xc800_0000), 0x0064);
        assert_eq!(sub_56cec0_blend565(0xffff, 0x0fff_ffff), 0xffff);
        assert_eq!(sub_56cec0_blend565(0xffff, 0x8000_0000), 0x03ef);
        assert_eq!(sub_56e660_blend565(0x07e0, 0xc800_0000), 0x01a0);
        assert_eq!(sub_56e660_blend565(0x1234, 0x0fff_ffff), 0x1234);
    }

    #[test]
    fn palette_reorder_blend_and_full_convert_buffer() {
        let mut palette = [0u32; 256];
        palette[1] = 0x0012_3456;
        let rgb = sub_56d6e0_palette_rgb(&palette);
        assert_eq!(rgb[1], [0x12, 0x34, 0x56]);
        assert_eq!(rgb[0], [0, 0, 0]);
        assert_eq!(
            sub_56d6e0_blend_argb([0x10, 0x20, 0x30, 0x80], rgb[1]),
            0x8038_393a
        );
        assert_eq!(
            sub_56d6e0_blend_argb([0x10, 0x20, 0x30, 0xff], rgb[1]),
            0xff30_2010
        );
        let mut source = vec![0u8; 256 * 64];
        let converted = sub_56d6e0_convert(&palette, &source, |c| (c >> 24) as u8);
        assert_eq!(converted.len(), 65536);
        for pal in 0..256usize {
            assert_eq!(converted[pal], pal as u8);
            assert_eq!(converted[pal + 15 * 256], pal as u8);
        }
        source[1 * 64] = 0x10;
        source[1 * 64 + 1] = 0x20;
        source[1 * 64 + 2] = 0x30;
        source[1 * 64 + 3] = 0x80;
        let converted = sub_56d6e0_convert(&palette, &source, |c| (c >> 24) as u8);
        assert_eq!(converted[1], 0x80);
        assert_eq!(converted[1 + 256], 1);
        let converted = sub_56d6e0_convert(&palette, &source, |c| (c & 0xff) as u8);
        assert_eq!(converted[1], 0x3a);
    }

    #[test]
    fn indexed_lookup_and_render_path_choice() {
        let head = Some(10u32);
        assert_eq!(sub_56e2e0_lookup(head, 0, |_, _| None), Some(10));
        assert_eq!(
            sub_56e2e0_lookup(head, 1, |h, index| Some(*h + index)),
            Some(10)
        );
        assert_eq!(
            sub_56e2e0_lookup(head, 3, |_, index| Some(100 + index)),
            Some(102)
        );
        assert_eq!(sub_56e2e0_lookup(None, 0, |_, _| Some(1)), None);
        assert_eq!(sub_56e2e0_lookup(head, 1, |_, _| None), None);
        assert_eq!(sub_56f9f0_classify(false, 1, 1), Sub56f9f0Path::Zero);
        assert_eq!(sub_56f9f0_classify(true, 0, 1), Sub56f9f0Path::Zero);
        assert_eq!(sub_56f9f0_classify(true, 1, 0), Sub56f9f0Path::Scatter);
        assert_eq!(sub_56f9f0_classify(true, 1, 1), Sub56f9f0Path::Layer);
    }

    #[test]
    fn scatter_gather_totals_and_layer_dispatch() {
        let descs = [(0x10u32, 5u32), (0x20, 7), (0x40, 9)];
        assert_eq!(sub_56f680_scatter(&descs, 1), (5, 0x10));
        assert_eq!(sub_56f680_scatter(&descs, 2), (12, 0x30));
        assert_eq!(sub_56f680_scatter(&descs, 3), (21, 0x70));
        assert_eq!(sub_56f680_scatter(&descs, 0), (0, 0));
        let same_calls = Cell::new(0u32);
        let entry_calls = Cell::new(0u32);
        assert_eq!(
            sub_56f7c0_dispatch(
                true,
                false,
                || {
                    same_calls.set(same_calls.get() + 1);
                    7u32
                },
                || {
                    entry_calls.set(entry_calls.get() + 1);
                    8u32
                },
                0
            ),
            7
        );
        assert_eq!((same_calls.get(), entry_calls.get()), (1, 0));
        assert_eq!(sub_56f7c0_dispatch(false, false, || 7u32, || 8u32, 0), 0);
        assert_eq!(sub_56f7c0_dispatch(false, true, || 7u32, || 8u32, 0), 8);
        assert_eq!(sub_56f8c0_alloc_layer(false), None);
        assert_eq!(sub_56f8c0_alloc_layer(true), Some([0u32; 8]));
    }
}
