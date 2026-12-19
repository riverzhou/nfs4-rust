//! Retail function alignment batch 235.
//!
//! Each function below is a deterministic Rust model of a function in the
//! retail 4.50 executable. The address in the doc comment is the original
//! function entry (image base `0x00400000`); the behaviour and constants are
//! taken from the Hex-Rays listing under `re/decompiled/all`. Numeric tests
//! live in the `tests` submodule.

/// `sub_5468E0` (0x005468E0): requested priority mapped onto the
/// `SetThreadPriority` levels used by the retail thread wrapper.
pub fn sub_5468e0_priority(requested: i32) -> i32 {
    match requested {
        -3 => -15,
        -2 => -2,
        -1 => -1,
        1 => 1,
        2 => 2,
        3 => 15,
        _ => 0,
    }
}

/// `sub_5175A0` (0x005175A0): the input send path is only taken for
/// requests of at most 250 bytes; larger requests set the failure word.
pub fn sub_5175a0_limit(length: u32) -> bool {
    length <= 250
}

/// `sub_5175A0` (0x005175A0): result bit 15 also latches the failure word.
pub fn sub_5175a0_result_failed(result: i32) -> bool {
    (result & 0x8000) != 0
}

/// `sub_519C50` (0x00519C50): menu scroll step: 32 units in fast mode,
/// otherwise `units / 40`; a negative delta negates the step.
pub fn sub_519c50_scroll(vertical: i32, fast: bool, units: i32) -> i32 {
    let mut step = if fast { 32 } else { units / 40 };
    if vertical < 0 {
        step = -step;
    }
    step
}

/// `sub_51EC70` (0x0051EC70): minimap/menu coordinate is scaled by 640 and
/// divided by the reference width.
pub fn sub_51ec70_scale(coordinate: i32, span: i32) -> i32 {
    640 * coordinate / span
}

/// `sub_51EC70` (0x0051EC70): hover band around the previous scroll offset:
/// x in `(prev + 598, prev + 618)`, y in `(14, 34)` (strict comparisons).
pub fn sub_51ec70_hover(prev: i32, x: i32, y: i32) -> bool {
    prev + 598 < x && prev + 618 > x && y > 14 && y < 34
}

/// `sub_504640` (0x00504640): warns when `availPageFile + availPhys` falls
/// below 0x02000000 bytes (computed with 32-bit wrapping as in the listing).
pub fn sub_504640_low_memory(avail_page_file: u32, avail_phys: u32) -> bool {
    avail_page_file.wrapping_add(avail_phys) < 0x0200_0000
}

/// `sub_504060` (0x00504060): bit 0 = "old OS warning" (version < 5),
/// bit 1 = LoadLibrary failure.
pub fn sub_504060_notice(version: i32, library_loaded: bool) -> u8 {
    let mut notice = 0u8;
    if version < 5 {
        notice |= 1;
    }
    if !library_loaded {
        notice |= 2;
    }
    notice
}

/// `sub_504E40` (0x00504E40): DirectDraw probe ladder. Returns 0 for any
/// failure, 1 when the caps query fails, 5 when the exclusive mode is
/// available and 3 when it is not.
pub fn sub_504e40_probe(
    os_version: u8,
    library_loaded: bool,
    created: bool,
    queried: bool,
    caps_ok: bool,
    mode_ok: bool,
    exclusive: bool,
) -> i32 {
    if os_version < 4 || !library_loaded || !created || !queried {
        return 0;
    }
    if !caps_ok || !mode_ok {
        return 0;
    }
    if exclusive {
        5
    } else {
        3
    }
}

/// `sub_533770` (0x00533770): one ARGB1555 palette word becomes the
/// 32-bit colour word written into the converted palette (`R` at bit 19,
/// `G` at bit 11, `B` at bit 3 and alpha from bit 15).
pub fn sub_533770_argb1555(word: u16) -> u32 {
    let alpha = if word & 0x8000 != 0 { 0xff00_0000 } else { 0 };
    let red = ((word as u32 & 0x7c00) >> 7) << 16;
    let green = ((word as u32 & 0x03e0) >> 2) << 8;
    let blue = (word as u32 & 0x001f) * 8;
    alpha | red | green | blue
}

/// `sub_533770` (0x00533770): the 256-entry palette conversion loop.
pub fn sub_533770_convert(words: &[u16]) -> Vec<u32> {
    words.iter().map(|&w| sub_533770_argb1555(w)).collect()
}

fn ntohs_pair(a: u8, b: u8) -> u16 {
    ((a as u16) << 8) | b as u16
}

/// `sub_56FA60` (0x0056FA60): converts the body of a received packet into
/// the destination layout. `flag == 0` copies `field+52` bytes verbatim and
/// returns the byte-swapped word at offset 2; `flag == 1` reassembles the
/// 12-byte payload at destination offsets 2, 6 and 12 and returns the word
/// at offset 12. Any other flag returns 0 (represented as `None`).
pub fn sub_56fa60(flag: u32, copy_len: usize, src: &[u8]) -> Option<(Vec<u8>, u16)> {
    match flag {
        0 => {
            if copy_len < 4 || src.len() < copy_len {
                return None;
            }
            let out = src[..copy_len].to_vec();
            let word = ntohs_pair(out[2], out[3]);
            Some((out, word))
        }
        1 => {
            if src.len() < 12 {
                return None;
            }
            let mut out = vec![0u8; 14];
            out[2..6].copy_from_slice(&src[0..4]);
            out[6..12].copy_from_slice(&src[4..10]);
            out[12..14].copy_from_slice(&src[10..12]);
            let word = ntohs_pair(out[12], out[13]);
            Some((out, word))
        }
        _ => None,
    }
}

/// `sub_510620` (0x00510620): reads the big-endian total size from offset
/// 12, allocates `size + 16` bytes and byte-swaps words 0, 3 and 2 of the
/// header (word 1 is left untouched). Returns the allocation size and the
/// four header words.
pub fn sub_510620_header(bytes: &[u8]) -> Option<(usize, [u32; 4])> {
    if bytes.len() < 16 {
        return None;
    }
    let raw_size = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    let size = raw_size.swap_bytes() as usize;
    let allocation = size.checked_add(16)?;
    if bytes.len() < allocation {
        return None;
    }
    let mut words = [0u32; 4];
    for (i, word) in words.iter_mut().enumerate() {
        let b = &bytes[i * 4..i * 4 + 4];
        *word = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    }
    words[0] = words[0].swap_bytes();
    words[3] = words[3].swap_bytes();
    words[2] = words[2].swap_bytes();
    Some((allocation, words))
}

/// `sub_57A22C` (0x0057A22C): 8-bit signed linear interpolation weight:
/// `frac` selects the next sample, `0xFFFF - frac` the current one.
pub fn sub_57a22c_interp8(s0: u8, s1: u8, frac: u16) -> u8 {
    let cur = (s0 as i8 as i32).wrapping_shl(8) as u32;
    let next = (s1 as i8 as i32).wrapping_shl(8) as u32;
    let f = frac as u32;
    let a = f.wrapping_mul(next) >> 16;
    let b = (0xffff - f).wrapping_mul(cur) >> 16;
    (a.wrapping_add(b) >> 8) as u8
}

