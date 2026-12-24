//! Complete retail models for 25 partial ledger rows at or above `0x004D0000`.
//!
//! Every model below was re-derived from the full x86 instruction stream of
//! the retail function (the generated C listing sometimes drops live register
//! values or folds an x87 branch into an uninitialised local).  The models
//! keep field offsets, constants, call order, callback arguments and both
//! return paths, and each function has a fresh test in this file.

#![allow(dead_code, clippy::too_many_arguments)]

use nfs4_engine::retail_math::{retail_cross3, retail_dot3, retail_normalize3};

// ---------------------------------------------------------------------------
// 0x004E13D0 / 0x004E1510 / 0x004E16D0 - binding packet variants
// ---------------------------------------------------------------------------

/// Per-slot binding tables consumed by the three packet builders:
/// `dword_7C3EC8[34*slot]` (two axis descriptors) and the two flag bytes
/// `byte_7C3EC0[136*slot]` / `byte_7C3EC1[136*slot]`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4eBindingGlobals {
    pub mode_present: bool,
    pub flags_lo: u8,
    pub flags_hi: u8,
}

/// Completed 19-dword packet handed to `sub_4E0450`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4ePacketOutcome {
    pub packet: [u32; 19],
    pub selector: u32,
    pub result: i32,
}

fn binding_slot(slot: u32, value: u32) -> u32 {
    slot.wrapping_shl(28).wrapping_add(value)
}

fn binding_packet_selector(slot: u32) -> u32 {
    u32::from(slot != 0)
}

/// `sub_4E13D0`: base packet from `sub_4E04D0`; when the slot mode flag is
/// set, slots 0/1 hold the two axis descriptors and the six flag bits patch
/// slots 2/3/10/12/8/4 with `(slot << 28) + {2,258,514,770,1026,1282}`.
/// The final `sub_4E0450(a1, packet, slot != 0)` receives selector 0/1.
pub fn sub_4e13d0_upgrade(
    a1: u32,
    slot: u32,
    base: [u32; 19],
    globals: &Sub4eBindingGlobals,
    finish: impl FnOnce(u32, &[u32; 19], u32) -> i32,
) -> Sub4ePacketOutcome {
    let mut packet = base;
    if globals.mode_present {
        packet[0] = slot.wrapping_shl(28).wrapping_add(0x0080_ff01);
        packet[1] = slot.wrapping_shl(28).wrapping_add(0x007f_0001);
    }
    if globals.flags_lo & 1 != 0 {
        packet[2] = binding_slot(slot, 2);
    }
    if globals.flags_lo & 2 != 0 {
        packet[3] = binding_slot(slot, 0x102);
    }
    if globals.flags_lo & 4 != 0 {
        packet[10] = binding_slot(slot, 0x202);
    }
    if globals.flags_lo & 8 != 0 {
        packet[12] = binding_slot(slot, 0x302);
    }
    if globals.flags_lo & 0x10 != 0 {
        packet[8] = binding_slot(slot, 0x402);
    }
    if globals.flags_lo & 0x20 != 0 {
        packet[4] = binding_slot(slot, 0x502);
    }
    let selector = binding_packet_selector(slot);
    let result = finish(a1, &packet, selector);
    Sub4ePacketOutcome {
        packet,
        selector,
        result,
    }
}

/// `sub_4E1510`: same base contract as `sub_4E13D0`; the mode flag also
/// patches slots 2/3 with `(slot << 28) + {0x017F0001,0x0180FF01}`.  Flag
/// bits 1/2/4+8/0x10 add slots 4/7/5+6/8, bit 0x80 adds slot 10 (`+0x702`),
/// and the two flags in `byte_7C3EC1` add slots 11/12 (`+0x802/+0x902`).
pub fn sub_4e1510_upgrade(
    a1: u32,
    slot: u32,
    base: [u32; 19],
    globals: &Sub4eBindingGlobals,
    finish: impl FnOnce(u32, &[u32; 19], u32) -> i32,
) -> Sub4ePacketOutcome {
    let mut packet = base;
    if globals.mode_present {
        packet[0] = slot.wrapping_shl(28).wrapping_add(0x0080_ff01);
        packet[1] = slot.wrapping_shl(28).wrapping_add(0x007f_0001);
        packet[2] = binding_slot(slot, 0x017f_0001);
        packet[3] = binding_slot(slot, 0x0180_ff01);
    }
    if globals.flags_lo & 1 != 0 {
        packet[4] = binding_slot(slot, 2);
    }
    if globals.flags_lo & 2 != 0 {
        packet[7] = binding_slot(slot, 0x102);
    }
    if globals.flags_lo & 4 != 0 && globals.flags_lo & 8 != 0 {
        packet[5] = binding_slot(slot, 0x202);
        packet[6] = binding_slot(slot, 0x302);
    }
    if globals.flags_lo & 0x10 != 0 {
        packet[8] = binding_slot(slot, 0x402);
    }
    if globals.flags_lo & 0x80 != 0 {
        packet[10] = binding_slot(slot, 0x702);
    }
    if globals.flags_hi & 1 != 0 {
        packet[11] = binding_slot(slot, 0x802);
    }
    if globals.flags_hi & 2 != 0 {
        packet[12] = binding_slot(slot, 0x902);
    }
    let selector = binding_packet_selector(slot);
    let result = finish(a1, &packet, selector);
    Sub4ePacketOutcome {
        packet,
        selector,
        result,
    }
}

/// `sub_4E16D0`: mode flag plus slots 0/1/2/3, flag bits 1/2/4+8/0x10 add
/// slots 4/7/5+6/8, then bits 0x20/0x40/0x80 add slots 10/11/12 with
/// `+0x502/+0x602/+0x702`; the tail call and selector match the other two.
pub fn sub_4e16d0_upgrade(
    a1: u32,
    slot: u32,
    base: [u32; 19],
    globals: &Sub4eBindingGlobals,
    finish: impl FnOnce(u32, &[u32; 19], u32) -> i32,
) -> Sub4ePacketOutcome {
    let mut packet = base;
    if globals.mode_present {
        packet[0] = slot.wrapping_shl(28).wrapping_add(0x0080_ff01);
        packet[1] = slot.wrapping_shl(28).wrapping_add(0x007f_0001);
        packet[2] = binding_slot(slot, 0x017f_0001);
        packet[3] = binding_slot(slot, 0x0180_ff01);
    }
    if globals.flags_lo & 1 != 0 {
        packet[4] = binding_slot(slot, 2);
    }
    if globals.flags_lo & 2 != 0 {
        packet[7] = binding_slot(slot, 0x102);
    }
    if globals.flags_lo & 4 != 0 && globals.flags_lo & 8 != 0 {
        packet[5] = binding_slot(slot, 0x202);
        packet[6] = binding_slot(slot, 0x302);
    }
    if globals.flags_lo & 0x10 != 0 {
        packet[8] = binding_slot(slot, 0x402);
    }
    if globals.flags_lo & 0x20 != 0 {
        packet[10] = binding_slot(slot, 0x502);
    }
    if globals.flags_lo & 0x40 != 0 {
        packet[11] = binding_slot(slot, 0x602);
    }
    if globals.flags_lo & 0x80 != 0 {
        packet[12] = binding_slot(slot, 0x702);
    }
    let selector = binding_packet_selector(slot);
    let result = finish(a1, &packet, selector);
    Sub4ePacketOutcome {
        packet,
        selector,
        result,
    }
}

// ---------------------------------------------------------------------------
// 0x004EE550 - high-bit palette entry to ARGB1555 with alpha scaling
// ---------------------------------------------------------------------------

/// `sub_4EE550`: only entries with bit 15 set are packed.  `v12` is
/// `((a1 as u16) << 3) & 0xFF`; when source alpha is not 0xFF the channel
/// scale becomes `v12 / (255 - alpha)`.  Source blue is multiplied in double
/// precision, truncated, clamped to 255, and the completed `[r,g,b,alpha]`
/// tuple goes through `sub_4EE210`.  The returned word is
/// `(r >> 3) << 10 | 0x8000 | (g >> 3) << 5 | (b >> 3)`.
pub fn sub_4ee550_upgrade(
    a1: u32,
    src: [u8; 4],
    mut palette: impl FnMut([u32; 4]) -> [i32; 3],
) -> i32 {
    if a1 & 0x8000 == 0 {
        return 0;
    }
    let v12 = ((a1 as u16) << 3) as u8 as u32;
    let mut scale = f64::from(v12);
    if src[3] != 0xff {
        scale /= 255.0 - f64::from(i16::from(src[3]));
    }
    let mut v8 = (f64::from(i16::from(src[2])) * scale) as i32;
    if v8 > 255 {
        v8 = 255;
    }
    let channels = palette([
        u32::from(src[0]),
        u32::from(src[1]),
        v8 as u32,
        u32::from(src[3]),
    ]);
    let v5 = ((channels[0] >> 3) << 10) | 0x8000;
    (32 * (channels[1] >> 3)) | v5 | (channels[2] >> 3)
}

// ---------------------------------------------------------------------------
// 0x004F5FD0 - negated relative vector, height gate and submission contract
// ---------------------------------------------------------------------------

/// One `sub_45BA50` submission: the three coordinates of the negated vector
/// (`a1 + 0xB0..0xB8`), the base vector with its middle coordinate shifted
/// by `v8` (`a1 + 0xC8..0xD0`), the forwarded `ecx` argument, `0.0` and
/// `flt_5B0974`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4f5fd0Submit {
    pub negated: [f32; 3],
    pub lowered: [f32; 3],
    pub a3: i32,
    pub a5: f32,
    pub a6: f32,
}

/// `sub_4F5FD0`: returns early when `[a1+0x1CC] != 0` or when the
/// `sub_439AB0(a1+8, index, a1+0xF8)` predicate rejects.  On success it
/// reads `v8` from the float table `dword_65A9CC[4*index]`, flips the sign
/// bit of all three components at `a1+0xB0`, and only continues when
/// `[a1+0xD8] + v8 < [a1+0x0C]` in the ordered x87 comparison.  It then
/// adds `v8` to the middle component of `[a1+0xC8]`, submits through
/// `sub_45BA50(a1, negated, a3, &lowered, 0.0, flt_5B0974)` and finishes with
/// `sub_4F5F20(a1)`.
pub fn sub_4f5fd0_upgrade(
    index: i32,
    blocked: bool,
    delta_table: &[f32],
    base: [f32; 3],
    limit: f32,
    offset: f32,
    low: [f32; 3],
    a3: i32,
    radius: f32,
    eligible: impl FnOnce(i32) -> bool,
    submit: impl FnOnce(Sub4f5fd0Submit),
    after: impl FnOnce(),
) -> Option<Sub4f5fd0Submit> {
    if blocked || !eligible(index) {
        return None;
    }
    let delta = *delta_table.get(index as usize)?;
    let negated = [
        f32::from_bits(base[0].to_bits() ^ 0x8000_0000),
        f32::from_bits(base[1].to_bits() ^ 0x8000_0000),
        f32::from_bits(base[2].to_bits() ^ 0x8000_0000),
    ];
    if !(offset + delta < limit) {
        return None;
    }
    let mut lowered = low;
    lowered[1] = (f64::from(low[1]) + f64::from(delta)) as f32;
    let submission = Sub4f5fd0Submit {
        negated,
        lowered,
        a3,
        a5: 0.0,
        a6: radius,
    };
    submit(submission);
    after();
    Some(submission)
}

// ---------------------------------------------------------------------------
// 0x004F63D0 - transformed vector, 84-byte target record and dot distance
// ---------------------------------------------------------------------------

/// Input fields of `sub_4F63D0` (offsets inside the caller's object).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4f63d0Input {
    /// `byte[a1+4] != 0` gate.
    pub enabled: bool,
    /// Vector copied from `a1 + 0xB0..0xB8` before `sub_4F4C00`.
    pub vec_b0: [f32; 3],
    /// Position `a1 + 8..0x10`.
    pub pos: [f32; 3],
    /// Dword pushed as the fourth `sub_4F4C00` argument.
    pub arg80: u32,
    /// Index `dword[a1+0xF8]` into the 84-byte table records.
    pub index62: usize,
}

/// Result of `sub_4F63D0`; `updated == false` leaves the vector and the
/// distance field untouched.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4f63d0Outcome {
    pub updated: bool,
    pub vec: [f32; 3],
    pub distance: f32,
}