/// `sub_57A22C` (0x0057A22C): 16.16 fixed-point phase advance. The low 16
/// bits remain the fraction and the high 16 bits are added to the index.
pub fn sub_57a22c_advance(index: u32, frac: u32, step: u32) -> (u32, u32) {
    let sum = frac.wrapping_add(step);
    (index.wrapping_add(sum >> 16), sum & 0xffff)
}

/// `sub_57A96C` (0x0057A96C): 16-bit signed linear interpolation with the
/// same `frac` / `0xFFFF - frac` weights (products shifted right by 16).
pub fn sub_57a96c_interp16(s0: i16, s1: i16, frac: u16) -> i16 {
    let f = frac as u32;
    let a = (0xffff - f).wrapping_mul(s0 as i32 as u32) >> 16;
    let b = f.wrapping_mul(s1 as i32 as u32) >> 16;
    a.wrapping_add(b) as i16
}

/// `sub_52F310` (0x0052F310): text layout header fields and width pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout52f310 {
    pub at_40: u16,
    pub at_38: u16,
    pub at_42: u16,
    pub at_44: u16,
    pub at_100: u16,
}

/// `sub_52F310` (0x0052F310): initialises the four layout fields, scans the
/// width list while tracking the maximum of `width + 20` (starting at 40),
/// then replaces the height by `(sum >> 16) / count` when the list is not
/// empty.
pub fn sub_52f310_layout(
    word_12: u16,
    word_14: u16,
    word_98: u16,
    widths: &[i32],
    sum: i32,
) -> Layout52f310 {
    let mut max_width: i16 = 40;
    for &width in widths {
        let candidate = (width + 20) as i16;
        if candidate > max_width {
            max_width = candidate;
        }
    }
    let at_100 = if widths.is_empty() {
        max_width
    } else {
        ((sum >> 16) / widths.len() as i32) as i16
    };
    Layout52f310 {
        at_40: word_12.wrapping_add(11),
        at_38: word_14,
        at_42: word_98,
        at_44: 20,
        at_100: at_100 as u16,
    }
}

/// State of the `sub_51BDA0` toggle handler (dword_853B70, dword_661970,
/// dword_853B98, dword_661974).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Toggle51bda0 {
    pub switch70: i32,
    pub switch61: i32,
    pub value98: i32,
    pub value974: i32,
}

/// `sub_51BDA0` (0x0051BDA0): two toggles and the 98/974 value pair.
/// Returns the value stored into `dword_661974` by the final branches
/// (`-1`, `1` or `0`).
pub fn sub_51bda0_step(
    state: &mut Toggle51bda0,
    escape_or_cancel: bool,
    key59: bool,
    key61: bool,
    key60: bool,
    key62: bool,
) -> i32 {
    if state.switch70 != 0 {
        if escape_or_cancel || key59 {
            state.switch70 = 0;
        }
    } else if key59 {
        state.switch70 = 1;
    }

    if key61 {
        let enabled = state.switch61 == 0;
        state.switch61 = enabled as i32;
        if enabled {
            state.value98 = state.value974;
        } else {
            state.value974 = state.value98;
        }
    }
    if key60 {
        state.value98 = -1;
        state.value974 = -1;
        return -1;
    }
    if key62 {
        state.value98 = 1;
        state.value974 = 1;
        return 1;
    }
    if state.switch61 != 0 {
        state.value974 = -1;
        return -1;
    }
    0
}

/// Prepared slot of `sub_55CFE0` (the fields set after the slot lookup).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot55cfe0 {
    pub at_4: u32,
    pub at_8: i32,
    pub at_12_high_nibble: u8,
    pub zeroed_tail: bool,
    pub at_28: i32,
}

/// `sub_55CFE0` (0x0055CFE0): sequence increment for the slot id:
/// `(previous + 1) & 0xFFFFFF`, skipping zero and restarting at 1.
pub fn sub_55cfe0_next_sequence(previous: u32) -> u32 {
    let next = previous.wrapping_add(1) & 0x00ff_ffff;
    if next == 0 {
        1
    } else {
        next
    }
}

/// `sub_55CFE0` (0x0055CFE0): prepares the slot id (`a3 | 32 * sequence`),
/// clears the seven tail dwords, stores `a1` at +8, `a4` at +28 and keeps
/// only the high nibble of the byte at +12. Returns the prepared slot and
/// the next sequence value.
pub fn sub_55cfe0_prepare(
    a1: i32,
    a3: u32,
    a4: i32,
    old_at_12: u8,
    sequence: u32,
) -> (Slot55cfe0, u32) {
    let slot = Slot55cfe0 {
        at_4: a3 | sequence.wrapping_mul(32),
        at_8: a1,
        at_12_high_nibble: old_at_12 & 0xf0,
        zeroed_tail: true,
        at_28: a4,
    };
    (slot, sub_55cfe0_next_sequence(sequence))
}

/// `sub_559580` (0x00559580): host string gate; empty names and names
/// ending in a dot are rejected.
pub fn sub_559580_host_ok(host: &str) -> bool {
    !host.is_empty() && !host.ends_with('.')
}

/// `sub_559580` (0x00559580): an explicit non-zero port wins, otherwise the
/// socket's default port is used. Both are in host byte order before the
/// final `htons`.
pub fn sub_559580_port(explicit: u32, default_port: u16) -> u16 {
    if explicit != 0 {
        explicit as u16
    } else {
        default_port
    }
}

/// `sub_563830` (0x00563830): the file handle index is valid only in
/// `0..=max_fd` (0 is accepted, negative values are rejected).
pub fn sub_563830_fd_in_range(fd: i32, max_fd: u32) -> bool {
    fd >= 0 && fd as u32 <= max_fd
}

/// Result of one directory enumeration entry for `sub_54AB80`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindEntry54ab80 {
    Missing,
    Directory,
    File,
}

/// `sub_54AB80` (0x0054AB80): scans entries from the find handle, skipping
/// entries whose attributes are `-1` or that carry the directory bit
/// (`0x10`), and returns the index of the first regular file.
pub fn sub_54ab80_next(handle_valid: bool, entries: &[FindEntry54ab80]) -> Option<usize> {
    if !handle_valid {
        return None;
    }
    entries
        .iter()
        .position(|entry| *entry == FindEntry54ab80::File)
}

/// `sub_56FBB0` (0x0056FBB0): `recvfrom` result gate. Non-positive byte
/// counts and filtered packets are rejected; the first payload byte must be
/// non-zero and the source address length must equal the expected length.
pub fn sub_56fbb0_accept(
    bytes: i32,
    filter_reject: bool,
    first_payload_zero: bool,
    family_len: u32,
    expected_len: u32,
) -> bool {
    if bytes <= 0 || filter_reject {
        return false;
    }
    !first_payload_zero && family_len == expected_len
}