/// `sub_4F63D0`: when `byte[a1+4]` is set, copies `[a1+0xB0..0xB8]` to a
/// stack vector, calls `sub_4F4C00(a1, &vec, a2, [a1+0x80])` and
/// `sub_4F4D90(a1)`.  The 84-byte record `dword_64F1A4 + 84*[a1+0xF8]`
/// supplies three coordinates at offsets 0/4/8 and one constant at offset
/// 0x24 (repeated three times); the function stores the dot product of
/// `[a1+8..0x10] - coordinates` with that constant vector into the float at
/// `a1+0x1A0` and returns `a1`.
pub fn sub_4f63d0_upgrade(
    input: &Sub4f63d0Input,
    a2: i32,
    table: &[[f32; 21]],
    mut transform: impl FnMut(&mut [f32; 3], i32, u32),
    mut after_transform: impl FnMut(),
) -> Sub4f63d0Outcome {
    if !input.enabled {
        return Sub4f63d0Outcome {
            updated: false,
            vec: input.vec_b0,
            distance: 0.0,
        };
    }
    let mut vec = input.vec_b0;
    transform(&mut vec, a2, input.arg80);
    after_transform();
    let entry = &table[input.index62];
    let diff = [
        (f64::from(input.pos[0]) - f64::from(entry[0])) as f32,
        (f64::from(input.pos[1]) - f64::from(entry[1])) as f32,
        (f64::from(input.pos[2]) - f64::from(entry[2])) as f32,
    ];
    let constant = [entry[9], entry[9], entry[9]];
    let distance = retail_dot3(diff, constant) as f32;
    Sub4f63d0Outcome {
        updated: true,
        vec,
        distance,
    }
}

// ---------------------------------------------------------------------------
// 0x00512F40 - record dump loop (4 + 80 + 40 bytes and optional payload)
// ---------------------------------------------------------------------------

/// One record returned by `sub_453430`: `payload == None` models a null
/// `v7`, while `payload_len` is the separate `v8` dword.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub512f40Record {
    pub payload: Option<Vec<u8>>,
    pub payload_len: i32,
    pub block80: [u8; 80],
    pub block40: [u8; 40],
}

/// `sub_512F40`: with a null file handle it returns 0 without seeking or
/// writing.  Otherwise it seeks to `offset` (whence 0), then for every index
/// `0..count` calls `sub_453430(i, &v7, block80, &v8, block40)` and writes
/// in that order: the 4-byte `v8`, the 80-byte block, the 40-byte block and
/// finally `v8` bytes from `v7` when both `v7` and `v8` are nonzero (with
/// `sub_545B30(v7)` after the payload write).  It returns the final index.
pub fn sub_512f40_upgrade(
    file: u32,
    offset: i32,
    count: i32,
    mut provide: impl FnMut(i32) -> Sub512f40Record,
    mut seek: impl FnMut(u32, i32, i32),
    mut write: impl FnMut(&[u8]),
    mut free: impl FnMut(),
) -> i32 {
    if file == 0 {
        return 0;
    }
    seek(file, offset, 0);
    let mut i = 0;
    while i < count {
        let record = provide(i);
        write(&record.payload_len.to_le_bytes());
        write(&record.block80);
        write(&record.block40);
        if let Some(payload) = &record.payload {
            if record.payload_len != 0 {
                let n = record.payload_len as usize;
                write(&payload[..n]);
                free();
            }
        }
        i += 1;
    }
    i
}

// ---------------------------------------------------------------------------
// 0x0051A390 - image-dimension / code / flag filter scan
// ---------------------------------------------------------------------------

/// One 40-byte record of the context table at `ctx+0x40`; entries are
/// indexed from 1 up to `count`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub51a390Entry {
    pub width: i32,
    pub height: i32,
    pub code: i32,
    pub field16: i32,
    pub flags: i32,
    pub field20: i32,
    pub field24: i32,
}

/// `sub_51A390`: scans `i = 1..=count`.  `dword_7C3D54 + 2` must not exceed
/// `entry.field20`, the aspect must satisfy `3*width == 4*height`, the code
/// must be 15/16 (or 32 when `dword_8287C0 & 1 == 0`), flags must have bit 1
/// set and bit 2 clear, and `2*width*height` must fit into
/// `dword_5BEFA4 / (dword_7C3D54+2)`.  Hits call the callback with
/// `(eax=i, edx=width, ecx=code, ebx=height, stack=field24 >= denom)` and the
/// function returns `count + 1`.
pub fn sub_51a390_upgrade(
    guard_low_bit: bool,
    entries: &[Sub51a390Entry],
    count: i32,
    tick_limit: i32,
    area_cap: i32,
    mut on_hit: impl FnMut(i32, i32, i32, i32, bool),
) -> i32 {
    let denom = tick_limit.wrapping_add(2);
    let mut i = 1;
    while i <= count {
        let entry = entries[i as usize];
        if entry.field20 >= denom
            && entry.width.wrapping_mul(3) == entry.height.wrapping_mul(4)
            && (entry.code == 15 || entry.code == 16 || (entry.code == 32 && !guard_low_bit))
            && (entry.flags & 1) != 0
            && (entry.flags & 2) == 0
            && entry.height.wrapping_mul(entry.width).wrapping_mul(2) <= area_cap / denom
        {
            on_hit(
                i,
                entry.width,
                entry.height,
                entry.code,
                denom <= entry.field24,
            );
        }
        i += 1;
    }
    i
}

// ---------------------------------------------------------------------------
// 0x00527BC0 - non-zero vector normalisation and random spawn loop
// ---------------------------------------------------------------------------

/// Object mutated by a successful `sub_5277D0` spawn: `byte122 = 0` and the
/// first dword shifted right by one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub527bc0Object {
    pub first_dword: u32,
    pub byte122: u8,
}

/// Return shape of `sub_527BC0`: the all-zero direction gate returns the
/// caller object unchanged (`scanned == false`); otherwise the scan returns
/// the `byte122` count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub527bc0Outcome {
    pub scanned: bool,
    pub value: i32,
}

/// `sub_527BC0`: copies `unk_8981AC..B4` as the prefix vector, tests the
/// three dwords at `a1+24..32` with `& 0x7FFFFFFF`, normalises the direction
/// with `sub_547090`, then loops `i < byte[a1+122]`: `scale = rand*0.75 +
/// 0.25`, `sub_5277D0([a1+124], a1+12, scale, normalized, prefix, direction)`
/// returning a spawned object whose byte 122 is cleared and first dword
/// halved.
pub fn sub_527bc0_upgrade(
    direction: [f32; 3],
    count: u8,
    source_id: u32,
    offset: [f32; 3],
    prefix: [f32; 3],
    mut random: impl FnMut() -> f64,
    mut spawn: impl FnMut(u32, [f32; 3], f32, [f32; 3], [f32; 3], [f32; 3]) -> Option<usize>,
    objects: &mut [Sub527bc0Object],
) -> Sub527bc0Outcome {
    let nonzero = direction
        .iter()
        .any(|value| value.to_bits() & 0x7fff_ffff != 0);
    if !nonzero {
        return Sub527bc0Outcome {
            scanned: false,
            value: 0,
        };
    }
    let normalized = retail_normalize3(direction);
    let mut i = 0u8;
    while i < count {
        let scale = (random() * 0.75 + 0.25) as f32;
        if let Some(index) = spawn(source_id, offset, scale, normalized, prefix, direction) {
            if let Some(object) = objects.get_mut(index) {
                object.byte122 = 0;
                object.first_dword >>= 1;
            }
        }
        i = i.wrapping_add(1);
    }
    Sub527bc0Outcome {
        scanned: true,
        value: count as i32,
    }
}

// ---------------------------------------------------------------------------
// 0x0052DB50 - stream queue registration and first-worker start
// ---------------------------------------------------------------------------

/// Stream fields touched by `sub_52DB50`; `state_28` is the guarded word at
/// `stream + 0x28`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub52db50Stream {
    pub state_28: i32,
    pub flag_38: bool,
    pub value_30: u32,
    pub value_2c: u32,
}

/// Result of `sub_52DB50`: either the error string path, the no-entry path,
/// or the filled entry plus the optional first worker start.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub52db50Outcome {
    pub returned: u32,
    pub entry_written: bool,
    pub field_10: u32,
    pub stored_name: String,
    pub field_11c: u32,
    pub field_120: u32,
    pub registered: bool,
    pub old_state_28: i32,
    pub worker: Option<(u32, u32)>,
}

/// `sub_52DB50`: `sub_52C700(a1, &v9, &v11)` failure calls the string
/// error hook and returns 0.  `sub_52C850(v9)` NULL also returns 0.  A
/// returned entry gets `[+0x10]=0`, `strncpy(entry+0x14, a2, 0x103)`,
/// `[+0x11C]=a4`, `[+0x120]=a3`, then `sub_52C8F0(v9, entry)`.  Under the
/// critical section, `v12=[v9+0x28]`; zero is replaced by one and triggers
/// `sub_52CF60(v9, [v9+0x30] if [v9+0x38] else [v9+0x2C])`.  The return is
/// the entry's first dword.
pub fn sub_52db50_upgrade(
    open_result: Option<(u32, u32)>,
    entry_slot: Option<u32>,
    entry_first_dword: u32,
    name: &str,
    a3: u32,
    a4: u32,
    stream: &mut Sub52db50Stream,
    mut on_error: impl FnMut(&str),
    mut on_lock: impl FnMut(bool),
    mut on_register: impl FnMut(u32, u32),
) -> Sub52db50Outcome {
    let mut outcome = Sub52db50Outcome::default();
    let Some((v9, _v11)) = open_result else {
        on_error("STREAM_queuefile - invalid stream handle");
        return outcome;
    };
    let Some(entry) = entry_slot else {
        return outcome;
    };
    outcome.entry_written = true;
    outcome.field_10 = 0;
    outcome.stored_name = name.to_string();
    outcome.field_11c = a4;
    outcome.field_120 = a3;
    outcome.registered = true;
    on_register(v9, entry);
    on_lock(true);
    outcome.old_state_28 = stream.state_28;
    if stream.state_28 == 0 {
        stream.state_28 = 1;
    }
    on_lock(false);
    if outcome.old_state_28 == 0 {
        let argument = if stream.flag_38 {
            stream.value_30
        } else {
            stream.value_2c
        };
        outcome.worker = Some((v9, argument));
    }
    outcome.returned = entry_first_dword;
    outcome
}