/// One candidate entry of `sub_55BB90` (20-byte entries: x, y, ..., tag at
/// +18, flags at +15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate55bb90 {
    pub x: u32,
    pub y: u32,
    pub tag: u8,
    pub flags: u8,
    pub lit: bool,
}

/// `sub_55BB90` (0x0055BB90): nearest-slot search. A candidate must be lit,
/// carry the requested tag with the top bit of the flags byte clear, lie at
/// `x >= center_x` and `y >= center_y`, and its x distance must be below
/// 100000 (strictly closer than the previous best).
pub fn sub_55bb90_nearest(
    slots: &[Candidate55bb90],
    center_x: u32,
    center_y: u32,
    tag: u8,
) -> Option<usize> {
    let mut best: Option<(usize, u32)> = None;
    for (index, slot) in slots.iter().enumerate() {
        if slot.lit
            && slot.tag == tag
            && slot.flags & 0x80 == 0
            && slot.x >= center_x
            && slot.y >= center_y
        {
            let distance = slot.x - center_x;
            if distance < 100_000 && best.map_or(true, |(_, best_d)| distance < best_d) {
                best = Some((index, distance));
            }
        }
    }
    best.map(|(index, _)| index)
}

/// Completion state of `sub_5756D0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Overlapped5756d0 {
    pub read_pending: bool,
    pub read_pos: u32,
    pub write_pending: bool,
    pub write_left: u32,
    pub write_pos: u32,
}

/// `sub_5756D0` (0x005756D0): applies completed overlapped read/write
/// results. `Some(bytes)` marks the operation finished with that many bytes;
/// `None` leaves the pending flag unchanged (the 997 / not-signalled path).
pub fn sub_5756d0_complete(
    state: &mut Overlapped5756d0,
    read_done: Option<u32>,
    write_done: Option<u32>,
) {
    if state.read_pending {
        if let Some(bytes) = read_done {
            if bytes != 0 {
                state.read_pos = state.read_pos.wrapping_add(bytes);
            }
            state.read_pending = false;
        }
    }
    if state.write_pending {
        if let Some(bytes) = write_done {
            if bytes != 0 {
                state.write_left = state.write_left.wrapping_sub(bytes);
                state.write_pos = (state.write_pos + (bytes & 0xffff)) & 0x1ff;
            }
            state.write_pending = false;
        }
    }
}

/// Byte span within the 512-byte ring buffer used by `sub_575520`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RingSpan {
    pub start: u32,
    pub len: u32,
}

/// `sub_575520` (0x00575520): read span: start at
/// `(pos + valid) & 0x1FF`; the end is `valid` when it is above the start,
/// otherwise 512.
pub fn sub_575520_read_span(pos: u32, valid: u32) -> RingSpan {
    let start = ((pos & 0x1ff) + (valid & 0x1ff)) & 0x1ff;
    let end = if start >= valid { 512 } else { valid };
    RingSpan {
        start,
        len: end - start,
    }
}

/// `sub_575520` (0x00575520): write span: up to `left` bytes starting at
/// `pos & 0x1FF`, without crossing the 512-byte end.
pub fn sub_575520_write_span(pos: u32, left: u32) -> RingSpan {
    let start = pos & 0x1ff;
    let len = if start + left <= 512 {
        left
    } else {
        512 - start
    };
    RingSpan { start, len }
}

/// `sub_54C0C0` (0x0054C0C0): the seed word `a3` is written to the second
/// dword and the result defaults to zero when no input is supplied.
pub fn sub_54c0c0_result(seed: u32, parsed: Option<u32>) -> (u32, u32) {
    (parsed.unwrap_or(0), seed)
}

/// Scroll bar state used by `sub_53AE60` (position at entry +68, auxiliary
/// dword at +69).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollBar53ae60 {
    pub pos: i32,
    pub aux: i32,
}

/// `sub_53AE60` (0x0053AE60): scroll bar key handling for the numeric key
/// codes 0x4700/0x4800/0x4900/0x4F00/0x5000/0x5100 followed by the clamp
/// to `[0, max]`. Returns the final stored position.
pub fn sub_53ae60_step(bar: &mut ScrollBar53ae60, key: u32, max: i32) -> i32 {
    match key {
        0x4700 => {
            bar.pos = 0;
            bar.aux = 0;
        }
        0x4800 => {
            bar.aux = 0;
            bar.pos = bar.pos.wrapping_sub(1);
            bar.aux = 0;
        }
        0x4900 => {
            bar.pos = bar.pos.wrapping_sub(8);
            bar.aux = 0;
        }
        0x4f00 => {
            bar.pos = max;
            bar.aux = 0;
        }
        0x5000 => {
            bar.pos = bar.pos.wrapping_add(1);
            bar.aux = 0;
        }
        0x5100 => {
            bar.pos = bar.pos.wrapping_add(8);
            bar.aux = 0;
        }
        _ => {}
    }
    if bar.pos >= 0 {
        if bar.pos > max {
            bar.pos = max;
        }
    } else {
        bar.pos = 0;
    }
    bar.pos
}

/// `sub_574140` (0x00574140): format selector mapped to the byte at +28 and
/// the effective bit depth: 2→8, 3/11→15, 4→16, 5→24, 6→32, default 16;
/// the effective depth promotes 15 to 16.
pub fn sub_574140_bits(format: i32) -> (u8, u8) {
    let stored = match format {
        2 => 8,
        3 | 11 => 15,
        4 => 16,
        5 => 24,
        6 => 32,
        _ => 16,
    };
    let effective = if stored == 15 { 16 } else { stored };
    (stored, effective)
}

/// `sub_55E450` (0x0055E450): `LINE_CALLSTATE` (message 2) and
/// `LINE_REPLY` (message 12) mapping to the state word `dword_9EEB88`.
pub fn sub_55e450_state(message: i32, param1: u32, param2: u32) -> Option<u8> {
    match message {
        12 => {
            if param2 != 0 {
                Some(15)
            } else {
                None
            }
        }
        2 => match param1 {
            64 => Some(12),
            0x100 => Some(9),
            0x4000 => Some(match param2 {
                8 => 14,
                0x20 => 12,
                64 => 13,
                _ => 11,
            }),
            _ => None,
        },
        _ => None,
    }
}

/// Car category returned by `sub_472780`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarCategory472780 {
    Resolved,
    Range50To499,
    Range500To599,
    Empty,
}

/// `sub_472780` (0x00472780): category selection by resolved handle and id
/// ranges: resolved → first; 50..=499 → second; 500..=599 → fourth;
/// everything else → the empty string.
pub fn sub_472780_category(resolved: bool, id: i32) -> CarCategory472780 {
    if resolved {
        CarCategory472780::Resolved
    } else if (50..=499).contains(&id) {
        CarCategory472780::Range50To499
    } else if (500..=599).contains(&id) {
        CarCategory472780::Range500To599
    } else {
        CarCategory472780::Empty
    }
}

/// `sub_4728B0` (0x004728B0): returns the resolved base + 940.
pub fn sub_4728b0(resolved_base: u32) -> u32 {
    resolved_base.wrapping_add(940)
}

/// `sub_472920` (0x00472920): returns the resolved base + 796.
pub fn sub_472920(resolved_base: u32) -> u32 {
    resolved_base.wrapping_add(796)
}

/// `sub_473030` (0x00473030): reads the dword at offset 896 of the
/// resolved base.
pub fn sub_473030(bytes: &[u8; 900]) -> u32 {
    u32::from_le_bytes([bytes[896], bytes[897], bytes[898], bytes[899]])
}

/// `sub_472EA0` (0x00472EA0): reads the dword at offset 888 and masks the
/// `0x10` flag.
pub fn sub_472ea0(bytes: &[u8; 892]) -> u32 {
    u32::from_le_bytes([bytes[888], bytes[889], bytes[890], bytes[891]]) & 0x10
}

/// `sub_403AF0` (0x00403AF0): slipstream eligibility gate.
/// Conditions: a2 flag bit 0, signed a1 byte non-negative, a1 flag bit 2
/// clear, and (a1 value < 1.0 or a2 / a1 > ratio constant).
pub fn sub_403af0_gate(
    a2_flag: u8,
    a1_signed: i8,
    a1_flag: u8,
    a1_value: f32,
    a2_value: f32,
    ratio: f64,
) -> bool {
    (a2_flag & 1) != 0
        && a1_signed >= 0
        && (a1_flag & 4) == 0
        && (a1_value < 1.0 || (a2_value as f64) / (a1_value as f64) > ratio)
}

/// Flag-derived fields of `sub_417BC0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flags417bc0 {
    pub at_1296: u32,
    pub at_1300: u32,
    pub at_1107: u8,
    pub at_1105: u8,
}

/// `sub_417BC0` (0x00417BC0): word bits at +1918 produce 10.0f
/// (`0x41200000`) at +1296 (bit 5) and +1300 (bit 6), byte +1107 =
/// `(word >> 7) & 0x0F`, and byte +1105 = 0xFF when bit 4 is set.
pub fn sub_417bc0_flag_fields(word: u16) -> Flags417bc0 {
    Flags417bc0 {
        at_1296: if word & 0x20 != 0 { 0x4120_0000 } else { 0 },
        at_1300: if word & 0x40 != 0 { 0x4120_0000 } else { 0 },
        at_1107: ((word >> 7) & 0x0f) as u8,
        at_1105: if word & 0x10 != 0 { 0xff } else { 0 },
    }
}

/// `sub_417BC0` (0x00417BC0): `max(speed_base, tick * table * scale)`,
/// truncated to int and stored at +1248.
pub fn sub_417bc0_speed(tick: f32, table: f32, scale: f32, speed_base: f32) -> i32 {
    let product = tick * table * scale;
    let chosen = if product <= speed_base {
        speed_base
    } else {
        product
    };
    chosen as i32
}

/// `sub_448E60` (0x00448E60): the reset branch is taken when any of the
/// boundary predicates holds; constants are the raw dwords in the listing
/// (0.75f, 1.0f, 0.6f) plus mode 0/14 and the count > 5 check.
pub fn sub_448e60_takes_reset(
    value_128: f32,
    value_88: f32,
    value_96: f32,
    mode_472: i32,
    count_420: u16,
    value_220: f32,
) -> bool {
    value_128 <= 0.75
        || value_88 >= 1.0
        || value_96 >= 1.0
        || mode_472 == 14
        || mode_472 == 0
        || count_420 > 5
        || value_220 >= 0.600_000_02
}

/// `sub_44BB90` (0x0044BB90): the low bit of the flag byte at +1449
/// increments the counter at +2576; otherwise both counters are cleared.
pub fn sub_44bb90_advance(counter_2572: &mut u32, counter_2576: &mut i32, flag_1449: u8) {
    if flag_1449 & 1 != 0 {
        *counter_2576 = counter_2576.wrapping_add(1);
    } else {
        *counter_2572 = 0;
        *counter_2576 = 0;
    }
}

/// `sub_44BB90` (0x0044BB90): action branch gate: no special state
/// (`word_420 == 0`), speed above the threshold, pending mask non-zero and
/// activation count below 3.
pub fn sub_44bb90_should_apply(
    counter_2572: u32,
    counter_2576: i32,
    word_420: u16,
    speed: f32,
    threshold: f64,
) -> bool {
    word_420 == 0 && speed as f64 > threshold && counter_2572 != 0 && counter_2576 < 3
}

/// One cached art entry for `sub_5226D0`: `present` is entry[192].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArtCacheEntry5226d0 {
    pub present: bool,
    pub key: u32,
    pub value: u32,
}

/// `sub_5226D0` (0x005226D0): linear scan for the first present entry whose
/// key matches at offset 480, returning the word at offset 488. When no
/// entry matches the caller falls back to building `<kind>.art`.
pub fn sub_5226d0_lookup(entries: &[ArtCacheEntry5226d0], key: u32) -> Option<u32> {
    entries
        .iter()
        .find(|entry| entry.present && entry.key == key)
        .map(|entry| entry.value)
}

/// `sub_46C900` (0x0046C900): dispatch chain: while the current node is
/// non-zero, replace it with the handler selected by the high word at
/// offset 2. Returns the final zero node.
pub fn sub_46c900_follow<F>(mut node: u32, mut next: F) -> u32
where
    F: FnMut(u32) -> u32,
{
    while node != 0 {
        node = next(node);
    }
    node
}

/// `sub_55B0A0` (0x0055B0A0): ERROR_ALREADY_EXISTS (183) means another
/// instance owns the named mutex and the window is brought forward.
pub fn sub_55b0a0_already_running(last_error: u32) -> bool {
    last_error == 183
}

/// `sub_55B3A0` (0x0055B3A0): packet format 8 uses handler index 0 and
/// format 7 uses handler index 1; all other formats are rejected.
pub fn sub_55b3a0_variant(format: i32) -> Option<u8> {
    match format {
        8 => Some(0),
        7 => Some(1),
        _ => None,
    }
}

/// `sub_55B3A0` (0x0055B3A0): row stride = signed `rows * table[format] / 8`
/// (C truncation toward zero).
pub fn sub_55b3a0_stride(rows: i32, table_value: i32) -> i32 {
    rows.wrapping_mul(table_value) / 8
}