// ---------------------------------------------------------------------------
// 0x00534F80 - first-character dispatch and 0x532920 tail call
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub534f80Target {
    pub word4: u16,
    pub word6: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub534f80Source {
    pub first_dword: u32,
    pub word4: u16,
    pub word6: u16,
}

/// `sub_534F80`: when `*a3 == 0`, the low byte of `*a2` is dispatched:
/// `'x'` calls `sub_534C50(a2, 1)` and sets 3; `'{'` calls `sub_5553A0()`,
/// reports `"BAD CLUT"` when zero and sets `off_5C2EB0 = v6 + 16` + state 3;
/// `'} '` sets 7; `'~'` sets 3; anything else returns -1.  After a valid
/// dispatch it calls `sub_532920(a1, a2, 0, NULL, a3)`, copies the two words
/// at `a2+6` and `a2+4` to `a1+6`/`a1+4`, restores `off_5C2EB0` and returns 0.
pub fn sub_534f80_upgrade(
    target: &mut Sub534f80Target,
    source: &mut Sub534f80Source,
    a3: &mut i32,
    global_5c2eb0: &mut u32,
    mut cluth_alloc: impl FnMut() -> u32,
    mut report_bad_clut: impl FnMut(&str),
    mut on_x: impl FnMut(),
    mut parse: impl FnMut(&mut Sub534f80Target, &Sub534f80Source, i32),
) -> i32 {
    let saved_global = *global_5c2eb0;
    if *a3 == 0 {
        match (source.first_dword & 0xff) as u8 {
            b'x' => {
                on_x();
                *a3 = 3;
            }
            b'{' => {
                let v6 = cluth_alloc();
                if v6 == 0 {
                    report_bad_clut("BAD CLUT");
                }
                *global_5c2eb0 = v6.wrapping_add(16);
                *a3 = 3;
            }
            b'}' => *a3 = 7,
            b'~' => *a3 = 3,
            _ => return -1,
        }
    }
    parse(target, source, *a3);
    target.word6 = source.word6;
    target.word4 = source.word4;
    *global_5c2eb0 = saved_global;
    0
}

// ---------------------------------------------------------------------------
// 0x005399B0 - symmetric offset points from a normalised edge and normal
// ---------------------------------------------------------------------------

/// `sub_5399B0`: `v10 = a4 - a2`, normalised by `sub_4E9C80` (which returns
/// the old length, discarded), then `sub_547030(v10, a3)` produces the
/// cross vector (via ebx).  The six output floats are
/// `center - cross*a6` followed by `center + cross*a6`; the function returns
/// the output pointer, i.e. the six values above.
pub fn sub_5399b0_upgrade(
    center: [f32; 3],
    a2: [f32; 3],
    normal: [f32; 3],
    a4: [f32; 3],
    distance: f32,
) -> [f32; 6] {
    let diff = [
        (f64::from(a4[0]) - f64::from(a2[0])) as f32,
        (f64::from(a4[1]) - f64::from(a2[1])) as f32,
        (f64::from(a4[2]) - f64::from(a2[2])) as f32,
    ];
    let normalized = retail_normalize3(diff);
    let cross = retail_cross3(normalized, normal);
    let mut out = [0.0_f32; 6];
    for i in 0..3 {
        let scaled = f64::from(cross[i]) * f64::from(distance);
        out[i] = (f64::from(center[i]) - scaled) as f32;
        out[i + 3] = (f64::from(center[i]) + scaled) as f32;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0053B540 - 72-dword selection table and mode-dependent callbacks
// ---------------------------------------------------------------------------

/// The three list objects passed to `sub_4E5110` by `sub_53B540`.
pub const SUB_53B540_TABLE_TARGETS: [u32; 3] = [0x008a_f090, 0x008a_f1b0, 0x008a_f2d0];

/// `sub_53B540`: `value = dword_8AF180[72 * *dword_8AF08C + a1]`.
/// Mode 2 returns `value` when it equals `dword_852960`; otherwise it calls
/// `sub_4E5110` with objects `0x8AF090`, `0x8AF1B0`, `0x8AF2D0`, argument
/// `&value`, callback `sub_53BE50`, ebx 0, and returns the last result.  In
/// the other mode, `result = (i16)sub_4FBBA0(word_82656A)`; equality with
/// `value` returns the sign-extended 16-bit result, otherwise only
/// `0x8AF090` is passed and `sub_4EA5B0(value)` supplies the return.
pub fn sub_53b540_upgrade(
    a1: usize,
    selector: usize,
    table: &[i32],
    mode: i32,
    mode2_current: i32,
    other_source: i32,
    compare: impl FnOnce(i32) -> i32,
    mut dispatch: impl FnMut(u32, i32) -> i32,
    mut fallback: impl FnMut(i32) -> i32,
) -> i32 {
    let value = table[72 * selector + a1];
    if mode == 2 {
        if value == mode2_current {
            return value;
        }
    } else {
        let evaluated = (compare(other_source) as i16) as i32;
        if evaluated == value {
            return evaluated;
        }
    }
    if mode == 2 {
        let mut last = 0;
        for target in SUB_53B540_TABLE_TARGETS {
            last = dispatch(target, value);
        }
        last
    } else {
        dispatch(SUB_53B540_TABLE_TARGETS[0], value);
        fallback(value)
    }
}

// ---------------------------------------------------------------------------
// 0x0053E370 - tile scan, 32x30 cell copy, indexed draw and cleanup
// ---------------------------------------------------------------------------

/// One observed call of the `sub_53E370` model.  The numeric fields are the
/// register/stack values fixed by the disassembly; `AllocTemp` carries the
/// `0x40000` size, `a3` in ecx and the `0x10` ebx.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub53e370Step {
    AllocTemp {
        size: u32,
        arg: u32,
        align: u32,
    },
    AllocCanvas {
        eax: i32,
        edx: i32,
        ecx: u32,
        ebx: u32,
    },
    CanvasBegin {
        canvas: u32,
    },
    SetupRect {
        eax: u32,
        edx: u32,
        ecx: u32,
        ebx: u32,
        a5: u32,
        a6: u32,
    },
    CanvasEnd,
    FillSurface {
        surface: u32,
        mode: i32,
    },
    PaintTile {
        dst: u32,
        src: u32,
        width: i32,
        height: i32,
        x: i32,
        y: i32,
    },
    Draw {
        index: u32,
        src: u32,
        zero: u32,
    },
    FreeTemp {
        ptr: u32,
    },
    FinishCanvas {
        canvas: u32,
    },
}

/// `sub_53E370`: allocates the `0x40000` scratch block and a canvas object
/// (`eax=96*a4`, `edx=90*a3+2`, `ecx=16`, `ebx=16`), runs the two setup
/// callbacks plus `sub_555C10(0,0,a6,a5,a7,a8)`, fills `[canvas+0x20]`
/// (`sub_534C50(surface,0)`), then for `i in 0..3*a3` and
/// `j in 0..3*a4` calls
/// `sub_53E290(surface, temp, 30, 32, 32*j, 30*i)` and
/// `dword_9E8004(dword_8B11E8[36*a2+12*i+3*a1+j], temp, 0)`.  After the loops
/// it frees the scratch block when non-null and returns `sub_551E40(canvas)`.
pub fn sub_53e370_upgrade(
    a1: u32,
    a2: u32,
    a3: usize,
    a4: usize,
    surface: u32,
    rect_args: [u32; 4],
    mut hook: impl FnMut(Sub53e370Step) -> u32,
) -> i32 {
    let temp = hook(Sub53e370Step::AllocTemp {
        size: 0x40000,
        arg: a3 as u32,
        align: 0x10,
    });
    let canvas = hook(Sub53e370Step::AllocCanvas {
        eax: 96 * a4 as i32,
        edx: 90 * a3 as i32 + 2,
        ecx: 0x10,
        ebx: 0x10,
    });
    hook(Sub53e370Step::CanvasBegin { canvas });
    hook(Sub53e370Step::SetupRect {
        eax: 0,
        edx: 0,
        ecx: rect_args[1],
        ebx: rect_args[0],
        a5: rect_args[2],
        a6: rect_args[3],
    });
    hook(Sub53e370Step::CanvasEnd);
    hook(Sub53e370Step::FillSurface { surface, mode: 0 });
    let rows = 3 * a3;
    let cols = 3 * a4;
    for i in 0..rows {
        for j in 0..cols {
            hook(Sub53e370Step::PaintTile {
                dst: surface,
                src: temp,
                width: 30,
                height: 32,
                x: 32 * j as i32,
                y: 30 * i as i32,
            });
            let index = 36 * a2 + 12 * i as u32 + 3 * a1 + j as u32;
            hook(Sub53e370Step::Draw {
                index,
                src: temp,
                zero: 0,
            });
        }
    }
    if temp != 0 {
        hook(Sub53e370Step::FreeTemp { ptr: temp });
    }
    hook(Sub53e370Step::FinishCanvas { canvas }) as i32
}

// ---------------------------------------------------------------------------
// 0x00540AC0 / 0x00541270 - movie menu alloc/init/free sequence
// ---------------------------------------------------------------------------

/// Shape of the three non-allocation calls of the movie-menu builder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub540ac0Control {
    SetFlag(i32),
    Fill { menu: u32, kind: i32 },
    Enter { menu: u32, arg: i32 },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub540ac0Outcome {
    pub returned: i32,
    pub menu: u32,
    /// Pointers at menu offsets `0x60, 0x68, 0x64, 0x6C` (fields 24, 26,
    /// 25, 27), in allocation order.
    pub buffers: [u32; 4],
    pub controls: Vec<Sub540ac0Control>,
    pub freed: Vec<u32>,
}

fn fill_movie_menu(
    kind: i32,
    mut alloc: impl FnMut(u32, i32) -> u32,
    mut control: impl FnMut(Sub540ac0Control),
) -> Sub540ac0Outcome {
    let menu = alloc(0x70, 0);
    let p24 = alloc(5, 1);
    let p26 = alloc(5, 2);
    let p25 = alloc(0x104, 3);
    let p27 = alloc(0x104, 4);
    control(Sub540ac0Control::SetFlag(1));
    control(Sub540ac0Control::Fill { menu, kind });
    control(Sub540ac0Control::Enter { menu, arg: 1 });
    let mut freed = Vec::new();
    for pointer in [p24, p26, p25, p27] {
        if pointer != 0 {
            freed.push(pointer);
        }
    }
    if menu != 0 {
        freed.push(menu);
    }
    Sub540ac0Outcome {
        returned: 1,
        menu,
        buffers: [p24, p26, p25, p27],
        controls: vec![
            Sub540ac0Control::SetFlag(1),
            Sub540ac0Control::Fill { menu, kind },
            Sub540ac0Control::Enter { menu, arg: 1 },
        ],
        freed,
    }
}

/// `sub_540AC0`: allocates `[0x70]` + four buffers in the order
/// `5,5,0x104,0x104` stored at offsets `0x60/0x68/0x64/0x6C`, calls
/// `sub_53DE60(1)`, `sub_53F490(menu,6,0)`, `sub_5405E0(menu,1,?)`, frees
/// each non-null buffer in offset order `0x60,0x68,0x64,0x6C` then the menu,
/// and returns 1.
pub fn sub_540ac0_upgrade(
    mut alloc: impl FnMut(u32, i32) -> u32,
    mut control: impl FnMut(Sub540ac0Control),
) -> Sub540ac0Outcome {
    fill_movie_menu(6, &mut alloc, &mut control)
}

/// `sub_541270`: the allocation/free sequence runs only when `a2 == 9` and
/// `[a1+0x5C] != 0`.  Its fill kind is 4 (`sub_53F490(menu,4,0)`); in every
/// case the function returns 1.
pub fn sub_541270_upgrade(
    a2: i32,
    field_5c_nonzero: bool,
    mut alloc: impl FnMut(u32, i32) -> u32,
    mut control: impl FnMut(Sub540ac0Control),
) -> Sub540ac0Outcome {
    if a2 != 9 || !field_5c_nonzero {
        return Sub540ac0Outcome {
            returned: 1,
            ..Sub540ac0Outcome::default()
        };
    }
    fill_movie_menu(4, &mut alloc, &mut control)
}

// ---------------------------------------------------------------------------
// 0x00542AF0 - particle spawn randomisation and 100-dword slot clearing
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub542af0Outcome {
    pub result: i32,
    pub tint_indices: Vec<usize>,
    pub positions: Vec<(usize, [f32; 3])>,
    pub cleared: Vec<usize>,
}

/// `sub_542AF0`: `v5 = [a1+4]`.  If `dword_8B1BCC` is zero it returns `v5`.
/// With a zero `sub_439B00(a1)` result, for `i < dword_8B1BD4` it writes
/// zero at `byte_8B1C51[9600*v5+12*i]` and fills three floats at index
/// `2400*v5+3*i`:
/// `r1*flt_8B1BFC*flt_5A9D97 - flt_8B1BFC + [a1+8]`,
/// `r2*flt_8B1C08 + flt_8B1C00 + [a1+12]`,
/// `r3*flt_8B1BFC*flt_5A9D97 - flt_8B1BFC + [a1+16]`.
/// The final loop clears `dword_8C1650[100*v5+5*j]` for
/// `j < dword_8B1C18` and returns `max(dword_8B1C18,0)`.
pub fn sub_542af0_upgrade(
    base: i32,
    origin: [f32; 3],
    enabled: bool,
    is_special: impl FnOnce(i32) -> bool,
    mut random: impl FnMut() -> f64,
    count: i32,
    clear_count: i32,
    scale: f32,
    zscale: f32,
    yscale: f32,
    ybias: f32,
) -> Sub542af0Outcome {
    let mut outcome = Sub542af0Outcome {
        result: base,
        ..Sub542af0Outcome::default()
    };
    if !enabled {
        return outcome;
    }
    if !is_special(base) {
        let base_usize = base as usize;
        for i in 0..count.max(0) {
            let iu = i as usize;
            outcome
                .tint_indices
                .push(9600usize.wrapping_mul(base_usize).wrapping_add(12 * iu));
            let r1 = random();
            let x = (r1 * f64::from(scale) * f64::from(zscale) - f64::from(scale)
                + f64::from(origin[0])) as f32;
            let r2 = random();
            let y = (r2 * f64::from(yscale) + f64::from(ybias) + f64::from(origin[1])) as f32;
            let r3 = random();
            let z = (r3 * f64::from(scale) * f64::from(zscale) - f64::from(scale)
                + f64::from(origin[2])) as f32;
            outcome.positions.push((
                2400usize.wrapping_mul(base_usize).wrapping_add(3 * iu),
                [x, y, z],
            ));
        }
    }
    for j in 0..clear_count.max(0) {
        outcome.cleared.push(
            100usize
                .wrapping_mul(base as usize)
                .wrapping_add(5 * j as usize),
        );
    }
    outcome.result = clear_count.max(0);
    outcome
}

// ---------------------------------------------------------------------------
// 0x0054A8B8 - 32-record owner sweep and per-slot pointer clear
// ---------------------------------------------------------------------------

/// `sub_54A8B8`: returns -10 when `byte_9EF370 == 0`.  `a1 == -1` calls the
/// same function for slots 0..64 with `a2 = 0` and returns 0.
/// `sub_563BD0(a2) != 0` returns -8.  Otherwise it scans the 32 records at
/// `dword_9EF3B8` (100 bytes apart, end `+0xC80`), and for every record whose
/// `*(i32*)(record+7) >> 24` equals `a1` calls `sub_54B010(record,
/// dword_9F0038)`.  It then calls `sub_54A860(end, word_at(slot_record+6))`,
/// clears `dword_9F0038[3*a1]` and `byte_9F0040[4*3*a1]`, and returns 0.
pub fn sub_54a8b8_upgrade(
    a1: i32,
    a2: i32,
    gate: bool,
    records: &mut [[u8; 100]],
    slot_ptrs: &mut [u32],
    slot_flag_bytes: &mut [u8],
    slot_record_word6: u16,
    foreign: impl FnOnce(i32) -> bool,
    mut drop_record: impl FnMut(usize),
    mut finish: impl FnMut(usize, u16),
    mut sweep_slot: impl FnMut(i32, i32),
) -> i32 {
    if !gate {
        return -10;
    }
    if a1 == -1 {
        for slot in 0..64 {
            sweep_slot(slot, 0);
        }
        return 0;
    }
    if foreign(a2) {
        return -8;
    }
    for (index, record) in records.iter().enumerate() {
        let owner = i32::from_le_bytes([record[7], record[8], record[9], record[10]]) >> 24;
        if owner == a1 {
            drop_record(index);
        }
    }
    finish(records.len(), slot_record_word6);
    let slot_index = 3usize.wrapping_mul(a1 as usize);
    slot_ptrs[slot_index] = 0;
    slot_flag_bytes[4 * slot_index] = 0;
    0
}

// ---------------------------------------------------------------------------
// 0x00553880 - rounded 32-byte record copy and finaliser call
// ---------------------------------------------------------------------------

/// `sub_553880`: a null object returns 0.  Otherwise `count=[a1+4]`,
/// `total=32*count`, `temp_size=(total+3)&!3`; when `temp_size` is smaller
/// than `stackavail_()` the function copies `total` bytes from `a1+8` to the
/// stack temporary.  It always calls `sub_552F90(a1[0], count,
/// dword_5C4464, temporary-or-null)` and returns that result.
pub fn sub_553880_upgrade(
    object_present: bool,
    first: u32,
    count: u32,
    source: &[u8],
    stack_available: u32,
    global: u32,
    mut submit: impl FnMut(u32, u32, u32, Option<&[u8]>) -> i32,
) -> i32 {
    if !object_present {
        return 0;
    }
    let total = count.wrapping_mul(32);
    let temp_size = total.wrapping_add(3) & !3;
    let temporary = if temp_size < stack_available {
        Some(&source[..total as usize])
    } else {
        None
    };
    submit(first, count, global, temporary)
}

// ---------------------------------------------------------------------------
// 0x0055B1E0 - five-entry VRAM font picker with environment override
// ---------------------------------------------------------------------------

/// `sub_55B1E0`: calls `dword_9E801C()` for the context, then walks the five
/// candidate pairs `dword_5C59C8[8*i]` (candidate value) /
/// `dword_5C59CC[8*i]` (second gate mask).  A candidate outside
/// `[ctx+0x2C]` is skipped; `*(ctx+0x30 + 4*value)` must be nonzero and
/// `sub_55B170(ptr)` must be zero; if the mask is nonzero `sub_55B180()` must
/// be nonzero.  The first accepted value is returned, unless `getenv_(
/// "VRAMFONTTYPE")` returns text, in which case its `atoi_` result wins.
pub fn sub_55b1e0_upgrade(
    limit: u32,
    context_values: &[u32],
    candidates: &[(u32, u32)],
    mut reject: impl FnMut(u32) -> bool,
    mut second_gate: impl FnMut() -> bool,
    env: Option<&str>,
) -> u32 {
    let mut selected = 0u32;
    for &(value, mask) in candidates {
        if value > limit {
            continue;
        }
        let Some(&pointer) = context_values.get(value as usize) else {
            continue;
        };
        if pointer == 0 {
            continue;
        }
        if reject(pointer) {
            continue;
        }
        if mask != 0 && !second_gate() {
            continue;
        }
        selected = value;
        break;
    }
    match env {
        Some(text) => text.trim().parse::<i32>().map(|v| v as u32).unwrap_or(0),
        None => selected,
    }
}

// ---------------------------------------------------------------------------
// 0x0055CFE0 - connection slot object initialisation and sequence wrap
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub55cfe0Slot {
    /// `dword[slot + 0]`: non-zero means the per-slot lock is live.
    pub initialized: u32,
    /// `dword[slot + 0x60]`: 24-bit sequence.
    pub sequence: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55cfe0Object {
    pub field8: u32,
    pub field4: u32,
    pub byte_10: u8,
    pub byte_11: u8,
    pub byte_0c: u8,
    pub word_1c: u32,
    pub zeroed_14_to_2c: bool,
}

/// `sub_55CFE0`: acquires the object with `sub_56DFD0(&stru_9EDB1C)`; a null
/// result returns 0.  A zero `[slot]` first calls `sub_55CEF0(a3)`.  The
/// object clears `[+0x10]` and `[+0x14..+0x2C]`, stores `a4` at `+0x1C`,
/// `a2`'s low byte at `+0x11`, `a1` at `+0x8`, clears the low nibble of
/// `[+0x0C]`, then (only when `[slot] != 0`) locks with `sub_56E610` and
/// later unlocks with `sub_56E630`.  `[+4] = a3 | ([slot+0x60] << 5)`; the
/// sequence advances modulo 0x1000000 and a zero result becomes 1.
pub fn sub_55cfe0_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    slot: &mut Sub55cfe0Slot,
    initial_byte_0c: u8,
    acquire: impl FnOnce() -> Option<u32>,
    init_slot: impl FnOnce(&mut Sub55cfe0Slot),
    mut lock: impl FnMut() -> u32,
    mut unlock: impl FnMut(u32),
) -> Option<(u32, Sub55cfe0Object)> {
    let pointer = acquire()?;
    if slot.initialized == 0 {
        init_slot(slot);
    }
    let mut object = Sub55cfe0Object {
        field8: a1,
        field4: 0,
        byte_10: 0,
        byte_11: (a2 & 0xff) as u8,
        byte_0c: initial_byte_0c & 0xf0,
        word_1c: a4,
        zeroed_14_to_2c: true,
    };
    let mut lock_result = 0;
    if slot.initialized != 0 {
        lock_result = lock();
    }
    object.field4 = a3 | slot.sequence.wrapping_shl(5);
    let next = slot.sequence.wrapping_add(1) & 0x00ff_ffff;
    slot.sequence = if next == 0 { 1 } else { next };
    if slot.initialized != 0 {
        unlock(lock_result);
    }
    Some((pointer, object))
}

// ---------------------------------------------------------------------------
// 0x00565598 - signed byte axis stepping over six callbacks
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub565598State {
    pub x: u8,
    pub y: u8,
    pub target_x: u8,
    pub target_y: u8,
    pub step_x: u8,
    pub step_y: u8,
}

/// One callback site of `sub_565598`; offsets are relative to the state
/// pointer and the pointer arguments are `state+0xD90`, `state+0xD64`,
/// `state+0xC`.  `Advance` carries the `sub_54B9B0`-style return from the
/// second callback and `dword_9F55A4+16` as its ebx limit pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub565598Step {
    Position {
        offset: u32,
        x: i8,
        y: i8,
    },
    BeforeAdvance {
        offset: u32,
        one: i32,
    },
    Advance {
        state_offset: u32,
        previous: i32,
        limit: u32,
    },
    ReadSlot {
        offset: u32,
        one: i32,
        limit: u32,
    },
    Commit {
        offset: u32,
        one: i32,
        slot_value: u32,
        destination: u32,
    },
    Tick {
        one: i32,
        index: i32,
        slot_value: u32,
    },
}

/// `sub_565598`: while `(x != target_x || y != target_y) && budget != 0`,
/// decrements the budget, adds `step_x`/`step_y` only to axes not already at
/// target, calls `[state+0xDBC](state+0xD90, x, y)`, then
/// `[state+0xDB4](state+0xD64, 1)`.  `[state+0xDA8](state+0xC, result,
/// dword_9F55A4+16)` must return > 0 or the loop stops.  Each iteration then
/// initialises the slot to `dword_9F55A8`, calls
/// `[state+0xDB8](state+0xD64, 1, dword_9F55A4+16, &slot)`,
/// `[state+0xDC0](state+0xD90, 1, slot, dword_9F55A0 + 4*(i << shift))`
/// (where `shift = dword_9F034F >> 24`) and the optional
/// `dword_9F035C(state, 1, i, slot)`.  It returns the number of iterations.
pub fn sub_565598_upgrade(
    state: &mut Sub565598State,
    mut budget: i32,
    shift: u32,
    dword_9f55a4: u32,
    dword_9f55a0: u32,
    dword_9f55a8: u32,
    has_tick: bool,
    mut hook: impl FnMut(Sub565598Step, &mut u32) -> i32,
) -> i32 {
    let mut index = 0i32;
    let limit = dword_9f55a4.wrapping_add(16);
    while (state.x != state.target_x || state.y != state.target_y) && budget != 0 {
        budget -= 1;
        if state.x != state.target_x {
            state.x = state.x.wrapping_add(state.step_x);
        }
        if state.y != state.target_y {
            state.y = state.y.wrapping_add(state.step_y);
        }
        let mut unused_slot = 0u32;
        hook(
            Sub565598Step::Position {
                offset: 0xd90,
                x: state.x as i8,
                y: state.y as i8,
            },
            &mut unused_slot,
        );
        let previous = hook(
            Sub565598Step::BeforeAdvance {
                offset: 0xd64,
                one: 1,
            },
            &mut unused_slot,
        );
        let previous = hook(
            Sub565598Step::Advance {
                state_offset: 0xc,
                previous,
                limit,
            },
            &mut unused_slot,
        );
        if previous <= 0 {
            break;
        }
        let mut slot = dword_9f55a8;
        hook(
            Sub565598Step::ReadSlot {
                offset: 0xd64,
                one: 1,
                limit,
            },
            &mut slot,
        );
        let destination =
            dword_9f55a0.wrapping_add((index as u32).wrapping_shl(shift & 31).wrapping_mul(4));
        hook(
            Sub565598Step::Commit {
                offset: 0xd90,
                one: 1,
                slot_value: slot,
                destination,
            },
            &mut slot,
        );
        if has_tick {
            hook(
                Sub565598Step::Tick {
                    one: 1,
                    index,
                    slot_value: slot,
                },
                &mut slot,
            );
        }
        index = index.wrapping_add(1);
    }
    index
}

// ---------------------------------------------------------------------------
// 0x00568840 / 0x005688A0 - 64-by-32 quotient then remainder reconstruction
// ---------------------------------------------------------------------------

/// Exact 32-iteration restoring step shared by both division wrappers.
fn div_u64_u32_step(low: u32, high: u32, divisor: u32) -> u32 {
    let mut low_reg = low;
    let mut high_reg = high;
    let mut quotient = 0u32;
    for _ in 0..32 {
        quotient <<= 1;
        let carry = low_reg >> 31;
        high_reg = (high_reg << 1) | carry;
        low_reg <<= 1;
        if high_reg >= divisor {
            high_reg -= divisor;
            quotient |= 1;
        }
    }
    quotient
}

/// `sub_568840`: `q = sub_5687A0(low, high, divisor)`; `sub_5686B0(q,
/// divisor)` forms the 64-bit product, `sub_568AE0` negates it, and
/// `sub_568900(dividend, -product)` writes the two-dword dividend with the
/// low dword returned.  Therefore this is the low 32 bits of
/// `(high:low) - q*divisor`, i.e. the remainder, including the wrapped
/// 32-bit-quotient overflow case.
pub fn sub_568840_upgrade(low: u32, high: u32, divisor: u32) -> u32 {
    let quotient = div_u64_u32_step(low, high, divisor);
    let product = (quotient as u64).wrapping_mul(divisor as u64);
    let dividend = ((high as u64) << 32) | low as u64;
    dividend.wrapping_sub(product) as u32
}

/// `sub_5688A0`: the signed variant calls `sub_5687E0` (sign of the 64-bit
/// dividend XOR sign of the divisor, magnitude quotient), multiplies the
/// quotient by the signed divisor through `sub_568740`, negates it, adds the
/// original dividend and returns the low dword of the signed remainder.
pub fn sub_5688a0_upgrade(low: u32, high: u32, divisor: i32) -> u32 {
    let dividend = ((high as u64) << 32) | low as u64;
    let dividend_negative = (high as i32) < 0;
    let quotient_negative = dividend_negative ^ (divisor < 0);
    let magnitude = if dividend_negative {
        dividend.wrapping_neg()
    } else {
        dividend
    };
    let division = sub_5687a0_step(
        magnitude as u32,
        (magnitude >> 32) as u32,
        divisor.unsigned_abs(),
    );
    let quotient = if quotient_negative {
        (division as i32).wrapping_neg()
    } else {
        division as i32
    };
    let product = (quotient as i64).wrapping_mul(divisor as i64) as u64;
    dividend.wrapping_sub(product) as u32
}

fn sub_5687a0_step(low: u32, high: u32, divisor: u32) -> u32 {
    div_u64_u32_step(low, high, divisor)
}

// ---------------------------------------------------------------------------
// 0x0057CCA0 - bit-7 chunk expansion and relative header rewrite
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub57cca0Result {
    Unchanged {
        returned: u32,
    },
    Expanded {
        returned: u32,
        header: [u32; 4],
        allocated_size: u32,
        expanded_dst: u32,
    },
}

/// `sub_57CCA0`: when bit 7 of the first dword is clear it returns the same
/// pointer.  Otherwise `expanded_size = sub_56DD30(header+0x10)`,
/// `sub_545990("unshp", expanded_size + 16, 0)` allocates, the 16-byte header
/// is copied, `sub_56DC70(header+0x10, new+0x10)` expands the payload, and
/// bit 7 of the new first dword is cleared.  When the old `first >> 8` is
/// non-zero the new dword becomes `(old & 0xFF) | (((old >> 8) + old_address
/// - new_address) & 0xFFFFFF) << 8`; the new pointer is returned.
pub fn sub_57cca0_upgrade(
    header: [u32; 4],
    original_address: u32,
    expanded_size: u32,
    mut alloc: impl FnMut(u32) -> u32,
    mut expand_payload: impl FnMut(u32),
) -> Sub57cca0Result {
    if header[0] & 0x80 == 0 {
        return Sub57cca0Result::Unchanged {
            returned: original_address,
        };
    }
    let allocated_size = expanded_size.wrapping_add(16);
    let new_pointer = alloc(allocated_size);
    let mut new_first = header[0] & 0xffff_ff7f;
    let upper = header[0] >> 8;
    if upper != 0 {
        let relocated = upper
            .wrapping_add(original_address)
            .wrapping_sub(new_pointer)
            & 0x00ff_ffff;
        new_first = (new_first & 0xff) | (relocated << 8);
    }
    let expanded_dst = new_pointer.wrapping_add(16);
    expand_payload(expanded_dst);
    Sub57cca0Result::Expanded {
        returned: new_pointer,
        header: [new_first, header[1], header[2], header[3]],
        allocated_size,
        expanded_dst,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn retail_align_upgrade31_sub_4e13d0_slot_patching_and_selector() {
        let base = [0xAAAA_u32; 19];
        let globals = Sub4eBindingGlobals {
            mode_present: true,
            flags_lo: 0x3f,
            flags_hi: 0,
        };
        let mut seen: Option<(u32, [u32; 19], u32)> = None;
        let outcome = sub_4e13d0_upgrade(0x55, 2, base, &globals, |a1, packet, selector| {
            seen = Some((a1, *packet, selector));
            777
        });
        assert_eq!(outcome.result, 777);
        assert_eq!(outcome.selector, 1);
        assert_eq!(outcome.packet[0], 0x2080_ff01);
        assert_eq!(outcome.packet[1], 0x207f_0001);
        assert_eq!(outcome.packet[2], 0x2000_0002);
        assert_eq!(outcome.packet[3], 0x2000_0102);
        assert_eq!(outcome.packet[10], 0x2000_0202);
        assert_eq!(outcome.packet[12], 0x2000_0302);
        assert_eq!(outcome.packet[8], 0x2000_0402);
        assert_eq!(outcome.packet[4], 0x2000_0502);
        assert_eq!(outcome.packet[5], 0xAAAA);
        let call = seen.unwrap();
        assert_eq!(call.0, 0x55);
        assert_eq!(call.1, outcome.packet);
        assert_eq!(call.2, 1);

        let no_flags = Sub4eBindingGlobals::default();
        let outcome = sub_4e13d0_upgrade(1, 0, base, &no_flags, |_, _, selector| {
            assert_eq!(selector, 0);
            9
        });
        assert_eq!(outcome.packet, base);
        assert_eq!(outcome.selector, 0);
        assert_eq!(outcome.result, 9);
    }

    #[test]
    fn retail_align_upgrade31_sub_4e1510_mode_and_hi_flags() {
        let base = [0u32; 19];
        let globals = Sub4eBindingGlobals {
            mode_present: true,
            flags_lo: 0xff,
            flags_hi: 3,
        };
        let outcome = sub_4e1510_upgrade(0, 1, base, &globals, |_, _, _| 5);
        assert_eq!(outcome.packet[0], 0x1080_ff01);
        assert_eq!(outcome.packet[1], 0x107f_0001);
        assert_eq!(outcome.packet[2], 0x117f_0001);
        assert_eq!(outcome.packet[3], 0x1180_ff01);
        assert_eq!(outcome.packet[4], 0x1000_0002);
        assert_eq!(outcome.packet[7], 0x1000_0102);
        assert_eq!(outcome.packet[5], 0x1000_0202);
        assert_eq!(outcome.packet[6], 0x1000_0302);
        assert_eq!(outcome.packet[8], 0x1000_0402);
        assert_eq!(outcome.packet[10], 0x1000_0702);
        assert_eq!(outcome.packet[11], 0x1000_0802);
        assert_eq!(outcome.packet[12], 0x1000_0902);
        assert_eq!(outcome.result, 5);
        assert_eq!(outcome.selector, 1);

        let only_four = Sub4eBindingGlobals {
            mode_present: false,
            flags_lo: 4,
            flags_hi: 0,
        };
        let outcome = sub_4e1510_upgrade(0, 0, base, &only_four, |_, _, _| 0);
        assert_eq!(outcome.packet, base);
        assert_eq!(outcome.selector, 0);
    }

    #[test]
    fn retail_align_upgrade31_sub_4e16d0_bits_0x20_to_0x80() {
        let base = [0u32; 19];
        let globals = Sub4eBindingGlobals {
            mode_present: false,
            flags_lo: 0xf0,
            flags_hi: 0,
        };
        let outcome = sub_4e16d0_upgrade(0, 2, base, &globals, |_, _, _| 11);
        assert_eq!(outcome.packet[8], 0x2000_0402);
        assert_eq!(outcome.packet[10], 0x2000_0502);
        assert_eq!(outcome.packet[11], 0x2000_0602);
        assert_eq!(outcome.packet[12], 0x2000_0702);
        assert_eq!(outcome.packet[0], 0);
        assert_eq!(outcome.result, 11);
        assert_eq!(outcome.selector, 1);

        let cleared = Sub4eBindingGlobals {
            mode_present: false,
            flags_lo: 0x0c,
            flags_hi: 0,
        };
        let outcome = sub_4e16d0_upgrade(0, 0, base, &cleared, |_, _, _| 0);
        assert_eq!(outcome.packet[5], 0x202);
        assert_eq!(outcome.packet[6], 0x302);
        assert_eq!(outcome.packet[4], 0);
        assert_eq!(outcome.packet[7], 0);
    }

    #[test]
    fn retail_align_upgrade31_sub_4ee550_alpha_scale_and_pack() {
        let mut seen: Option<[u32; 4]> = None;
        let packed = sub_4ee550_upgrade(0x8001, [10, 20, 4, 0xff], |entry| {
            seen = Some(entry);
            [8, 16, 24]
        });
        assert_eq!(seen, Some([10, 20, 32, 255]));
        assert_eq!(packed, 0x8443);

        let mut third = 0u32;
        let _ = sub_4ee550_upgrade(0x801f, [0, 0, 2, 254], |entry| {
            third = entry[2];
            [0, 0, 0]
        });
        assert_eq!(third, 255);

        let mut scaled = 0u32;
        let _ = sub_4ee550_upgrade(0x8001, [0, 0, 2, 0x80], |entry| {
            scaled = entry[2];
            [0, 0, 0]
        });
        assert_eq!(scaled, 0);

        assert_eq!(
            sub_4ee550_upgrade(0x7fff, [1, 2, 3, 4], |_| panic!("gated")),
            0
        );
    }

    #[test]
    fn retail_align_upgrade31_sub_4f5fd0_gate_negate_submit() {
        let delta = [0.0f32, 0.5];
        let mut submitted: Option<Sub4f5fd0Submit> = None;
        let mut after_calls = 0;
        let outcome = sub_4f5fd0_upgrade(
            1,
            false,
            &delta,
            [1.0, -2.0, 0.0],
            5.0,
            1.0,
            [10.0, 20.0, 30.0],
            0x1234,
            8.0,
            |index| {
                assert_eq!(index, 1);
                true
            },
            |submission| submitted = Some(submission),
            || after_calls += 1,
        );
        let submission = outcome.expect("submitted");
        assert_eq!(submission, submitted.unwrap());
        assert_eq!(submission.negated[0].to_bits(), (-1.0f32).to_bits());
        assert_eq!(submission.negated[1].to_bits(), 2.0f32.to_bits());
        assert_eq!(submission.negated[2].to_bits(), (-0.0f32).to_bits());
        assert_eq!(submission.lowered, [10.0, 20.5, 30.0]);
        assert_eq!(submission.a3, 0x1234);
        assert_eq!(submission.a5, 0.0);
        assert_eq!(submission.a6, 8.0);
        assert_eq!(after_calls, 1);

        assert!(sub_4f5fd0_upgrade(
            1,
            true,
            &delta,
            [1.0, 2.0, 3.0],
            5.0,
            1.0,
            [0.0; 3],
            0,
            1.0,
            |_| panic!("blocked"),
            |_| panic!("submitted"),
            || panic!("after"),
        )
        .is_none());
        assert!(sub_4f5fd0_upgrade(
            1,
            false,
            &delta,
            [1.0, 2.0, 3.0],
            5.0,
            1.0,
            [0.0; 3],
            0,
            1.0,
            |_| false,
            |_| panic!("submitted"),
            || panic!("after"),
        )
        .is_none());
        assert!(sub_4f5fd0_upgrade(
            1,
            false,
            &delta,
            [1.0, 2.0, 3.0],
            5.0,
            4.5,
            [0.0; 3],
            0,
            1.0,
            |_| true,
            |_| panic!("threshold"),
            || panic!("after"),
        )
        .is_none());
    }

    #[test]
    fn retail_align_upgrade31_sub_4f63d0_transform_and_dot() {
        let mut table = [[0.0f32; 21]; 2];
        table[1][0] = 1.0;
        table[1][1] = 2.0;
        table[1][2] = 3.0;
        table[1][9] = 2.0;
        let input = Sub4f63d0Input {
            enabled: true,
            vec_b0: [1.0, 2.0, 3.0],
            pos: [4.0, 6.0, 8.0],
            arg80: 0x55,
            index62: 1,
        };
        let mut transform_args: Option<([f32; 3], i32, u32)> = None;
        let mut after_calls = 0;
        let outcome = sub_4f63d0_upgrade(
            &input,
            7,
            &table,
            |vector, a2, arg| {
                transform_args = Some((*vector, a2, arg));
                vector[0] += 10.0;
                vector[1] += 10.0;
                vector[2] += 10.0;
            },
            || after_calls += 1,
        );
        assert!(outcome.updated);
        assert_eq!(outcome.vec, [11.0, 12.0, 13.0]);
        assert_eq!(outcome.distance, 24.0);
        assert_eq!(transform_args, Some(([1.0, 2.0, 3.0], 7, 0x55)));
        assert_eq!(after_calls, 1);

        let disabled = Sub4f63d0Input {
            enabled: false,
            ..input
        };
        let outcome = sub_4f63d0_upgrade(
            &disabled,
            7,
            &table,
            |_, _, _| panic!("disabled"),
            || panic!("disabled"),
        );
        assert!(!outcome.updated);
        assert_eq!(outcome.vec, [1.0, 2.0, 3.0]);
        assert_eq!(outcome.distance, 0.0);
    }

    #[test]
    fn retail_align_upgrade31_sub_512f40_dump_order_and_payload_gate() {
        let records = [
            Sub512f40Record {
                payload: Some(vec![1, 2, 3, 4]),
                payload_len: 4,
                block80: [0x80; 80],
                block40: [0x40; 40],
            },
            Sub512f40Record {
                payload: Some(vec![]),
                payload_len: 0,
                block80: [0x11; 80],
                block40: [0x22; 40],
            },
        ];
        let mut seek_arg = None;
        let mut writes: Vec<Vec<u8>> = Vec::new();
        let mut free_calls = 0;
        let returned = sub_512f40_upgrade(
            7,
            0x40,
            2,
            |i| records[i as usize].clone(),
            |file, offset, whence| seek_arg = Some((file, offset, whence)),
            |bytes| writes.push(bytes.to_vec()),
            || free_calls += 1,
        );
        assert_eq!(returned, 2);
        assert_eq!(seek_arg, Some((7, 0x40, 0)));
        assert_eq!(writes.len(), 7);
        assert_eq!(writes[0], 4i32.to_le_bytes());
        assert_eq!(writes[1], vec![0x80; 80]);
        assert_eq!(writes[2], vec![0x40; 40]);
        assert_eq!(writes[3], vec![1, 2, 3, 4]);
        assert_eq!(writes[4], 0i32.to_le_bytes());
        assert_eq!(writes[5], vec![0x11; 80]);
        assert_eq!(writes[6], vec![0x22; 40]);
        assert_eq!(free_calls, 1);

        let returned = sub_512f40_upgrade(
            0,
            0,
            5,
            |_| panic!("no file"),
            |_, _, _| panic!("seek"),
            |_| panic!("write"),
            || panic!("free"),
        );
        assert_eq!(returned, 0);
    }

    #[test]
    fn retail_align_upgrade31_sub_51a390_aspect_code_flag_scan() {
        let mut entries = vec![Sub51a390Entry::default(); 8];
        entries[1] = Sub51a390Entry {
            width: 20,
            height: 15,
            code: 15,
            flags: 1,
            field20: 8,
            field24: 8,
            ..Default::default()
        };
        entries[2] = Sub51a390Entry {
            width: 20,
            height: 15,
            code: 16,
            flags: 1,
            field20: 8,
            field24: 7,
            ..Default::default()
        };
        entries[3] = Sub51a390Entry {
            width: 20,
            height: 15,
            code: 32,
            flags: 1,
            field20: 8,
            field24: 8,
            ..Default::default()
        };
        entries[4] = Sub51a390Entry {
            width: 16,
            height: 12,
            code: 15,
            flags: 3,
            field20: 8,
            field24: 8,
            ..Default::default()
        };
        entries[5] = Sub51a390Entry {
            width: 16,
            height: 12,
            code: 15,
            flags: 0,
            field20: 8,
            field24: 8,
            ..Default::default()
        };
        entries[6] = Sub51a390Entry {
            width: 16,
            height: 12,
            code: 15,
            flags: 1,
            field20: 7,
            field24: 8,
            ..Default::default()
        };
        entries[7] = Sub51a390Entry {
            width: 16,
            height: 13,
            code: 15,
            flags: 1,
            field20: 8,
            field24: 8,
            ..Default::default()
        };
        let mut hits = Vec::new();
        let returned = sub_51a390_upgrade(false, &entries, 7, 6, 8000, |i, w, h, code, flag| {
            hits.push((i, w, h, code, flag));
        });
        assert_eq!(returned, 8);
        assert_eq!(
            hits,
            vec![
                (1, 20, 15, 15, true),
                (2, 20, 15, 16, false),
                (3, 20, 15, 32, true)
            ]
        );

        let mut hits = Vec::new();
        let returned = sub_51a390_upgrade(true, &entries, 7, 6, 8000, |i, w, h, code, flag| {
            hits.push((i, w, h, code, flag));
        });
        assert_eq!(returned, 8);
        assert_eq!(hits, vec![(1, 20, 15, 15, true), (2, 20, 15, 16, false)]);
    }

    #[test]
    fn retail_align_upgrade31_sub_527bc0_normalize_and_spawn() {
        let mut objects = [
            Sub527bc0Object {
                first_dword: 0x10,
                byte122: 9,
            },
            Sub527bc0Object {
                first_dword: 0x21,
                byte122: 9,
            },
        ];
        let randoms = [0.0f64, 0.5];
        let mut random_index = 0;
        let mut random = || {
            let value = randoms[random_index];
            random_index += 1;
            value
        };
        let mut spawn_calls = Vec::new();
        let mut spawn = |source, offset, scale, normalized, prefix, direction| {
            spawn_calls.push((source, offset, scale, normalized, prefix, direction));
            Some(spawn_calls.len() - 1)
        };
        let outcome = sub_527bc0_upgrade(
            [3.0, 4.0, 0.0],
            2,
            77,
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            &mut random,
            &mut spawn,
            &mut objects,
        );
        assert!(outcome.scanned);
        assert_eq!(outcome.value, 2);
        assert_eq!(objects[0].first_dword, 8);
        assert_eq!(objects[0].byte122, 0);
        assert_eq!(objects[1].first_dword, 0x10);
        assert_eq!(objects[1].byte122, 0);
        assert_eq!(spawn_calls.len(), 2);
        assert_eq!(spawn_calls[0].0, 77);
        assert_eq!(spawn_calls[0].1, [1.0, 2.0, 3.0]);
        assert_eq!(spawn_calls[0].2, 0.25);
        assert!(approx(spawn_calls[0].3[0], 0.6));
        assert!(approx(spawn_calls[0].3[1], 0.8));
        assert!(approx(spawn_calls[0].3[2], 0.0));
        assert_eq!(spawn_calls[0].4, [4.0, 5.0, 6.0]);
        assert_eq!(spawn_calls[0].5, [3.0, 4.0, 0.0]);
        assert_eq!(spawn_calls[1].2, 0.625);

        let outcome = sub_527bc0_upgrade(
            [0.0, -0.0, 0.0],
            2,
            77,
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            || panic!("zero direction"),
            |_, _, _, _, _, _| panic!("zero direction"),
            &mut objects,
        );
        assert!(!outcome.scanned);
        assert_eq!(outcome.value, 0);
    }

    #[test]
    fn retail_align_upgrade31_sub_52db50_register_stream_states() {
        let mut stream = Sub52db50Stream {
            state_28: 0,
            flag_38: true,
            value_30: 0xAA,
            value_2c: 0xBB,
        };
        let mut locked = Vec::new();
        let mut registered = Vec::new();
        let mut errors = 0;
        let outcome = sub_52db50_upgrade(
            Some((0x900, 0x901)),
            Some(0x800),
            0x1234,
            "test",
            0x11,
            0x22,
            &mut stream,
            |_| errors += 1,
            |entering| locked.push(entering),
            |v9, entry| registered.push((v9, entry)),
        );
        assert_eq!(outcome.returned, 0x1234);
        assert!(outcome.entry_written);
        assert_eq!(outcome.field_10, 0);
        assert_eq!(outcome.stored_name, "test");
        assert_eq!(outcome.field_11c, 0x22);
        assert_eq!(outcome.field_120, 0x11);
        assert!(outcome.registered);
        assert_eq!(outcome.old_state_28, 0);
        assert_eq!(outcome.worker, Some((0x900, 0xAA)));
        assert_eq!(stream.state_28, 1);
        assert_eq!(locked, vec![true, false]);
        assert_eq!(registered, vec![(0x900, 0x800)]);
        assert_eq!(errors, 0);

        let outcome = sub_52db50_upgrade(
            Some((0x900, 0x901)),
            Some(0x800),
            0x1234,
            "test",
            0x11,
            0x22,
            &mut stream,
            |_| panic!("no error"),
            |_| {},
            |_, _| {},
        );
        assert_eq!(outcome.old_state_28, 1);
        assert_eq!(outcome.worker, None);
        assert_eq!(stream.state_28, 1);

        let mut other_stream = Sub52db50Stream {
            state_28: 0,
            flag_38: false,
            value_30: 0xAA,
            value_2c: 0xBB,
        };
        let outcome = sub_52db50_upgrade(
            Some((0x900, 0x901)),
            Some(0x800),
            1,
            "t",
            0,
            0,
            &mut other_stream,
            |_| panic!("no error"),
            |_| {},
            |_, _| {},
        );
        assert_eq!(outcome.worker, Some((0x900, 0xBB)));

        let mut error_message = None;
        let outcome = sub_52db50_upgrade(
            None,
            Some(0x800),
            1,
            "t",
            0,
            0,
            &mut stream,
            |message| error_message = Some(message.to_string()),
            |_| panic!("no lock"),
            |_, _| panic!("no register"),
        );
        assert_eq!(outcome.returned, 0);
        assert_eq!(
            error_message.as_deref(),
            Some("STREAM_queuefile - invalid stream handle")
        );

        let outcome = sub_52db50_upgrade(
            Some((0x900, 0x901)),
            None,
            1,
            "t",
            0,
            0,
            &mut stream,
            |_| panic!("no error"),
            |_| panic!("no lock"),
            |_, _| panic!("no register"),
        );
        assert_eq!(outcome.returned, 0);
        assert!(!outcome.entry_written);
    }

    #[test]
    fn retail_align_upgrade31_sub_534f80_dispatch_states() {
        let mut target = Sub534f80Target::default();
        let mut a3 = 0;
        let mut global = 0x777u32;
        let mut source = Sub534f80Source {
            first_dword: u32::from(b'x'),
            word4: 0x1111,
            word6: 0x2222,
        };
        let x_calls = std::cell::Cell::new(0u32);
        let parse_states = std::cell::RefCell::new(Vec::new());
        let mut cluth_calls = 0;
        let bad = std::cell::RefCell::new(Vec::new());
        let mut on_x = || x_calls.set(x_calls.get() + 1);
        let mut cluth = || {
            cluth_calls += 1;
            0x5000
        };
        let mut report = |msg: &str| bad.borrow_mut().push(msg.to_string());
        let mut parse = |_: &mut Sub534f80Target, _: &Sub534f80Source, state: i32| {
            parse_states.borrow_mut().push(state);
        };
        let returned = sub_534f80_upgrade(
            &mut target,
            &mut source,
            &mut a3,
            &mut global,
            &mut cluth,
            &mut report,
            &mut on_x,
            &mut parse,
        );
        assert_eq!(returned, 0);
        assert_eq!(a3, 3);
        assert_eq!(global, 0x777);
        assert_eq!(target.word4, 0x1111);
        assert_eq!(target.word6, 0x2222);
        assert_eq!(x_calls.get(), 1);
        assert_eq!(*parse_states.borrow(), vec![3]);
        assert_eq!(cluth_calls, 0);
        assert!(bad.borrow().is_empty());

        source.first_dword = u32::from(b'{');
        a3 = 0;
        let mut cluth = || 0x5000;
        let mut parse = |_: &mut Sub534f80Target, _: &Sub534f80Source, state: i32| {
            parse_states.borrow_mut().push(state);
        };
        let _ = sub_534f80_upgrade(
            &mut target,
            &mut source,
            &mut a3,
            &mut global,
            &mut cluth,
            &mut report,
            &mut on_x,
            &mut parse,
        );
        assert_eq!(a3, 3);
        assert_eq!(global, 0x777);

        source.first_dword = u32::from(b'{');
        a3 = 0;
        let mut cluth = || 0;
        let mut parse = |_: &mut Sub534f80Target, _: &Sub534f80Source, state: i32| {
            parse_states.borrow_mut().push(state);
        };
        let _ = sub_534f80_upgrade(
            &mut target,
            &mut source,
            &mut a3,
            &mut global,
            &mut cluth,
            &mut report,
            &mut on_x,
            &mut parse,
        );
        assert_eq!(a3, 3);
        assert_eq!(*bad.borrow(), vec!["BAD CLUT".to_string()]);
        assert_eq!(cluth_calls, 0);

        source.first_dword = u32::from(b'}');
        a3 = 0;
        let mut parse = |_: &mut Sub534f80Target, _: &Sub534f80Source, state: i32| {
            parse_states.borrow_mut().push(state);
        };
        let _ = sub_534f80_upgrade(
            &mut target,
            &mut source,
            &mut a3,
            &mut global,
            &mut cluth,
            &mut report,
            &mut on_x,
            &mut parse,
        );
        assert_eq!(a3, 7);

        source.first_dword = u32::from(b'~');
        a3 = 0;
        let mut parse = |_: &mut Sub534f80Target, _: &Sub534f80Source, state: i32| {
            parse_states.borrow_mut().push(state);
        };
        let _ = sub_534f80_upgrade(
            &mut target,
            &mut source,
            &mut a3,
            &mut global,
            &mut cluth,
            &mut report,
            &mut on_x,
            &mut parse,
        );
        assert_eq!(a3, 3);

        source.first_dword = u32::from(b'z');
        a3 = 0;
        let mut parse =
            |_: &mut Sub534f80Target, _: &Sub534f80Source, _: i32| panic!("invalid dispatch");
        let returned = sub_534f80_upgrade(
            &mut target,
            &mut source,
            &mut a3,
            &mut global,
            &mut cluth,
            &mut report,
            &mut on_x,
            &mut parse,
        );
        assert_eq!(returned, -1);

        a3 = 5;
        let mut parse_states_pre = Vec::new();
        let mut parse = |_: &mut Sub534f80Target, _: &Sub534f80Source, state: i32| {
            parse_states_pre.push(state);
        };
        let returned = sub_534f80_upgrade(
            &mut target,
            &mut source,
            &mut a3,
            &mut global,
            &mut cluth,
            &mut report,
            &mut on_x,
            &mut parse,
        );
        assert_eq!(returned, 0);
        assert_eq!(parse_states_pre, vec![5]);
    }

    #[test]
    fn retail_align_upgrade31_sub_5399b0_offsets() {
        let out = sub_5399b0_upgrade(
            [1.0, 2.0, 3.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [3.0, 4.0, 0.0],
            2.0,
        );
        assert!(approx(out[0], -0.6));
        assert!(approx(out[1], 3.2));
        assert!(approx(out[2], 3.0));
        assert!(approx(out[3], 2.6));
        assert!(approx(out[4], 0.8));
        assert!(approx(out[5], 3.0));

        let out = sub_5399b0_upgrade(
            [1.0, 2.0, 3.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [3.0, 4.0, 0.0],
            0.0,
        );
        assert_eq!(out, [1.0, 2.0, 3.0, 1.0, 2.0, 3.0]);
    }

    #[test]
    fn retail_align_upgrade31_sub_53b540_modes_and_callbacks() {
        let mut table = vec![0i32; 144];
        table[75] = 42;
        let mode_two_equal = sub_53b540_upgrade(
            3,
            1,
            &table,
            2,
            42,
            0,
            |_| panic!("compare not used"),
            |_, _| panic!("dispatch not used"),
            |_| panic!("fallback not used"),
        );
        assert_eq!(mode_two_equal, 42);

        let mut dispatch_calls = Vec::new();
        let mut next = 0;
        let mode_two_changed = sub_53b540_upgrade(
            3,
            1,
            &table,
            2,
            41,
            0,
            |_| panic!("compare not used"),
            |target, value| {
                dispatch_calls.push((target, value));
                next += 100;
                next
            },
            |_| panic!("fallback not used"),
        );
        assert_eq!(mode_two_changed, 300);
        assert_eq!(
            dispatch_calls,
            vec![(0x008a_f090, 42), (0x008a_f1b0, 42), (0x008a_f2d0, 42)]
        );

        let mode_one_equal = sub_53b540_upgrade(
            3,
            1,
            &table,
            1,
            0,
            0x1234,
            |source| {
                assert_eq!(source, 0x1234);
                0xAAAA_002Au32 as i32
            },
            |_, _| panic!("dispatch not used"),
            |_| panic!("fallback not used"),
        );
        assert_eq!(mode_one_equal, 42);

        let mut dispatch_once = Vec::new();
        let mode_one_changed = sub_53b540_upgrade(
            3,
            1,
            &table,
            1,
            0,
            0x1234,
            |_| 41,
            |target, value| {
                dispatch_once.push((target, value));
                5
            },
            |value| {
                assert_eq!(value, 42);
                9
            },
        );
        assert_eq!(mode_one_changed, 9);
        assert_eq!(dispatch_once, vec![(0x008a_f090, 42)]);
    }

    #[test]
    fn retail_align_upgrade31_sub_53e370_tile_loops_and_index() {
        let mut steps = Vec::new();
        let mut hook = |step: Sub53e370Step| -> u32 {
            steps.push(step);
            match step {
                Sub53e370Step::AllocTemp { .. } => 0x1111,
                Sub53e370Step::AllocCanvas { .. } => 0x2222,
                Sub53e370Step::FinishCanvas { .. } => 7,
                _ => 0,
            }
        };
        let returned = sub_53e370_upgrade(1, 2, 2, 3, 0x3333, [10, 20, 30, 40], &mut hook);
        assert_eq!(returned, 7);
        assert_eq!(steps.len(), 116);
        assert_eq!(
            steps[0],
            Sub53e370Step::AllocTemp {
                size: 0x40000,
                arg: 2,
                align: 0x10
            }
        );
        assert_eq!(
            steps[1],
            Sub53e370Step::AllocCanvas {
                eax: 288,
                edx: 182,
                ecx: 16,
                ebx: 16
            }
        );
        assert_eq!(steps[2], Sub53e370Step::CanvasBegin { canvas: 0x2222 });
        assert_eq!(
            steps[3],
            Sub53e370Step::SetupRect {
                eax: 0,
                edx: 0,
                ecx: 20,
                ebx: 10,
                a5: 30,
                a6: 40
            }
        );
        assert_eq!(steps[4], Sub53e370Step::CanvasEnd);
        assert_eq!(
            steps[5],
            Sub53e370Step::FillSurface {
                surface: 0x3333,
                mode: 0
            }
        );
        assert_eq!(
            steps[6],
            Sub53e370Step::PaintTile {
                dst: 0x3333,
                src: 0x1111,
                width: 30,
                height: 32,
                x: 0,
                y: 0
            }
        );
        assert_eq!(
            steps[7],
            Sub53e370Step::Draw {
                index: 75,
                src: 0x1111,
                zero: 0
            }
        );
        let draws: Vec<u32> = steps
            .iter()
            .filter_map(|step| match step {
                Sub53e370Step::Draw { index, .. } => Some(*index),
                _ => None,
            })
            .collect();
        assert_eq!(draws.len(), 54);
        assert_eq!(draws[0], 75);
        assert_eq!(draws[1], 76);
        assert_eq!(draws[8], 83);
        assert_eq!(draws[9], 87);
        assert_eq!(*draws.last().unwrap(), 143);
        assert_eq!(
            steps[steps.len() - 2],
            Sub53e370Step::FreeTemp { ptr: 0x1111 }
        );
        assert_eq!(
            steps[steps.len() - 1],
            Sub53e370Step::FinishCanvas { canvas: 0x2222 }
        );

        let mut steps = Vec::new();
        let mut hook = |step: Sub53e370Step| -> u32 {
            steps.push(step);
            match step {
                Sub53e370Step::FinishCanvas { .. } => 3,
                _ => 0,
            }
        };
        let returned = sub_53e370_upgrade(0, 0, 1, 1, 0x10, [0; 4], &mut hook);
        assert_eq!(returned, 3);
        assert!(!steps
            .iter()
            .any(|step| matches!(step, Sub53e370Step::FreeTemp { .. })));
    }

    #[test]
    fn retail_align_upgrade31_sub_540ac0_alloc_free_sequence() {
        let pointers = [0x1000u32, 0x2000, 0, 0x3000, 0x4000];
        let mut allocate_index = 0;
        let mut allocations = Vec::new();
        let mut controls = Vec::new();
        let outcome = sub_540ac0_upgrade(
            |size, ordinal| {
                allocations.push((size, ordinal));
                let pointer = pointers[allocate_index];
                allocate_index += 1;
                pointer
            },
            |control| controls.push(control),
        );
        assert_eq!(outcome.returned, 1);
        assert_eq!(outcome.menu, 0x1000);
        assert_eq!(outcome.buffers, [0x2000, 0, 0x3000, 0x4000]);
        assert_eq!(outcome.freed, vec![0x2000, 0x3000, 0x4000, 0x1000]);
        assert_eq!(
            allocations,
            vec![(0x70, 0), (5, 1), (5, 2), (0x104, 3), (0x104, 4)]
        );
        assert_eq!(
            controls,
            vec![
                Sub540ac0Control::SetFlag(1),
                Sub540ac0Control::Fill {
                    menu: 0x1000,
                    kind: 6
                },
                Sub540ac0Control::Enter {
                    menu: 0x1000,
                    arg: 1
                }
            ]
        );
    }

    #[test]
    fn retail_align_upgrade31_sub_541270_gate_and_kind4() {
        let returned = sub_541270_upgrade(8, true, |_, _| panic!("gated"), |_| panic!("gated"));
        assert_eq!(returned.returned, 1);
        assert!(returned.freed.is_empty());

        let returned = sub_541270_upgrade(9, false, |_, _| panic!("gated"), |_| panic!("gated"));
        assert_eq!(returned.returned, 1);
        assert!(returned.freed.is_empty());

        let pointers = [1u32, 2, 3, 4, 5];
        let mut allocate_index = 0;
        let mut controls = Vec::new();
        let outcome = sub_541270_upgrade(
            9,
            true,
            |_, _| {
                let pointer = pointers[allocate_index];
                allocate_index += 1;
                pointer
            },
            |control| controls.push(control),
        );
        assert_eq!(outcome.returned, 1);
        assert_eq!(outcome.menu, 1);
        assert_eq!(outcome.buffers, [2, 3, 4, 5]);
        assert_eq!(outcome.freed, vec![2, 3, 4, 5, 1]);
        assert_eq!(
            controls,
            vec![
                Sub540ac0Control::SetFlag(1),
                Sub540ac0Control::Fill { menu: 1, kind: 4 },
                Sub540ac0Control::Enter { menu: 1, arg: 1 }
            ]
        );
    }

    #[test]
    fn retail_align_upgrade31_sub_542af0_positions_and_clear() {
        let values = [0.5f64, 0.25, 0.75, 1.0, 0.0, 0.5];
        let mut random_index = 0;
        let mut random = || {
            let value = values[random_index];
            random_index += 1;
            value
        };
        let outcome = sub_542af0_upgrade(
            2,
            [1.0, 2.0, 3.0],
            true,
            |_| false,
            &mut random,
            2,
            3,
            2.0,
            1.0,
            4.0,
            8.0,
        );
        assert_eq!(outcome.result, 3);
        assert_eq!(outcome.tint_indices, vec![19200, 19212]);
        assert_eq!(outcome.cleared, vec![200, 205, 210]);
        assert_eq!(outcome.positions.len(), 2);
        assert_eq!(outcome.positions[0].0, 4800);
        assert_eq!(outcome.positions[1].0, 4803);
        assert!(approx(outcome.positions[0].1[0], 0.0));
        assert!(approx(outcome.positions[0].1[1], 11.0));
        assert!(approx(outcome.positions[0].1[2], 2.5));
        assert!(approx(outcome.positions[1].1[0], 1.0));
        assert!(approx(outcome.positions[1].1[1], 10.0));
        assert!(approx(outcome.positions[1].1[2], 2.0));

        let outcome = sub_542af0_upgrade(
            2,
            [1.0, 2.0, 3.0],
            false,
            |_| panic!("disabled"),
            || panic!("disabled"),
            2,
            3,
            2.0,
            1.0,
            4.0,
            8.0,
        );
        assert_eq!(outcome.result, 2);
        assert!(outcome.tint_indices.is_empty());
        assert!(outcome.positions.is_empty());
        assert!(outcome.cleared.is_empty());

        let outcome = sub_542af0_upgrade(
            2,
            [1.0, 2.0, 3.0],
            true,
            |_| true,
            || panic!("special"),
            2,
            3,
            2.0,
            1.0,
            4.0,
            8.0,
        );
        assert_eq!(outcome.result, 3);
        assert!(outcome.tint_indices.is_empty());
        assert!(outcome.positions.is_empty());
        assert_eq!(outcome.cleared, vec![200, 205, 210]);
    }

    #[test]
    fn retail_align_upgrade31_sub_54a8b8_owner_sweep_and_clears() {
        let mut records = vec![[0u8; 100]; 4];
        for (index, owner) in [1i32, 2, 1, 3].into_iter().enumerate() {
            let value = (owner << 24).to_le_bytes();
            records[index][7..11].copy_from_slice(&value);
        }
        let mut slot_ptrs = vec![0u32; 12];
        slot_ptrs[3] = 0xDEAD;
        let mut slot_flag_bytes = vec![0u8; 16];
        slot_flag_bytes[12] = 9;
        let mut drops = Vec::new();
        let mut finishes = Vec::new();
        let returned = sub_54a8b8_upgrade(
            1,
            0,
            true,
            &mut records,
            &mut slot_ptrs,
            &mut slot_flag_bytes,
            0x1234,
            |_| false,
            |index| drops.push(index),
            |count, word6| finishes.push((count, word6)),
            |_, _| panic!("not the -1 path"),
        );
        assert_eq!(returned, 0);
        assert_eq!(drops, vec![0, 2]);
        assert_eq!(finishes, vec![(4, 0x1234)]);
        assert_eq!(slot_ptrs[3], 0);
        assert_eq!(slot_flag_bytes[12], 0);

        assert_eq!(
            sub_54a8b8_upgrade(
                1,
                0,
                false,
                &mut records,
                &mut slot_ptrs,
                &mut slot_flag_bytes,
                0,
                |_| panic!("gate"),
                |_| panic!("gate"),
                |_, _| panic!("gate"),
                |_, _| panic!("gate"),
            ),
            -10
        );
        assert_eq!(
            sub_54a8b8_upgrade(
                1,
                0,
                true,
                &mut records,
                &mut slot_ptrs,
                &mut slot_flag_bytes,
                0,
                |_| true,
                |_| panic!("foreign"),
                |_, _| panic!("foreign"),
                |_, _| panic!("foreign"),
            ),
            -8
        );
        let mut sweeps = Vec::new();
        let returned = sub_54a8b8_upgrade(
            -1,
            0,
            true,
            &mut records,
            &mut slot_ptrs,
            &mut slot_flag_bytes,
            0,
            |_| panic!("no foreign check"),
            |_| panic!("no records"),
            |_, _| panic!("no finish"),
            |slot, a2| sweeps.push((slot, a2)),
        );
        assert_eq!(returned, 0);
        assert_eq!(sweeps.len(), 64);
        assert_eq!(sweeps[0], (0, 0));
        assert_eq!(sweeps[63], (63, 0));
    }

    #[test]
    fn retail_align_upgrade31_sub_553880_temp_and_submit() {
        let source = vec![7u8; 64];
        let mut seen = None;
        let returned = sub_553880_upgrade(
            true,
            0x77,
            2,
            &source,
            65,
            0x99,
            |first, count, global, temp| {
                seen = Some((first, count, global, temp.map(|b| b.to_vec())));
                123
            },
        );
        assert_eq!(returned, 123);
        assert_eq!(seen, Some((0x77, 2, 0x99, Some(vec![7u8; 64]))));

        let mut seen = None;
        let returned = sub_553880_upgrade(
            true,
            0x77,
            2,
            &source,
            64,
            0x99,
            |first, count, global, temp| {
                seen = Some((first, count, global, temp.map(|b| b.len())));
                456
            },
        );
        assert_eq!(returned, 456);
        assert_eq!(seen, Some((0x77, 2, 0x99, None)));

        let returned = sub_553880_upgrade(false, 0, 0, &source, 0, 0, |_, _, _, _| {
            panic!("null object")
        });
        assert_eq!(returned, 0);
    }

    #[test]
    fn retail_align_upgrade31_sub_55b1e0_candidates_and_env() {
        let mut context_values = vec![0u32; 301];
        context_values[300] = 1;
        context_values[120] = 7;
        context_values[90] = 9;
        let candidates = [(300u32, 0u32), (100, 0), (120, 1), (90, 0)];
        let mut reject = |pointer: u32| pointer == 9;
        let mut gate = || true;
        let selected = sub_55b1e0_upgrade(
            200,
            &context_values,
            &candidates,
            &mut reject,
            &mut gate,
            None,
        );
        assert_eq!(selected, 120);
        let selected = sub_55b1e0_upgrade(
            200,
            &context_values,
            &candidates,
            &mut reject,
            &mut gate,
            Some("77"),
        );
        assert_eq!(selected, 77);

        let selected = sub_55b1e0_upgrade(
            200,
            &context_values,
            &candidates,
            &mut reject,
            &mut || false,
            None,
        );
        assert_eq!(selected, 0);

        let selected = sub_55b1e0_upgrade(
            100,
            &context_values,
            &[(120, 0), (90, 0)],
            |pointer| {
                assert_eq!(pointer, 9);
                true
            },
            || panic!("mask zero"),
            None,
        );
        assert_eq!(selected, 0);
    }

    #[test]
    fn retail_align_upgrade31_sub_55cfe0_slot_init_sequence_wrap() {
        let mut slot = Sub55cfe0Slot {
            initialized: 0,
            sequence: 0x00ff_ffff,
        };
        let mut init_calls = 0;
        let mut lock_calls = 0;
        let mut unlock_args = Vec::new();
        let result = sub_55cfe0_upgrade(
            0x1111,
            0x1234,
            0x1f,
            0x2222,
            &mut slot,
            0xAB,
            || Some(0x9000),
            |slot| {
                init_calls += 1;
                slot.initialized = 1;
            },
            || {
                lock_calls += 1;
                0x55
            },
            |lock_result| unlock_args.push(lock_result),
        );
        let (pointer, object) = result.expect("object");
        assert_eq!(pointer, 0x9000);
        assert_eq!(init_calls, 1);
        assert_eq!(lock_calls, 1);
        assert_eq!(unlock_args, vec![0x55]);
        assert_eq!(object.field8, 0x1111);
        assert_eq!(object.field4, 0x1fff_ffff);
        assert_eq!(object.byte_10, 0);
        assert_eq!(object.byte_11, 0x34);
        assert_eq!(object.byte_0c, 0xa0);
        assert_eq!(object.word_1c, 0x2222);
        assert!(object.zeroed_14_to_2c);
        assert_eq!(slot.initialized, 1);
        assert_eq!(slot.sequence, 1);

        let mut lock_calls = 0;
        let result = sub_55cfe0_upgrade(
            1,
            2,
            0x1f,
            4,
            &mut slot,
            0,
            || Some(1),
            |_| panic!("already initialised"),
            || {
                lock_calls += 1;
                0
            },
            |_| {},
        );
        let (_, object) = result.expect("object");
        assert_eq!(lock_calls, 1);
        assert_eq!(object.field4, 0x1f | (1 << 5));
        assert_eq!(slot.sequence, 2);

        let mut uninitialized = Sub55cfe0Slot::default();
        let mut lock_calls = 0;
        let result = sub_55cfe0_upgrade(
            1,
            2,
            8,
            4,
            &mut uninitialized,
            0,
            || Some(5),
            |_| {},
            || {
                lock_calls += 1;
                0
            },
            |_| panic!("no unlock"),
        );
        let (_, object) = result.expect("object");
        assert_eq!(lock_calls, 0);
        assert_eq!(object.field4, 8);
        assert_eq!(uninitialized.sequence, 1);

        assert!(sub_55cfe0_upgrade(
            1,
            2,
            3,
            4,
            &mut uninitialized,
            0,
            || None,
            |_| panic!("no init when acquire fails"),
            || panic!("no lock"),
            |_| panic!("no unlock"),
        )
        .is_none());
    }

    #[test]
    fn retail_align_upgrade31_sub_565598_axis_steps_and_callbacks() {
        let mut state = Sub565598State {
            x: 1,
            y: 1,
            target_x: 4,
            target_y: 2,
            step_x: 1,
            step_y: 1,
        };
        let mut steps = Vec::new();
        let mut hook = |step: Sub565598Step, slot: &mut u32| -> i32 {
            steps.push(step);
            match step {
                Sub565598Step::BeforeAdvance { .. } => 7,
                Sub565598Step::Advance { .. } => 1,
                Sub565598Step::ReadSlot { .. } => {
                    *slot = 0xBB;
                    0
                }
                _ => 0,
            }
        };
        let returned = sub_565598_upgrade(&mut state, 10, 2, 0x100, 0x200, 0xAA, true, &mut hook);
        assert_eq!(returned, 3);
        assert_eq!(steps.len(), 18);
        assert_eq!(state.x, 4);
        assert_eq!(state.y, 2);
        assert_eq!(
            steps[0],
            Sub565598Step::Position {
                offset: 0xd90,
                x: 2,
                y: 2
            }
        );
        assert_eq!(
            steps[2],
            Sub565598Step::Advance {
                state_offset: 0xc,
                previous: 7,
                limit: 0x110
            }
        );
        assert_eq!(
            steps[4],
            Sub565598Step::Commit {
                offset: 0xd90,
                one: 1,
                slot_value: 0xBB,
                destination: 0x200
            }
        );
        assert_eq!(
            steps[5],
            Sub565598Step::Tick {
                one: 1,
                index: 0,
                slot_value: 0xBB
            }
        );
        assert_eq!(
            steps[10],
            Sub565598Step::Commit {
                offset: 0xd90,
                one: 1,
                slot_value: 0xBB,
                destination: 0x210
            }
        );
        assert_eq!(
            steps[16],
            Sub565598Step::Commit {
                offset: 0xd90,
                one: 1,
                slot_value: 0xBB,
                destination: 0x220
            }
        );

        let mut state = Sub565598State {
            x: 1,
            y: 1,
            target_x: 4,
            target_y: 2,
            step_x: 1,
            step_y: 1,
        };
        let mut hook = |step: Sub565598Step, _slot: &mut u32| -> i32 {
            match step {
                Sub565598Step::Position { .. } => 0,
                Sub565598Step::BeforeAdvance { .. } => 1,
                Sub565598Step::Advance { .. } => 0,
                _ => panic!("stopped before slot callbacks"),
            }
        };
        assert_eq!(
            sub_565598_upgrade(&mut state, 10, 0, 0, 0, 0, true, &mut hook),
            0
        );
        assert_eq!(state.x, 2);
    }

    #[test]
    fn retail_align_upgrade31_sub_568840_remainders() {
        assert_eq!(sub_568840_upgrade(100, 0, 7), 2);
        assert_eq!(sub_568840_upgrade(0, 1, 7), 4);
        assert_eq!(sub_568840_upgrade(0xffff_ffff, 0, 0xffff_ffff), 0);
        assert_eq!(sub_568840_upgrade(123_456_789, 0, 1000), 789);
        // With `high >= divisor` the 32-iteration quotient keeps only its low
        // dword; the negated product plus dividend reconstruction is still
        // deterministic (0x1_0000_0000 / 7 is the non-overflow anchor).
        assert_eq!(sub_568840_upgrade(0, 2, 2), 2);
        assert_eq!(sub_568840_upgrade(0, 10, 3), 3);
    }

    #[test]
    fn retail_align_upgrade31_sub_5688a0_signed_remainders() {
        assert_eq!(sub_5688a0_upgrade(0xffff_ff9c, 0xffff_ffff, 7), 0xffff_fffe);
        assert_eq!(sub_5688a0_upgrade(100, 0, 7), 2);
        assert_eq!(sub_5688a0_upgrade(7, 0, -2), 1);
        assert_eq!(
            sub_5688a0_upgrade(0xffff_fff6, 0xffff_ffff, -3),
            0xffff_ffff
        );
        assert_eq!(sub_5688a0_upgrade(0, 1, 3), 1);
        assert_eq!(sub_5688a0_upgrade(0, 0xffff_ffff, 3), 0xffff_ffff);
    }

    #[test]
    fn retail_align_upgrade31_sub_57cca0_expand_header_rewrite() {
        let mut allocated_size = None;
        let mut expanded_dst = None;
        let result = sub_57cca0_upgrade(
            [0x0002_0083, 0x1111_1111, 0x2222_2222, 0x3333_3333],
            0x1000,
            0x123,
            |size| {
                allocated_size = Some(size);
                0x2000
            },
            |dst| expanded_dst = Some(dst),
        );
        assert_eq!(allocated_size, Some(0x133));
        assert_eq!(expanded_dst, Some(0x2010));
        match result {
            Sub57cca0Result::Expanded {
                returned,
                header,
                allocated_size,
                expanded_dst,
            } => {
                assert_eq!(returned, 0x2000);
                assert_eq!(allocated_size, 0x133);
                assert_eq!(expanded_dst, 0x2010);
                assert_eq!(header[0], 0xfff2_0003);
                assert_eq!(header[1], 0x1111_1111);
                assert_eq!(header[2], 0x2222_2222);
                assert_eq!(header[3], 0x3333_3333);
            }
            _ => panic!("expected expansion"),
        }

        let result =
            sub_57cca0_upgrade([0x83, 0, 0, 0], 0, 0, |_| 0x20, |dst| assert_eq!(dst, 0x30));
        match result {
            Sub57cca0Result::Expanded { header, .. } => assert_eq!(header[0], 0x03),
            _ => panic!("expected expansion"),
        }

        let result = sub_57cca0_upgrade(
            [0x7f, 1, 2, 3],
            0x4000,
            99,
            |_| panic!("bit 7 clear"),
            |_| panic!("bit 7 clear"),
        );
        assert_eq!(result, Sub57cca0Result::Unchanged { returned: 0x4000 });
    }
}