/// `sub_47DB80` (0x0047DB80): emits two colours in order (0xFF000000 then
/// `a3`); the caller returns `a2` unchanged.
pub fn sub_47db80_colors(a3: u32) -> [u32; 2] {
    [0xff00_0000, a3]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_5468e0_maps_every_priority_level() {
        let cases = [
            (-3, -15),
            (-2, -2),
            (-1, -1),
            (0, 0),
            (1, 1),
            (2, 2),
            (3, 15),
            (4, 0),
            (i32::MIN, 0),
        ];
        for (input, expected) in cases {
            assert_eq!(sub_5468e0_priority(input), expected, "input {input}");
        }
    }

    #[test]
    fn sub_5175a0_limits_and_result_bit() {
        assert!(sub_5175a0_limit(0));
        assert!(sub_5175a0_limit(250));
        assert!(!sub_5175a0_limit(251));
        assert!(!sub_5175a0_result_failed(0x7fff));
        assert!(sub_5175a0_result_failed(0x8000));
        assert!(sub_5175a0_result_failed(-1));
    }

    #[test]
    fn sub_519c50_scroll_steps_match_constants() {
        assert_eq!(sub_519c50_scroll(1, true, 1000), 32);
        assert_eq!(sub_519c50_scroll(-1, true, 1000), -32);
        assert_eq!(sub_519c50_scroll(1, false, 1000), 25);
        assert_eq!(sub_519c50_scroll(-1, false, 1000), -25);
        assert_eq!(sub_519c50_scroll(0, false, 41), 1);
    }

    #[test]
    fn sub_51ec70_scale_and_hover_band() {
        assert_eq!(sub_51ec70_scale(100, 200), 320);
        assert_eq!(sub_51ec70_scale(1, 3), 213);
        let prev = 100;
        assert!(sub_51ec70_hover(prev, 699, 20));
        assert!(!sub_51ec70_hover(prev, 698, 20));
        assert!(sub_51ec70_hover(prev, 717, 20));
        assert!(!sub_51ec70_hover(prev, 718, 20));
        assert!(!sub_51ec70_hover(prev, 699, 14));
        assert!(sub_51ec70_hover(prev, 699, 15));
        assert!(sub_51ec70_hover(prev, 699, 33));
        assert!(!sub_51ec70_hover(prev, 699, 34));
    }

    #[test]
    fn sub_504640_low_memory_threshold_is_0x2000000() {
        assert!(sub_504640_low_memory(0x0100_0000, 0x00ff_ffff));
        assert!(!sub_504640_low_memory(0x0100_0000, 0x0100_0000));
        assert!(sub_504640_low_memory(0, 0));
        assert!(!sub_504640_low_memory(0x200_0000, 0));
    }

    #[test]
    fn sub_504060_notice_bitmask() {
        assert_eq!(sub_504060_notice(5, true), 0);
        assert_eq!(sub_504060_notice(4, true), 1);
        assert_eq!(sub_504060_notice(5, false), 2);
        assert_eq!(sub_504060_notice(4, false), 3);
    }

    #[test]
    fn sub_504e40_probe_ladder() {
        assert_eq!(sub_504e40_probe(3, true, true, true, true, true, true), 0);
        assert_eq!(sub_504e40_probe(4, false, true, true, true, true, true), 0);
        assert_eq!(sub_504e40_probe(4, true, false, true, true, true, true), 0);
        assert_eq!(sub_504e40_probe(4, true, true, false, true, true, true), 0);
        assert_eq!(sub_504e40_probe(4, true, true, true, false, true, true), 0);
        assert_eq!(sub_504e40_probe(4, true, true, true, true, false, true), 0);
        assert_eq!(sub_504e40_probe(4, true, true, true, true, true, false), 3);
        assert_eq!(sub_504e40_probe(4, true, true, true, true, true, true), 5);
        assert_eq!(sub_504e40_probe(255, true, true, true, true, true, true), 5);
    }

    #[test]
    fn sub_533770_argb1555_word_conversion() {
        assert_eq!(sub_533770_argb1555(0x0000), 0x0000_0000);
        assert_eq!(sub_533770_argb1555(0x7fff), 0x00f8_f8f8);
        assert_eq!(sub_533770_argb1555(0xffff), 0xfff8_f8f8);
        assert_eq!(sub_533770_argb1555(0x8000), 0xff00_0000);
        assert_eq!(sub_533770_argb1555(0x03e0), 0x0000_f800);
        assert_eq!(sub_533770_argb1555(0x001f), 0x0000_00f8);
        assert_eq!(sub_533770_argb1555(0x0400), 0x0008_0000);
        assert_eq!(sub_533770_argb1555(0x7c00), 0x00f8_0000);
        let converted = sub_533770_convert(&[0xffff, 0x8000, 0x001f]);
        assert_eq!(converted, vec![0xfff8_f8f8, 0xff00_0000, 0x0000_00f8]);
    }

    #[test]
    fn sub_56fa60_copies_and_swaps_the_expected_words() {
        let src = [0xaa, 0xbb, 0x12, 0x34, 5, 6, 7, 8];
        let (out, word) = sub_56fa60(0, 8, &src).expect("flag 0 succeeds");
        assert_eq!(out, src);
        assert_eq!(word, 0x1234);
        assert!(sub_56fa60(0, 3, &src).is_none());
        assert!(sub_56fa60(2, 8, &src).is_none());

        let src = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0xab, 0xcd];
        let (out, word) = sub_56fa60(1, 0, &src).expect("flag 1 succeeds");
        assert_eq!(&out[2..6], &[1, 2, 3, 4]);
        assert_eq!(&out[6..12], &[5, 6, 7, 8, 9, 10]);
        assert_eq!(&out[12..14], &[0xab, 0xcd]);
        assert_eq!(word, 0xabcd);
        assert!(sub_56fa60(1, 0, &src[..11]).is_none());
    }

    #[test]
    fn sub_510620_swaps_three_header_words_and_checks_size() {
        let mut bytes = vec![0u8; 32];
        bytes[0..4].copy_from_slice(&0x0102_0304u32.to_le_bytes());
        bytes[4..8].copy_from_slice(&0x0506_0708u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&0x090a_0b0cu32.to_le_bytes());
        bytes[12..16].copy_from_slice(&0x0000_0010u32.to_be_bytes());
        bytes[16..20].copy_from_slice(&0x0d0e_0f10u32.to_le_bytes());
        let (allocation, words) = sub_510620_header(&bytes).expect("valid header");
        assert_eq!(allocation, 32);
        assert_eq!(words, [0x0403_0201, 0x0506_0708, 0x0c0b_0a09, 0x0000_0010]);
        assert!(sub_510620_header(&bytes[..31]).is_none());
        assert!(sub_510620_header(&bytes[..15]).is_none());
        let mut size_overflow = bytes.clone();
        size_overflow[12..16].fill(0xff);
        assert!(sub_510620_header(&size_overflow).is_none());
    }

    #[test]
    fn sub_57a22c_interpolates_signed_bytes() {
        assert_eq!(sub_57a22c_interp8(0x10, 0x20, 0), 0x0f);
        assert_eq!(sub_57a22c_interp8(0x10, 0x20, 0x8000), 0x17);
        assert_eq!(sub_57a22c_interp8(0x10, 0x20, 0xffff), 0x1f);
        assert_eq!(sub_57a22c_interp8(0xf0, 0xe0, 0x8000), 0xe8);
        assert_eq!(sub_57a22c_advance(3, 0xf000, 0x2000), (4, 0x1000));
        assert_eq!(sub_57a22c_advance(3, 0, 0x10000), (4, 0));
        assert_eq!(sub_57a22c_advance(0, 0xffff, 0xffff), (1, 0xfffe));
    }

    #[test]
    fn sub_57a96c_interpolates_signed_words() {
        assert_eq!(sub_57a96c_interp16(0x1000, 0x2000, 0), 0x0fff);
        assert_eq!(sub_57a96c_interp16(0x1000, 0x2000, 0x8000), 0x17ff);
        assert_eq!(sub_57a96c_interp16(0x1000, 0x2000, 0xffff), 0x1fff);
        assert_eq!(sub_57a96c_interp16(-0x1000, 0x1000, 0x8000), 0);
        assert_eq!(sub_57a96c_interp16(-0x1000, 0x1000, 0xffff), 0x0fff);
    }

    #[test]
    fn sub_52f310_layout_field_assignments() {
        let layout = sub_52f310_layout(7, 9, 11, &[10, 40, 5], 0x0009_0000);
        assert_eq!(layout.at_40, 18);
        assert_eq!(layout.at_38, 9);
        assert_eq!(layout.at_42, 11);
        assert_eq!(layout.at_44, 20);
        assert_eq!(layout.at_100, 3);

        let empty = sub_52f310_layout(1, 2, 3, &[], 0);
        assert_eq!(empty.at_40, 12);
        assert_eq!(empty.at_100, 40);

        let only_width = sub_52f310_layout(0, 0, 0, &[1], 0);
        assert_eq!(only_width.at_100, 0);
    }

    #[test]
    fn sub_51bda0_toggles_and_state_values() {
        let mut state = Toggle51bda0::default();
        assert_eq!(
            sub_51bda0_step(&mut state, false, true, false, false, false),
            0
        );
        assert_eq!(state.switch70, 1);
        assert_eq!(
            sub_51bda0_step(&mut state, true, false, false, false, false),
            0
        );
        assert_eq!(state.switch70, 0);

        state.value974 = 5;
        assert_eq!(
            sub_51bda0_step(&mut state, false, false, true, false, false),
            -1
        );
        assert_eq!(state.switch61, 1);
        assert_eq!(state.value98, 5);
        assert_eq!(state.value974, -1);

        state = Toggle51bda0::default();
        assert_eq!(
            sub_51bda0_step(&mut state, false, false, false, false, true),
            1
        );
        assert_eq!((state.value98, state.value974), (1, 1));

        state = Toggle51bda0::default();
        assert_eq!(
            sub_51bda0_step(&mut state, false, false, false, true, false),
            -1
        );
        assert_eq!((state.value98, state.value974), (-1, -1));

        state = Toggle51bda0 {
            switch70: 0,
            switch61: 1,
            value98: 3,
            value974: 9,
        };
        assert_eq!(
            sub_51bda0_step(&mut state, false, false, false, false, false),
            -1
        );
        assert_eq!(state.value974, -1);
    }

    #[test]
    fn sub_55cfe0_slot_prepare_and_sequence_wrap() {
        assert_eq!(sub_55cfe0_next_sequence(0), 1);
        assert_eq!(sub_55cfe0_next_sequence(7), 8);
        assert_eq!(sub_55cfe0_next_sequence(0x00ff_ffff), 1);
        assert_eq!(sub_55cfe0_next_sequence(0x00ff_fffe), 0x00ff_ffff);

        let (slot, next) = sub_55cfe0_prepare(7, 5, 99, 0xab, 0x00ff_ffff);
        assert_eq!(slot.at_4, 5 | 0x00ff_ffffu32.wrapping_mul(32));
        assert_eq!(slot.at_8, 7);
        assert_eq!(slot.at_12_high_nibble, 0xa0);
        assert_eq!(slot.at_28, 99);
        assert!(slot.zeroed_tail);
        assert_eq!(next, 1);
    }

    #[test]
    fn sub_559580_host_gate_and_port_selection() {
        assert!(!sub_559580_host_ok(""));
        assert!(!sub_559580_host_ok("a."));
        assert!(!sub_559580_host_ok("."));
        assert!(sub_559580_host_ok("a"));
        assert!(sub_559580_host_ok("example.com"));
        assert_eq!(sub_559580_port(1234, 9999), 1234);
        assert_eq!(sub_559580_port(0, 9999), 9999);
        assert_eq!(sub_559580_port(0x1_0000, 9999), 0);
    }

    #[test]
    fn sub_563830_fd_boundaries() {
        assert!(sub_563830_fd_in_range(0, 10));
        assert!(sub_563830_fd_in_range(10, 10));
        assert!(!sub_563830_fd_in_range(11, 10));
        assert!(!sub_563830_fd_in_range(-1, 10));
    }

    #[test]
    fn sub_54ab80_skips_missing_and_directory_entries() {
        use FindEntry54ab80::{Directory, File, Missing};
        assert_eq!(sub_54ab80_next(false, &[File]), None);
        assert_eq!(sub_54ab80_next(true, &[Missing, Directory, File]), Some(2));
        assert_eq!(sub_54ab80_next(true, &[Missing, Directory]), None);
        assert_eq!(sub_54ab80_next(true, &[]), None);
    }

    #[test]
    fn sub_56fbb0_recv_gate() {
        assert!(!sub_56fbb0_accept(0, false, false, 16, 16));
        assert!(!sub_56fbb0_accept(-1, false, false, 16, 16));
        assert!(!sub_56fbb0_accept(10, true, false, 16, 16));
        assert!(!sub_56fbb0_accept(10, false, true, 16, 16));
        assert!(!sub_56fbb0_accept(10, false, false, 15, 16));
        assert!(sub_56fbb0_accept(10, false, false, 16, 16));
    }

    #[test]
    fn sub_55bb90_finds_the_nearest_eligible_slot() {
        let slots = [
            Candidate55bb90 {
                x: 10,
                y: 0,
                tag: 3,
                flags: 0,
                lit: true,
            },
            Candidate55bb90 {
                x: 110,
                y: 50,
                tag: 3,
                flags: 0,
                lit: true,
            },
            Candidate55bb90 {
                x: 107,
                y: 50,
                tag: 3,
                flags: 0,
                lit: true,
            },
            Candidate55bb90 {
                x: 106,
                y: 50,
                tag: 3,
                flags: 0x80,
                lit: true,
            },
            Candidate55bb90 {
                x: 106,
                y: 50,
                tag: 4,
                flags: 0,
                lit: true,
            },
            Candidate55bb90 {
                x: 106,
                y: 50,
                tag: 3,
                flags: 0,
                lit: false,
            },
        ];
        assert_eq!(sub_55bb90_nearest(&slots, 100, 50, 3), Some(2));
        assert_eq!(sub_55bb90_nearest(&slots, 100, 51, 3), None);
        let far = [Candidate55bb90 {
            x: 100_100,
            y: 0,
            tag: 1,
            flags: 0,
            lit: true,
        }];
        assert_eq!(sub_55bb90_nearest(&far, 100, 0, 1), None);
    }

    #[test]
    fn sub_5756d0_applies_overlapped_results() {
        let mut state = Overlapped5756d0 {
            read_pending: true,
            read_pos: 100,
            write_pending: true,
            write_left: 40,
            write_pos: 500,
        };
        sub_5756d0_complete(&mut state, Some(12), Some(12));
        assert!(!state.read_pending);
        assert_eq!(state.read_pos, 112);
        assert!(!state.write_pending);
        assert_eq!(state.write_left, 28);
        assert_eq!(state.write_pos, 0);

        let mut unchanged = Overlapped5756d0 {
            read_pending: true,
            read_pos: 7,
            write_pending: true,
            write_left: 8,
            write_pos: 9,
        };
        sub_5756d0_complete(&mut unchanged, None, None);
        assert_eq!(
            unchanged,
            Overlapped5756d0 {
                read_pending: true,
                read_pos: 7,
                write_pending: true,
                write_left: 8,
                write_pos: 9,
            }
        );
    }

    #[test]
    fn sub_575520_ring_spans() {
        assert_eq!(
            sub_575520_read_span(500, 40),
            RingSpan { start: 28, len: 12 }
        );
        assert_eq!(
            sub_575520_read_span(0, 512),
            RingSpan { start: 0, len: 512 }
        );
        assert_eq!(
            sub_575520_read_span(500, 512),
            RingSpan {
                start: 500,
                len: 12
            }
        );
        assert_eq!(
            sub_575520_write_span(500, 40),
            RingSpan {
                start: 500,
                len: 12
            }
        );
        assert_eq!(
            sub_575520_write_span(10, 40),
            RingSpan { start: 10, len: 40 }
        );
        assert_eq!(
            sub_575520_write_span(0, 600),
            RingSpan { start: 0, len: 512 }
        );
    }

    #[test]
    fn sub_54c0c0_returns_zero_without_input() {
        assert_eq!(sub_54c0c0_result(0x1234_5678, None), (0, 0x1234_5678));
        assert_eq!(
            sub_54c0c0_result(0x1234_5678, Some(0xabcd)),
            (0xabcd, 0x1234_5678)
        );
    }

    #[test]
    fn sub_53ae60_scroll_key_state_machine() {
        let mut bar = ScrollBar53ae60 { pos: 50, aux: 7 };
        assert_eq!(sub_53ae60_step(&mut bar, 0x4700, 100), 0);
        assert_eq!((bar.pos, bar.aux), (0, 0));

        bar = ScrollBar53ae60 { pos: 50, aux: 7 };
        assert_eq!(sub_53ae60_step(&mut bar, 0x4800, 100), 49);
        assert_eq!(bar.aux, 0);

        bar = ScrollBar53ae60 { pos: 50, aux: 7 };
        assert_eq!(sub_53ae60_step(&mut bar, 0x4900, 100), 42);
        assert_eq!(bar.aux, 0);

        bar = ScrollBar53ae60 { pos: 50, aux: 7 };
        assert_eq!(sub_53ae60_step(&mut bar, 0x4f00, 100), 100);
        assert_eq!(bar.aux, 0);

        bar = ScrollBar53ae60 { pos: 50, aux: 7 };
        assert_eq!(sub_53ae60_step(&mut bar, 0x5000, 100), 51);
        assert_eq!(sub_53ae60_step(&mut bar, 0x5100, 100), 59);
        assert_eq!(sub_53ae60_step(&mut bar, 0x4fff, 100), 59);
        assert_eq!(bar.aux, 0);

        bar = ScrollBar53ae60 { pos: 4, aux: 0 };
        assert_eq!(sub_53ae60_step(&mut bar, 0x4900, 100), 0);
        bar = ScrollBar53ae60 { pos: 99, aux: 0 };
        assert_eq!(sub_53ae60_step(&mut bar, 0x5100, 100), 100);
    }

    #[test]
    fn sub_574140_format_to_bpp_mapping() {
        let cases = [
            (0, 16, 16),
            (1, 16, 16),
            (2, 8, 8),
            (3, 15, 16),
            (4, 16, 16),
            (5, 24, 24),
            (6, 32, 32),
            (11, 15, 16),
            (-1, 16, 16),
        ];
        for (format, stored, effective) in cases {
            assert_eq!(
                sub_574140_bits(format),
                (stored, effective),
                "format {format}"
            );
        }
    }

    #[test]
    fn sub_55e450_state_selects_expected_codes() {
        assert_eq!(sub_55e450_state(12, 0, 1), Some(15));
        assert_eq!(sub_55e450_state(12, 0, 0), None);
        assert_eq!(sub_55e450_state(1, 0, 0), None);
        assert_eq!(sub_55e450_state(2, 64, 0), Some(12));
        assert_eq!(sub_55e450_state(2, 0x100, 0), Some(9));
        assert_eq!(sub_55e450_state(2, 0x4000, 8), Some(14));
        assert_eq!(sub_55e450_state(2, 0x4000, 0x20), Some(12));
        assert_eq!(sub_55e450_state(2, 0x4000, 64), Some(13));
        assert_eq!(sub_55e450_state(2, 0x4000, 99), Some(11));
        assert_eq!(sub_55e450_state(2, 0x4000, 0), Some(11));
        assert_eq!(sub_55e450_state(2, 63, 0), None);
        assert_eq!(sub_55e450_state(8, 0, 0), None);
    }

    #[test]
    fn sub_472780_category_boundaries() {
        use CarCategory472780::*;
        assert_eq!(sub_472780_category(true, 0), Resolved);
        assert_eq!(sub_472780_category(false, 49), Empty);
        assert_eq!(sub_472780_category(false, 50), Range50To499);
        assert_eq!(sub_472780_category(false, 499), Range50To499);
        assert_eq!(sub_472780_category(false, 500), Range500To599);
        assert_eq!(sub_472780_category(false, 599), Range500To599);
        assert_eq!(sub_472780_category(false, 600), Empty);
        assert_eq!(sub_472780_category(false, -1), Empty);
    }

    #[test]
    fn sub_4728b0_472920_473030_472ea0_offsets() {
        assert_eq!(sub_4728b0(0x1000), 0x1000 + 940);
        assert_eq!(sub_472920(0x1000), 0x1000 + 796);
        assert_eq!(sub_4728b0(u32::MAX), 939);
        let mut block = [0u8; 900];
        block[896..900].copy_from_slice(&0xdead_beefu32.to_le_bytes());
        assert_eq!(sub_473030(&block), 0xdead_beef);
        block[888..892].copy_from_slice(&0x1234_5691u32.to_le_bytes());
        let head: &[u8; 892] = block[..892].try_into().expect("892-byte prefix");
        assert_eq!(sub_472ea0(head), 0x10);
        block[888..892].copy_from_slice(&0x1234_5681u32.to_le_bytes());
        let head: &[u8; 892] = block[..892].try_into().expect("892-byte prefix");
        assert_eq!(sub_472ea0(head), 0);
    }

    #[test]
    fn sub_403af0_gate_conditions() {
        let ratio = 1.5f64;
        assert!(sub_403af0_gate(1, 0, 0, 0.5, 0.0, ratio));
        assert!(sub_403af0_gate(1, 1, 0, 1.0, 2.0, ratio));
        assert!(!sub_403af0_gate(1, 1, 0, 1.0, 1.5, ratio));
        assert!(!sub_403af0_gate(0, 1, 0, 0.5, 0.0, ratio));
        assert!(!sub_403af0_gate(1, -1, 0, 0.5, 0.0, ratio));
        assert!(!sub_403af0_gate(1, 1, 4, 0.5, 0.0, ratio));
    }

    #[test]
    fn sub_417bc0_flag_bits_and_speed() {
        let fields = sub_417bc0_flag_fields(0x8120);
        assert_eq!(fields.at_1296, 0x4120_0000);
        assert_eq!(fields.at_1300, 0);
        assert_eq!(fields.at_1107, 2);
        assert_eq!(fields.at_1105, 0);
        let fields = sub_417bc0_flag_fields(0x0050);
        assert_eq!(fields.at_1296, 0);
        assert_eq!(fields.at_1300, 0x4120_0000);
        assert_eq!(fields.at_1105, 0xff);
        assert_eq!(fields.at_1107, 0);
        assert_eq!(
            sub_417bc0_flag_fields(0x0010),
            Flags417bc0 {
                at_1296: 0,
                at_1300: 0,
                at_1107: 0,
                at_1105: 0xff
            }
        );
        assert_eq!(sub_417bc0_speed(2.0, 0.5, 4.0, 1.0), 4);
        assert_eq!(sub_417bc0_speed(2.0, 0.5, 1.0, 10.5), 10);
        assert_eq!(sub_417bc0_speed(0.0, 0.0, 0.0, 10.5), 10);
    }

    #[test]
    fn sub_448e60_boundary_predicates() {
        assert!(!sub_448e60_takes_reset(0.8, 0.5, 0.5, 7, 0, 0.1));
        assert!(sub_448e60_takes_reset(0.75, 0.5, 0.5, 7, 0, 0.1));
        assert!(!sub_448e60_takes_reset(0.750_001, 0.5, 0.5, 7, 0, 0.1));
        assert!(sub_448e60_takes_reset(0.8, 1.0, 0.5, 7, 0, 0.1));
        assert!(sub_448e60_takes_reset(0.8, 0.5, 1.0, 7, 0, 0.1));
        assert!(sub_448e60_takes_reset(0.8, 0.5, 0.5, 14, 0, 0.1));
        assert!(sub_448e60_takes_reset(0.8, 0.5, 0.5, 0, 0, 0.1));
        assert!(sub_448e60_takes_reset(0.8, 0.5, 0.5, 7, 6, 0.1));
        assert!(!sub_448e60_takes_reset(0.8, 0.5, 0.5, 7, 5, 0.1));
        assert!(sub_448e60_takes_reset(0.8, 0.5, 0.5, 7, 0, 0.600_000_02));
    }

    #[test]
    fn sub_44bb90_counters_and_action_gate() {
        let (mut mask, mut count) = (0x10u32, 0i32);
        sub_44bb90_advance(&mut mask, &mut count, 1);
        assert_eq!((mask, count), (0x10, 1));
        sub_44bb90_advance(&mut mask, &mut count, 0);
        assert_eq!((mask, count), (0, 0));
        let (mut mask, mut count) = (0x10u32, 2i32);
        sub_44bb90_advance(&mut mask, &mut count, 3);
        assert_eq!((mask, count), (0x10, 3));
        assert!(sub_44bb90_should_apply(0x10, 2, 0, 1.0, 0.5));
        assert!(!sub_44bb90_should_apply(0x10, 3, 0, 1.0, 0.5));
        assert!(!sub_44bb90_should_apply(0, 2, 0, 1.0, 0.5));
        assert!(!sub_44bb90_should_apply(0x10, 2, 1, 1.0, 0.5));
        assert!(!sub_44bb90_should_apply(0x10, 2, 0, 0.5, 0.5));
    }

    #[test]
    fn sub_5226d0_lookup_requires_presence_and_key() {
        let entries = [
            ArtCacheEntry5226d0 {
                present: false,
                key: 7,
                value: 70,
            },
            ArtCacheEntry5226d0 {
                present: true,
                key: 8,
                value: 80,
            },
            ArtCacheEntry5226d0 {
                present: true,
                key: 9,
                value: 90,
            },
        ];
        assert_eq!(sub_5226d0_lookup(&entries, 7), None);
        assert_eq!(sub_5226d0_lookup(&entries, 8), Some(80));
        assert_eq!(sub_5226d0_lookup(&entries, 9), Some(90));
        assert_eq!(sub_5226d0_lookup(&entries, 10), None);
        assert_eq!(sub_5226d0_lookup(&[], 0), None);
    }

    #[test]
    fn sub_46c900_follows_until_the_zero_node() {
        let next = |node: u32| match node {
            3 => 7,
            7 => 11,
            11 => 0,
            other => other.wrapping_add(1),
        };
        assert_eq!(sub_46c900_follow(3, next), 0);
        assert_eq!(sub_46c900_follow(0, next), 0);
        let mut visited = Vec::new();
        let end = sub_46c900_follow(3, |node| {
            visited.push(node);
            if node == 3 {
                7
            } else {
                0
            }
        });
        assert_eq!(end, 0);
        assert_eq!(visited, vec![3, 7]);
    }

    #[test]
    fn sub_55b0a0_already_running_is_error_183() {
        assert!(!sub_55b0a0_already_running(0));
        assert!(!sub_55b0a0_already_running(182));
        assert!(sub_55b0a0_already_running(183));
        assert!(!sub_55b0a0_already_running(184));
    }

    #[test]
    fn sub_55b3a0_format_variant_and_stride() {
        assert_eq!(sub_55b3a0_variant(8), Some(0));
        assert_eq!(sub_55b3a0_variant(7), Some(1));
        assert_eq!(sub_55b3a0_variant(6), None);
        assert_eq!(sub_55b3a0_variant(9), None);
        assert_eq!(sub_55b3a0_stride(16, 3), 6);
        assert_eq!(sub_55b3a0_stride(16, 1), 2);
        assert_eq!(sub_55b3a0_stride(-16, 3), -6);
        assert_eq!(sub_55b3a0_stride(1, 7), 0);
    }

    #[test]
    fn sub_47db80_orders_and_returns_the_colours() {
        assert_eq!(sub_47db80_colors(0x1234_5678), [0xff00_0000, 0x1234_5678]);
        assert_eq!(sub_47db80_colors(0), [0xff00_0000, 0]);
        assert_eq!(sub_47db80_colors(0xffff_ffff), [0xff00_0000, 0xffff_ffff]);
    }
}
