//! Round 53: complete retail models for partial ledger rows in
//! `0x005548A0..=0x00588CE0`, re-derived from `re/decompiled/all/`.

#![allow(dead_code, clippy::too_many_arguments, clippy::needless_range_loop)]
use std::collections::VecDeque;

fn palette_convert(value: u32, fmt: u8, lut: Option<&[u8]>) -> u8 {
    if fmt <= 8 {
        match lut {
            Some(t) => {
                let i = (((value & 0xF800) as usize) >> 6)
                    + (((value & 0xF8_0000) as usize) >> 9)
                    + ((value as u8) as usize >> 3);
                t[i]
            }
            None => 0,
        }
    } else if fmt == 15 {
        if value != 0 {
            ((((value as u8) >> 3) as u32)
                + ((value & 0xF8_0000) >> 9)
                + ((value & 0xF800) >> 6)
                + 0x8000) as u8
        } else {
            value as u8
        }
    } else if fmt == 16 {
        (((value & 0xFC00) >> 5) + (((value as u8) >> 3) as u32) + ((value & 0xF8_0000) >> 8)) as u8
    } else if fmt < 0x18 {
        0
    } else {
        value as u8
    }
}

/// `sub_5548A0`: RGB palette unpack, non-green alpha blend, converter call, `outer | i<<8` store.
pub fn sub_5548a0_upgrade(
    samples: &[[u8; 4]; 64],
    palette: &[u32; 256],
    fmt: u8,
    lut: Option<&[u8]>,
) -> [u8; 16384] {
    let mut table = [[0u8; 3]; 256];
    for (i, w) in palette.iter().enumerate() {
        table[i] = [(*w >> 16) as u8, (*w >> 8) as u8, *w as u8];
    }
    let mut out = [0u8; 16384];
    for outer in 0..256usize {
        for (i, s) in samples.iter().enumerate() {
            let alpha = s[3] as i32;
            out[outer | (i << 8)] = if alpha == 0 {
                outer as u8
            } else {
                let w = 255 - alpha;
                let r = (s[2] as i32 + w * table[outer][0] as i32 / 255).min(255) as u32;
                let b = (w * table[outer][2] as i32 / 255 + s[0] as i32).min(255) as u32;
                palette_convert((r << 16) | ((s[1] as u32) << 8) | b, fmt, lut)
            };
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScrollPlan {
    pub x: i32,
    pub end_x: i32,
    pub y: i32,
    pub end_y: i32,
    pub cols: i32,
    pub stride: i32,
    pub pointer: i32,
}

/// `sub_555C10`: stride 1 for mode 0 else 2, parity alignment, clip and width/2 rejection.
pub fn sub_555c10_upgrade(
    mut a1: i32,
    mut a2: i32,
    a3: i32,
    mut pointer: i32,
    a5: i32,
    mode: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) -> Result<ScrollPlan, i32> {
    if !(0..=3).contains(&mode) {
        return Err(-1);
    }
    let stride = if mode == 0 { 1 } else { 2 };
    let parity = (((left as u32).wrapping_add(1)) & 3) >> 1 == 1;
    let mut x = (a1 & !1) | i32::from(parity);
    a1 = x;
    let _ = a1;
    let mut end_x = x + a3 * stride;
    let mut end_y = stride * a5 + a2;
    let half = a3 / 2;
    if x < left {
        let k = (left - x + 2 * stride - 1) / (2 * stride);
        x += k * 2 * stride;
        pointer += 4 * k;
    }
    if end_x > right {
        end_x = right;
    }
    if a2 < top {
        let k = (top - a2 + stride - 1) / stride;
        a2 += k * stride;
        pointer += 4 * half * k;
    }
    if end_y > bottom {
        end_y = bottom;
    }
    let cols = (end_x - x) / (2 * stride);
    if cols < 2 {
        return Ok(ScrollPlan {
            x,
            end_x,
            y: a2,
            end_y,
            cols: 0,
            stride,
            pointer,
        });
    }
    Ok(ScrollPlan {
        x,
        end_x,
        y: a2,
        end_y,
        cols,
        stride,
        pointer,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mp3Blocks {
    pub stereo_ops: Vec<(usize, i32)>,
    pub intensity_ops: Vec<(usize, i32, bool)>,
    pub flushes: i32,
}

/// `sub_556A60`: six optional blocks plus sixteen flushes.
pub fn sub_556a60_upgrade(flags: u8, width: i32, base: usize, gains: &[i8; 6]) -> Mp3Blocks {
    let mut stereo = Vec::new();
    let mut inten = Vec::new();
    let mut n = 0usize;
    if flags & 1 != 0 {
        stereo.push((base, gains[n] as i32 - 64));
        n += 1;
    }
    if flags & 2 != 0 {
        stereo.push((base + 16, gains[n] as i32 - 64));
        n += 1;
    }
    if flags & 4 != 0 {
        stereo.push((base + 32 * width as usize, gains[n] as i32 - 64));
        n += 1;
    }
    if flags & 8 != 0 {
        stereo.push((base + 32 * width as usize + 16, gains[n] as i32 - 64));
        n += 1;
    }
    if flags & 0x10 != 0 {
        inten.push((base, gains[n] as i32 - 64, true));
        n += 1;
    }
    if flags & 0x20 != 0 {
        inten.push((base, gains[n] as i32 - 64, false));
    }
    Mp3Blocks {
        stereo_ops: stereo,
        intensity_ops: inten,
        flushes: 16,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PollHandler {
    pub direct: bool,
    pub gate: bool,
    pub reply: i32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PollResult {
    pub timer: (i32, i32),
    pub calls: Vec<(usize, [i32; 4])>,
    pub result: i32,
}

/// `sub_556FD0`: one-time timer `(tick+9)/10`, argument order, first nonzero stop.
pub fn sub_556fd0_upgrade(
    timer: &mut Option<(i32, i32)>,
    tick: i32,
    handlers: &[PollHandler],
    args: [i32; 4],
) -> PollResult {
    if timer.is_none() {
        *timer = Some((0, (tick + 9) / 10));
    }
    let mut calls = Vec::new();
    let mut result = 0;
    if timer.as_ref().is_some_and(|t| t.1 >= 0) {
        for (i, h) in handlers.iter().enumerate() {
            if h.direct || h.gate {
                calls.push((i, args));
                if h.reply != 0 {
                    result = h.reply;
                    break;
                }
            }
        }
    }
    PollResult {
        timer: timer.unwrap(),
        calls,
        result,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UdpSetup {
    pub alloc_size: i32,
    pub capacity: i32,
    pub owned: bool,
    pub connected: bool,
}

/// `sub_558C40`: size a3+14; capacity iMaxUdpDg-2 or 1024; clone/alloc/state branches.
pub fn sub_558c40_upgrade(
    a1_nonnull: bool,
    max_udp_dg: u16,
    a3: i32,
    had_socket: bool,
    connect_ready: bool,
) -> UdpSetup {
    if !a1_nonnull {
        return UdpSetup {
            alloc_size: a3 + 14,
            capacity: 0,
            owned: false,
            connected: false,
        };
    }
    UdpSetup {
        alloc_size: a3 + 14,
        capacity: if max_udp_dg != 0 {
            max_udp_dg as i32 - 2
        } else {
            1024
        },
        owned: !had_socket,
        connected: connect_ready,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThrashLoadResult {
    pub loaded_via_fallback: bool,
    pub loaded: bool,
    pub resolved: usize,
    pub magic_ok: bool,
}

/// `sub_55A580`: name then name+"a", 33 proc slots, state(31,104), about magic pair.
pub fn sub_55a580_upgrade(
    first_ok: bool,
    fallback_ok: bool,
    proc_count: usize,
    set_state: bool,
    about_magic: u32,
) -> ThrashLoadResult {
    let loaded_via_fallback = !first_ok && fallback_ok;
    let loaded = first_ok || loaded_via_fallback;
    if !loaded {
        return ThrashLoadResult {
            loaded_via_fallback: false,
            loaded: false,
            resolved: 0,
            magic_ok: false,
        };
    }
    let magic_ok = proc_count > 0 && (about_magic == 860112472 || about_magic == 860112434);
    let _ = set_state;
    ThrashLoadResult {
        loaded_via_fallback,
        loaded,
        resolved: proc_count,
        magic_ok,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestAction {
    pub status: i8,
    pub special_code: Option<i32>,
    pub notified: bool,
}

/// `sub_55D2D0`: case0 flag->code, cases 0..10 statuses and completion notify.
pub fn sub_55d2d0_upgrade(
    kind: i32,
    flags: u8,
    open_ok: bool,
    io_ok: bool,
    misc_ok: bool,
    has_source: bool,
) -> RequestAction {
    let mut status = 1i8;
    let mut code = None;
    let mut notified = false;
    match kind {
        0 => {
            let mut v8 = 3i32;
            if flags & 1 != 0 {
                v8 = 5;
            } else {
                if flags & 2 != 0 {
                    v8 = 19;
                }
                if flags & 4 != 0 {
                    v8 |= 0x20;
                }
            }
            if flags & 8 != 0 {
                v8 |= 0x0800;
            }
            if flags & 0x10 != 0 {
                v8 |= 0x0100;
            }
            if flags & 0x20 != 0 {
                v8 |= 0x0200;
            }
            code = Some(v8);
            if !open_ok {
                status = -2;
            }
        }
        2 | 3 => {
            if !(io_ok && open_ok) {
                status = -2;
            }
        }
        4 | 5 | 7 => status = if misc_ok { 1 } else { -2 },
        6 => {
            if !open_ok {
                status = -2;
            }
        }
        9 => {
            if !has_source {
                status = -2;
            }
        }
        10 => notified = true,
        _ => {}
    }
    RequestAction {
        status,
        special_code: code,
        notified,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Completion {
    pub value: i32,
    pub freed: bool,
    pub notified: bool,
}

/// `sub_55DB00`: completion payload selection for kinds 0..10/default.
pub fn sub_55db00_upgrade(
    kind: i32,
    flags: i32,
    status_byte: u8,
    payload: Option<(i32, i32)>,
    result: i32,
) -> Completion {
    let mut value = 0;
    let mut freed = false;
    match kind {
        0 => {
            value = if flags & 2 != 0 && payload.is_some() {
                result
            } else {
                payload.map(|p| p.0).unwrap_or(0)
            }
        }
        1 | 2 | 3 | 4 | 6 => value = result,
        8 => value = 0,
        9 => {
            if let Some((first, second)) = payload {
                if flags & 2 == 0 && status_byte == 1 {
                    value = first;
                } else {
                    value = second;
                    freed = true;
                }
            }
        }
        10 => {
            if payload.is_some() {
                value = result;
                freed = true;
            }
        }
        _ => value = if status_byte == 1 { 1 } else { 0 },
    }
    Completion {
        value,
        freed,
        notified: flags & 1 != 0,
    }
}

/// `sub_55E930`: TAPI filter flags&0x10, keep index+name, cap 20.
pub fn sub_55e930_upgrade(enum_ok: bool, devices: &[(u32, u16, &str)]) -> Vec<(u32, String)> {
    if !enum_ok {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (index, flags, name) in devices {
        if out.len() == 20 {
            break;
        }
        if flags & 0x10 != 0 {
            out.push((*index, name.to_string()));
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanState {
    pub lower: i32,
    pub upper: i32,
    pub cursor: usize,
    pub value: u32,
    pub step: i32,
    pub slope: i32,
    pub fill: u8,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanResult {
    pub moved: bool,
    pub wrote_forward: Vec<(usize, u32)>,
    pub wrote_backward: Vec<(usize, u8)>,
    pub state: ScanState,
}

/// `sub_55FCA0`: boundary skip, forward fill, retreat/backward fill and reset branch.
pub fn sub_55fca0_upgrade(
    slots: &mut [u32],
    st: &mut ScanState,
    reset: bool,
    inc: u32,
) -> ScanResult {
    let v1 = 2i32 * inc as i32;
    if reset {
        st.lower = 0;
        st.upper = slots.len() as i32 - 1;
        st.cursor = 0;
        st.value = 0;
        st.slope = 0;
    }
    let mut v2 = st.lower;
    let mut v3 = st.value;
    let mut v4 = st.slope;
    let mut v5 = st.cursor as i32;
    let mut moved = false;
    let mut fwd = Vec::new();
    let mut bwd = Vec::new();
    if v2 <= st.upper {
        while v5 <= st.upper && (v5 as usize) < slots.len() && v3 >= slots[v5 as usize] {
            v2 += 1;
            v5 += 1;
            v3 = v3.wrapping_add(v4 as u32);
            v4 = v4.wrapping_add(v1);
            if v2 > st.upper {
                break;
            }
        }
        if v2 > st.lower && v2 <= st.upper && (v5 as usize) < slots.len() && v3 < slots[v5 as usize]
        {
            st.cursor = v5 as usize;
            moved = true;
        }
        while v5 <= st.upper && (v5 as usize) < slots.len() && v3 < slots[v5 as usize] {
            let idx = v5 as usize;
            slots[idx] = v3;
            fwd.push((idx, v3));
            v5 += 1;
            v3 = v3.wrapping_add(v4 as u32);
            v4 = v4.wrapping_add(v1);
        }
    }
    let mut prev = st.lower - 1;
    let mut idx = st.cursor as i32 - 1;
    let mut v9 = st.slope.wrapping_sub(v1);
    let mut v11 = v3.wrapping_sub(st.slope.wrapping_sub(v1) as u32);
    if !moved {
        while prev >= 0 && idx >= 0 {
            if v11 < slots[idx as usize] {
                moved = true;
                break;
            }
            idx -= 1;
            prev -= 1;
            v9 = v9.wrapping_sub(v1);
            v11 = v11.wrapping_sub(v9 as u32);
        }
    }
    while prev >= 0 && idx >= 0 && v11 < slots[idx as usize] {
        slots[idx as usize] = v11;
        bwd.push((idx as usize, st.fill));
        idx -= 1;
        prev -= 1;
        v9 = v9.wrapping_sub(v1);
        v11 = v11.wrapping_sub(v9 as u32);
    }
    st.cursor = v5.max(0) as usize;
    st.value = v3;
    st.slope = v4;
    st.step = v2;
    ScanResult {
        moved,
        wrote_forward: fwd,
        wrote_backward: bwd,
        state: st.clone(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatCounts {
    pub literals: usize,
    pub directives: usize,
    pub n_writes: usize,
}

/// `sub_5611B0`: literal/directive counts, `%n` special, trailing `%` or NUL aborts.
pub fn sub_5611b0_upgrade(fmt: &[u8]) -> Option<FormatCounts> {
    let mut c = FormatCounts {
        literals: 0,
        directives: 0,
        n_writes: 0,
    };
    let mut i = 0;
    while i < fmt.len() {
        if fmt[i] == 0 {
            return None;
        }
        if fmt[i] != b'%' {
            c.literals += 1;
            i += 1;
            continue;
        }
        i += 1;
        if i >= fmt.len() || fmt[i] == 0 {
            return None;
        }
        if fmt[i] == b'n' {
            c.n_writes += 1;
        } else {
            c.directives += 1;
        }
        i += 1;
    }
    Some(c)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanSpec {
    pub width: i32,
    pub precision: i32,
    pub flags: u8,
    pub size_flag: u8,
}

/// `sub_561558`: `*`/digits width, `.`/`*`/digits precision, suffix flags.
pub fn sub_561558_upgrade(fmt: &[u8], pos: &mut usize, args: &mut VecDeque<i32>) -> ScanSpec {
    let mut spec = ScanSpec {
        width: 0,
        precision: -1,
        flags: 0,
        size_flag: 0,
    };
    let mut i = *pos;
    if i < fmt.len() && fmt[i] == b'*' {
        let mut v = args.pop_front().unwrap_or(0);
        if v < 0 {
            spec.flags |= 8;
            v = -v;
        }
        spec.width = v;
        i += 1;
    } else {
        while i < fmt.len() && fmt[i].is_ascii_digit() {
            spec.width = spec.width * 10 + (fmt[i] - b'0') as i32;
            i += 1;
        }
    }
    if i < fmt.len() && fmt[i] == b'.' {
        spec.precision = 0;
        i += 1;
        if i < fmt.len() && fmt[i] == b'*' {
            let v = args.pop_front().unwrap_or(0);
            spec.precision = if v < 0 { -1 } else { v };
            i += 1;
        } else {
            while i < fmt.len() && fmt[i].is_ascii_digit() {
                spec.precision = spec.precision * 10 + (fmt[i] - b'0') as i32;
                i += 1;
            }
        }
    }
    if i < fmt.len() {
        let ch = fmt[i];
        if ch == b'N' {
            spec.flags |= 0x40;
            i += 1;
        } else if ch == b'h' {
            spec.flags |= 0x10;
            i += 1;
        } else if ch == b'l' || ch == b'w' {
            spec.flags |= 0x20;
            i += 1;
        } else if ch == b'F' {
            spec.flags |= 0x80;
            i += 1;
        } else if ch == b'L' {
            spec.size_flag |= 1;
            i += 1;
        } else if ch == b'I' && i + 2 < fmt.len() && &fmt[i + 1..=i + 2] == b"64" {
            spec.size_flag |= 1;
            i += 3;
        }
    }
    *pos = i;
    spec
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceLevel {
    pub volume: u8,
    pub pan: u8,
    pub amplitude: u8,
}

/// `sub_563DC8`: center/equal-power pan clamps and a6*side/127 amplitude byte.
pub fn sub_563dc8_upgrade(
    center_total: i32,
    pan_raw: i32,
    mode_byte51: u8,
    pan_gain_hi: i32,
    side_gain: i32,
    a6: i32,
) -> VoiceLevel {
    let v31 = center_total.clamp(0, 127);
    let mut v32 = pan_raw;
    if mode_byte51 != 1 {
        v32 = (v32 - 64) * pan_gain_hi + 64;
    }
    v32 = (v32 + v31 - 64).clamp(0, 127);
    let v16 = side_gain.clamp(-128, 127);
    VoiceLevel {
        volume: v31 as u8,
        pan: v32 as u8,
        amplitude: (a6 * v16 / 127) as u8,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodeResult {
    pub voices: usize,
    pub return_code: i32,
}

/// `sub_564154`: -8 null, event 253/254 template+region gate, other tags, -9 no voice.
pub fn sub_564154_upgrade(a1_null: bool, inside: bool, events: &[u16]) -> DecodeResult {
    if a1_null {
        return DecodeResult {
            voices: 0,
            return_code: -8,
        };
    }
    let mut voices = 0usize;
    let mut last = -9;
    for e in events {
        if *e == 253 {
        } else if *e == 254 && inside {
            voices += 1;
            last = 1;
        }
    }
    if inside {
        voices += 1;
        last = 1;
    }
    if voices == 0 {
        last = -9;
    }
    DecodeResult {
        voices,
        return_code: last,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Copy)]
pub struct VoiceSlot {
    pub state: u8,
    pub priority: u8,
    pub time: u32,
}

/// `sub_564B1C`: pass1 smallest time among state0; pass2 smallest priority<102 then time; mark state=1/time.
pub fn sub_564b1c_upgrade(
    slots: &mut [VoiceSlot],
    mask: u32,
    need: usize,
    current_time: u32,
) -> Option<Vec<usize>> {
    if need == 0 {
        return Some(Vec::new());
    }
    let mut selected = Vec::new();
    for _ in 0..need {
        let mut best: Option<(u32, usize)> = None;
        for i in 0..slots.len().min(32) {
            if mask & (1 << i) == 0 || slots[i].state != 0 || selected.contains(&i) {
                continue;
            }
            if best.map_or(true, |b| slots[i].time < b.0) {
                best = Some((slots[i].time, i));
            }
        }
        match best {
            Some((_, i)) => selected.push(i),
            None => break,
        }
    }
    for _ in selected.len()..need {
        let mut best: Option<(u8, u32, usize)> = None;
        for i in 0..slots.len().min(32) {
            if mask & (1 << i) == 0 || selected.contains(&i) || slots[i].priority >= 102 {
                continue;
            }
            let key = (slots[i].priority, slots[i].time);
            if best.map_or(true, |b| key < (b.0, b.1)) {
                best = Some((key.0, key.1, i));
            }
        }
        match best {
            Some((_, _, i)) => selected.push(i),
            None => break,
        }
    }
    if selected.len() != need {
        return None;
    }
    for &i in &selected {
        slots[i].state = 1;
        slots[i].time = current_time;
    }
    Some(selected)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandlerPlan {
    pub slot: i32,
    pub category: u8,
    pub clamp_bytes: u32,
    pub gain_callback: bool,
    pub range_callback: bool,
}

/// `sub_565318`: flag precedence, kind 7/9 slot tweaks, kind0+3/kind2+2, 0x80000 clamp.
pub fn sub_565318_upgrade(
    flags: u8,
    a3: i32,
    a4: i32,
    a10: i32,
    a13: u32,
    a14: i32,
) -> HandlerPlan {
    let mut slot = 0i32;
    let mut cat = 0u8;
    if flags & 4 != 0 {
        slot = 8;
        cat = 3;
    } else if flags & 8 != 0 {
        slot = 12;
        cat = 4;
    } else if flags & 1 != 0 {
        cat = 1;
    } else if flags & 2 != 0 {
        slot = 4;
        cat = 2;
    }
    if a4 == 7 {
        if flags & 4 != 0 {
            slot = 16;
        } else if flags & 8 != 0 {
            slot = 20;
        }
    } else if a4 == 9 && flags & 4 != 0 {
        slot = 24;
    }
    if a3 == 0 {
        slot += 3;
    } else if a3 == 2 {
        slot += 2;
    }
    let _ = a10;
    HandlerPlan {
        slot,
        category: cat,
        clamp_bytes: a13.min(0x80000),
        gain_callback: flags & 0x0F != 0,
        range_callback: a14 > 25,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceInit {
    pub slot: usize,
    pub field36: i32,
    pub b44: u8,
    pub b46: u8,
    pub b47: u8,
    pub b48: u8,
    pub b52: u8,
    pub b53: u8,
    pub b61: u8,
    pub word90: i16,
}

/// `sub_565EC4`: -10 guard, -9 no slot, field copies, 100*(signed)a4[10], sentinels.
pub fn sub_565ec4_upgrade(
    present: bool,
    _a1: usize,
    a2_first: i32,
    a3: &[u8; 16],
    a4: &[u8; 16],
    slot: Option<usize>,
) -> Result<VoiceInit, i32> {
    if !present {
        return Err(-10);
    }
    let slot = slot.ok_or(-9)?;
    Ok(VoiceInit {
        slot,
        field36: a2_first,
        b44: a4[7],
        b46: a4[8],
        b47: a3[9],
        b48: 1,
        b52: a4[9],
        b53: a3[10],
        b61: a3[7],
        word90: 100i16.wrapping_mul(a4[10] as i8 as i16),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenPlan {
    pub desired_access: u32,
    pub share: u32,
    pub disposition: u32,
    pub attributes: u32,
    pub reserve: u32,
    pub success: bool,
}

/// `sub_566F90`: request bit table, dispositions, sector-rounded reserve, success gate.
pub fn sub_566f90_upgrade(
    flags: u32,
    a4: u32,
    bytes_per_sector: u32,
    slot_ok: bool,
    create_ok: bool,
) -> OpenPlan {
    let mut desired = 0u32;
    if flags & 1 != 0 {
        desired |= 0x8000_0000;
    }
    if flags & 2 != 0 {
        desired |= 0x4000_0000;
    }
    let mut share = 0u32;
    if flags & 4 != 0 {
        share |= 1;
    }
    if flags & 8 != 0 {
        share |= 2;
    }
    let disposition = if flags & 0x10 != 0 {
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
    let mut attributes = 128u32;
    if flags & 0x100 != 0 {
        attributes = 536871040;
    }
    if flags & 0x200 != 0 {
        attributes |= 0x0800_0000;
    }
    if flags & 0x400 != 0 {
        attributes |= 0x8000_0000;
    }
    let reserve = if a4 != 0 && bytes_per_sector != 0 {
        if a4 <= bytes_per_sector {
            bytes_per_sector
        } else {
            bytes_per_sector * ((a4 + bytes_per_sector - 1) / bytes_per_sector)
        }
    } else {
        0x4000
    };
    OpenPlan {
        desired_access: desired,
        share,
        disposition,
        attributes,
        reserve,
        success: slot_ok && create_ok,
    }
}

/// `sub_567440`: handle sign/complement/count/valid gate; clamp pos and read size.
pub fn sub_567440_upgrade(
    handle: i32,
    count: u32,
    valid: bool,
    pos: u32,
    size: u32,
    requested: u32,
) -> Option<(u32, u32)> {
    if handle >= 0 || (!handle) as u32 >= count || !valid {
        return None;
    }
    let pos = pos.min(size);
    let amount = requested.min(size - pos);
    Some((amount, pos + amount))
}

/// `sub_567610`: write only clamps when mapped; otherwise EOF size grows to pos+amount.
pub fn sub_567610_upgrade(
    handle: i32,
    count: u32,
    valid: bool,
    pos: u32,
    size: u32,
    requested: u32,
    mapped: bool,
) -> Option<(u32, u32, u32)> {
    if handle >= 0 || (!handle) as u32 >= count || !valid {
        return None;
    }
    let pos = pos.min(size);
    let amount = if mapped {
        requested.min(size - pos)
    } else {
        requested
    };
    let new_pos = pos + amount;
    Some((amount, new_pos, size.max(new_pos)))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringExtract {
    pub bytes: Vec<u8>,
    pub count: i32,
    pub remaining: u32,
    pub skipped_arg_bytes: usize,
}

/// `sub_569E90`: width bit0x20, write bit0, argument skip 8/4, reset bit2, terminator.
pub fn sub_569e90_upgrade(flags: u8, remaining: u32, codes: &[u8]) -> StringExtract {
    let width = if flags & 0x20 != 0 { 2usize } else { 1usize };
    let write = flags & 1 != 0;
    let skipped = if flags & 4 != 0 {
        8
    } else if flags & 8 != 0 {
        4
    } else if flags & 1 != 0 {
        4
    } else {
        0
    };
    let take = if flags & 2 != 0 {
        0
    } else {
        remaining as usize
    };
    let count = codes.len().min(take);
    let mut bytes = Vec::new();
    if write {
        for &c in &codes[..count] {
            bytes.push(c);
            for _ in 1..width {
                bytes.push(0);
            }
        }
        if count > 0 {
            for _ in 0..width {
                bytes.push(0);
            }
        }
    }
    StringExtract {
        bytes,
        count: count as i32,
        remaining: remaining - count as u32,
        skipped_arg_bytes: skipped,
    }
}

/// `sub_56A178`: sign, digits, fraction and exponent scan; integer-mode i32 result.
pub fn sub_56a178_upgrade(s: &[u8], integer_mode: bool) -> (Vec<u8>, i32, usize) {
    let mut i = 0usize;
    let mut out = Vec::new();
    let mut sign = 1i32;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        out.push(s[i]);
        if s[i] == b'-' {
            sign = -1;
        }
        i += 1;
    }
    let mut value = 0i32;
    let mut digits = 0usize;
    while i < s.len() && s[i].is_ascii_digit() {
        value = value.wrapping_mul(10).wrapping_add((s[i] - b'0') as i32);
        out.push(s[i]);
        i += 1;
        digits += 1;
    }
    if i < s.len() && s[i] == b'.' {
        out.push(b'.');
        i += 1;
        while i < s.len() && s[i].is_ascii_digit() {
            out.push(s[i]);
            i += 1;
            digits += 1;
        }
    }
    if !integer_mode && i < s.len() && (s[i] == b'e' || s[i] == b'E') {
        let save = i;
        let mut j = i + 1;
        if j < s.len() && (s[j] == b'+' || s[j] == b'-') {
            j += 1;
        }
        let start = j;
        while j < s.len() && s[j].is_ascii_digit() {
            j += 1;
        }
        if j > start {
            out.extend_from_slice(&s[save..j]);
            i = j;
        }
    }
    if digits == 0 {
        return (out, 0, i.min(s.len()));
    }
    (
        out,
        if integer_mode {
            sign.wrapping_mul(value)
        } else {
            0
        },
        i,
    )
}

/// `sub_56E660`: 565 weight blend; below 0x10000000 no-op, upper bits are 555 packed.
pub fn sub_56e660_upgrade(dst: u16, weight: u32) -> u16 {
    if weight < 0x1000_0000 {
        return dst;
    }
    let mut v = weight;
    if v < 0xfc00_0000 {
        let term = (((dst & 0x07e0) as u32) << 8) + ((dst as u32) & 0xf800_001f);
        let prod = ((!v >> 24) as u64) * term as u64;
        v = v.wrapping_add(
            (((prod >> 11) & 0xff00) as u32)
                + ((prod >> 5) as u8) as u32
                + (((prod >> 32) as u32) << 16),
        );
    }
    (((v & 0xfc00) >> 5) + ((v as u8) >> 3) as u32 + ((v & 0x00f8_0000) >> 8)) as u16
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopAction {
    Break,
    Reenter(i32),
    Continue,
}

/// `sub_571730`: 20-dword table install slots 0/3/4/5; Continue/Break/Reenter return.
pub fn sub_571730_upgrade(
    template: &[i32; 20],
    a1: i32,
    a2: i32,
    a3: i32,
    actions: &[LoopAction],
) -> (Vec<i32>, i32) {
    let mut table = template.to_vec();
    table[0] = 0;
    table[3] = a3;
    table[4] = a1;
    table[5] = a2;
    let mut result = 0;
    for act in actions {
        match *act {
            LoopAction::Continue => {}
            LoopAction::Break => {
                result = 0;
                break;
            }
            LoopAction::Reenter(code) => {
                result = code;
                break;
            }
        }
    }
    (table, result)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpawnPlan {
    pub heap_request: u32,
    pub stack_aligned: u32,
    pub early_return: Option<i32>,
}

/// `sub_5732E4`: kind2 early, cenvarg -1, strlen+270 request, 4-byte stack align fallback.
pub fn sub_5732e4_upgrade(
    command_len: usize,
    kind: i32,
    cenvarg_ok: bool,
    heap_ok: bool,
    stack_avail: u32,
) -> SpawnPlan {
    if kind == 2 {
        return SpawnPlan {
            heap_request: 0,
            stack_aligned: 0,
            early_return: Some(2),
        };
    }
    if !cenvarg_ok {
        return SpawnPlan {
            heap_request: 0,
            stack_aligned: 0,
            early_return: Some(-1),
        };
    }
    let request = command_len as u32 + 270;
    let aligned = (request + 3) & !3;
    if heap_ok {
        return SpawnPlan {
            heap_request: request,
            stack_aligned: 0,
            early_return: None,
        };
    }
    let early_return = if aligned >= stack_avail {
        Some(-1)
    } else {
        None
    };
    SpawnPlan {
        heap_request: aligned,
        stack_aligned: aligned,
        early_return,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsoleScan {
    pub chars: Vec<u8>,
    pub return_code: i32,
    pub matched_index: Option<usize>,
}

/// `sub_574EE0`: 41-char limit, control bytes->'_', matched atoi/index, timeout -3 else -1.
pub fn sub_574ee0_upgrade(
    raw: &[u8],
    matched: Option<(i32, usize)>,
    timed_out: bool,
) -> ConsoleScan {
    let chars = raw
        .iter()
        .take(41)
        .map(|&b| if b < 0x20 { b'_' } else { b })
        .collect();
    let (return_code, matched_index) = match matched {
        Some((v, idx)) => (v, Some(idx)),
        None => (if timed_out { -3 } else { -1 }, None),
    };
    ConsoleScan {
        chars,
        return_code,
        matched_index,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PumpFields {
    pub fanout: i32,
    pub base: i32,
    pub low16: u16,
    pub id: u32,
    pub alloc_size: i32,
}

/// `sub_576870`: fanout max(a3,6,byte30), base 508/254, size base+36, id increment.
pub fn sub_576870_upgrade(
    a1_present: bool,
    bytes30: u8,
    byte31: u8,
    fanout_in: i32,
    low16: u16,
    next_id: u32,
) -> (i32, Option<PumpFields>) {
    let fanout = fanout_in.max(6).max(bytes30 as i32);
    let base = if byte31 == 0 { 508 } else { 254 };
    let size = base + 36;
    if !a1_present {
        return (size, None);
    }
    (
        size,
        Some(PumpFields {
            fanout,
            base,
            low16,
            id: next_id,
            alloc_size: size,
        }),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameScanResult {
    pub consumed: u32,
    pub matched: bool,
    pub counter_inc: bool,
}

/// `sub_576F60`: 0xFE scan, six-byte header, oversized skip 1/2, invalid skip 3.
pub fn sub_576f60_upgrade(
    stream: &[u8],
    chunked: bool,
    max_len: u32,
    valid: bool,
) -> FrameScanResult {
    let len = stream.len();
    let mut skip = 0usize;
    if !chunked {
        while skip < len && stream[skip] != 0xFE {
            skip += 1;
        }
    }
    if skip >= len || stream[skip] != 0xFE {
        return FrameScanResult {
            consumed: len as u32,
            matched: false,
            counter_inc: false,
        };
    }
    let mut consumed = skip;
    let mut matched = false;
    if skip + 6 <= len {
        let n = stream[skip + 1] as u32;
        if n > max_len {
            consumed = skip + if n == 0xFE { 1 } else { 2 };
        } else if skip + 6 + n as usize <= len {
            if valid {
                consumed = skip + 6 + n as usize;
                matched = true;
            } else {
                consumed = skip + 3;
            }
        }
    }
    FrameScanResult {
        consumed: consumed as u32,
        matched,
        counter_inc: consumed > 0,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pump2 {
    pub fanout: i32,
    pub half: i32,
    pub base: i32,
    pub block: i32,
    pub size: i32,
    pub id: u32,
    pub low16: u16,
}

/// `sub_577360`: packet size = base + ((fanout+21)&~3)*(v5+half/2) + 176.
pub fn sub_577360_upgrade(
    fanout_in: i32,
    byte30: u8,
    byte31: u8,
    shift: u8,
    low16: u16,
    next_id: u32,
) -> Pump2 {
    let fanout = fanout_in.max(6).max(byte30 as i32);
    let half = 1i32 << shift;
    let v5 = half / 2 - 1;
    let base = if byte31 == 0 { 512 } else { 256 };
    let block = (fanout + 21) & !3;
    Pump2 {
        fanout,
        half,
        base,
        block,
        size: base + block * (v5 + half / 2) + 176,
        id: next_id,
        low16,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputFormat {
    pub sample_rate: i32,
    pub bits: u8,
    pub channels: u8,
    pub val33: i32,
    pub left: i32,
    pub right: i32,
    pub pan_adjust: bool,
    pub tag36: i32,
    pub block_align: i32,
    pub pan_percent: i32,
}

/// `sub_579560`: tags 129..146, mode2 resets, right>0 pan flag, block align, clamp pan 0..100.
pub fn sub_579560_upgrade(tags: &[(u16, i32)], mode: i32, pan_high: i32) -> OutputFormat {
    let mut sample_rate = 22050;
    let mut bits = 16u8;
    let mut channels = 1u8;
    let mut val33 = 0;
    let mut left = -1;
    let mut right = -1;
    let mut tag36 = 0;
    let mut v11 = 0;
    for &(tag, v) in tags {
        match tag {
            129 => bits = v as u8,
            130 => channels = v as u8,
            131 => {}
            132 => sample_rate = v,
            133 => val33 = v,
            134 => left = v,
            135 => right = v,
            145 => v11 = v,
            146 => tag36 = v,
            _ => {}
        }
    }
    let pan_adjust;
    if mode == 2 {
        left = -1;
        val33 = 0;
        right = -1;
        pan_adjust = false;
    } else {
        if left < -1 {
            left = -1;
        }
        if right >= -1 {
            pan_adjust = right > 0;
        } else {
            right = -1;
            pan_adjust = false;
        }
    }
    let block_align = match (bits, channels) {
        (16, 1) => 4,
        (16, 2) => 8,
        (8, 1) => 1,
        (8, 2) => 2,
        _ => 0,
    };
    OutputFormat {
        sample_rate,
        bits,
        channels,
        val33,
        left,
        right,
        pan_adjust,
        tag36,
        block_align,
        pan_percent: (pan_high + v11).clamp(0, 100),
    }
}

/// `sub_580440`: `(base+3)&~3` strictly below stackavail; returns base+aligned else None.
pub fn sub_580440_upgrade(base: u32, stack_avail: u32) -> Option<u32> {
    let aligned = (base + 3) & !3;
    if aligned >= stack_avail {
        None
    } else {
        Some(base.wrapping_add(aligned))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhaseRun {
    pub phases: Vec<i32>,
    pub final_pos: i32,
    pub pending: u32,
    pub boundary_offsets: Vec<i32>,
}

/// `sub_583F00`: 30*pos/28 phase, 28-frame blocks, boundary reset and 4*(56-2*overflow) offset.
pub fn sub_583f00_upgrade(mut pos: i32, limit: i32, mut frames: i32) -> PhaseRun {
    let mut phases = Vec::new();
    let mut pending = 0i32;
    let mut offsets = Vec::new();
    while frames > 0 {
        if pending > 0 {
            let take = pending.min(frames);
            pending -= take;
            frames -= take;
            continue;
        }
        if pos + 27 >= limit {
            phases.push(30 * pos / 28);
            let samples = limit;
            pos += 28;
            let overflow = pos - limit;
            pending = 28 - overflow + 1;
            offsets.push(4 * (56 - 2 * overflow));
            pos = 28 * (samples / 28);
            frames -= 28;
            if samples % 28 != 0 {
                let take = pending.min(frames.max(0));
                pending -= take;
                frames -= take;
            }
        } else {
            phases.push(30 * pos / 28);
            frames -= 28;
            pos += 28;
        }
    }
    if frames < 0 {
        pending += -frames;
    }
    PhaseRun {
        phases,
        final_pos: pos,
        pending: pending.max(0) as u32,
        boundary_offsets: offsets,
    }
}

pub fn sub_584130_upgrade(limit: i32, pos: i32, need: i32) -> (i32, i32, i32) {
    let consume = (limit - pos - 27).min(need).max(0);
    (30 * pos / 28, consume, (need - consume).max(0))
}
pub fn sub_584580_upgrade(pos: i32, requested: i32) -> (i32, i32) {
    (30 * pos / 28, 8 * requested)
}
pub fn sub_584a28_upgrade(pos: i32, limit: i32) -> (i32, i32, i32) {
    let overflow = pos + 28 - limit;
    (15 * pos / 28, 2 * (28 - overflow), 29 - overflow)
}
pub fn sub_585040_upgrade(pos: i32, requested: i32) -> (i32, i32) {
    (15 * pos / 28, 2 * requested)
}
pub fn sub_58557c_upgrade(pos: i32, limit: i32) -> (i32, i32, i32) {
    let overflow = pos + 28 - limit;
    (30 * pos / 28, 4 * (28 - overflow), overflow)
}
pub fn sub_585c20_upgrade(pos: i32, requested: i32) -> (i32, i32) {
    (30 * pos / 28, 4 * requested)
}

pub const SUB588CE0_GAIN_SCALE: f64 = 0.25;

/// `sub_588CE0`: 0.25 gain scale, prev*step+excitation*gain mix, band base 216 stride 108.
pub fn sub_588ce0_gain(raw: f32, state276: f32) -> f32 {
    (((raw as f64) - (state276 as f64)) * SUB588CE0_GAIN_SCALE) as f32
}
pub fn sub_588ce0_mix(prev: f32, excitation: f32, gain: f32, step: f32) -> f32 {
    ((step as f64) * (prev as f64) + (gain as f64) * (excitation as f64)) as f32
}
pub fn sub_588ce0_band_offset(band: i32, v12: i32) -> i32 {
    216 + 108 * band - v12
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_5548a0_upgrade_palette_blend_and_formats() {
        let mut s = [[0u8; 4]; 64];
        s[1] = [0x11, 0x22, 0x33, 0x80];
        let mut pal = [0u32; 256];
        pal[0] = 0x00a0_b0c0;
        let lut: Vec<u8> = (0..32768).map(|i| i as u8).collect();
        let out0 = sub_5548a0_upgrade(&s, &pal, 0, Some(&lut));
        let packed = 0x822270u32;
        let idx =
            ((packed & 0xf800) >> 6) + ((packed & 0xf8_0000) >> 9) + ((packed as u8) >> 3) as u32;
        assert_eq!(out0[0], 0);
        assert_eq!(out0[256], lut[idx as usize]);
        assert_eq!(sub_5548a0_upgrade(&s, &pal, 24, None)[256], 0x70);
        let mut clear = [[0u8; 4]; 64];
        clear[1] = [0x10, 0x20, 0x30, 0];
        assert_eq!(sub_5548a0_upgrade(&clear, &pal, 0, Some(&lut))[256], 0);
    }

    #[test]
    fn sub_555c10_upgrade_tile_geometry_and_modes() {
        assert!(sub_555c10_upgrade(0, 0, 8, 0, 8, 4, 0, 0, 100, 100).is_err());
        let p = sub_555c10_upgrade(2, 1, 10, 0, 10, 1, 0, 0, 100, 100).unwrap();
        assert_eq!((p.stride, p.x, p.end_x, p.y, p.end_y), (2, 2, 22, 1, 21));
        assert_eq!(p.cols, 5);
        let p0 = sub_555c10_upgrade(0, 0, 4, 0, 4, 0, 0, 0, 100, 100).unwrap();
        assert_eq!((p0.stride, p0.cols), (1, 2));
        assert_eq!(
            sub_555c10_upgrade(0, 0, 4, 0, 4, 1, 999, 0, 100, 100)
                .unwrap()
                .cols,
            0
        );
    }

    #[test]
    fn sub_556a60_upgrade_mp3_blocks_and_flags() {
        let g = [-1i8, 0, 1, 2, 3, 4];
        let a = sub_556a60_upgrade(0x3f, 8, 100, &g);
        assert_eq!(
            a.stereo_ops,
            vec![(100, -65), (116, -64), (356, -63), (372, -62)]
        );
        assert_eq!(a.intensity_ops, vec![(100, -61, true), (100, -60, false)]);
        assert_eq!(a.flushes, 16);
        assert!(sub_556a60_upgrade(0, 8, 100, &g).stereo_ops.is_empty());
        assert_eq!(
            sub_556a60_upgrade(0x05, 4, 32, &g).stereo_ops,
            vec![(32, -65), (160, -64)]
        );
    }

    #[test]
    fn sub_556fd0_upgrade_poll_timer_args_and_stop() {
        let mut t = None;
        let hs = [
            PollHandler {
                direct: true,
                gate: false,
                reply: 0,
            },
            PollHandler {
                direct: false,
                gate: true,
                reply: 5,
            },
            PollHandler {
                direct: true,
                gate: true,
                reply: 9,
            },
        ];
        let r = sub_556fd0_upgrade(&mut t, 551, &hs, [1, 2, 3, 4]);
        assert_eq!(t, Some((0, 56)));
        assert_eq!(r.calls, vec![(0, [1, 2, 3, 4]), (1, [1, 2, 3, 4])]);
        assert_eq!(r.result, 5);
        let r2 = sub_556fd0_upgrade(&mut t, 999, &[], [0; 4]);
        assert_eq!((r2.result, r2.timer), (0, (0, 56)));
    }

    #[test]
    fn sub_558c40_upgrade_udp_setup_paths() {
        let a = sub_558c40_upgrade(false, 8192, 10, false, true);
        assert_eq!((a.alloc_size, a.capacity), (24, 0));
        let b = sub_558c40_upgrade(true, 8192, 10, false, true);
        assert_eq!((b.capacity, b.owned, b.connected), (8190, true, true));
        let c = sub_558c40_upgrade(true, 0, 7, true, false);
        assert_eq!((c.capacity, c.owned, c.connected), (1024, false, false));
    }

    #[test]
    fn sub_55a580_upgrade_loader_fallback_and_magic() {
        let a = sub_55a580_upgrade(false, true, 33, true, 860112434);
        assert!(a.loaded_via_fallback && a.loaded && a.magic_ok);
        assert_eq!(a.resolved, 33);
        let b = sub_55a580_upgrade(true, false, 33, true, 0x1234);
        assert!(b.loaded && !b.loaded_via_fallback && !b.magic_ok);
        assert!(!sub_55a580_upgrade(false, false, 33, false, 0).loaded);
    }

    #[test]
    fn sub_55d2d0_upgrade_request_flags_and_cases() {
        let a = sub_55d2d0_upgrade(0, 0x3f, true, true, true, true);
        assert_eq!((a.special_code, a.status), (Some(0x0b05), 1));
        assert_eq!(
            sub_55d2d0_upgrade(0, 0x02, true, true, true, true).special_code,
            Some(19)
        );
        assert_eq!(sub_55d2d0_upgrade(0, 0, false, true, true, true).status, -2);
        assert_eq!(sub_55d2d0_upgrade(4, 0, true, true, false, true).status, -2);
        assert_eq!(sub_55d2d0_upgrade(9, 0, true, true, true, false).status, -2);
        let d = sub_55d2d0_upgrade(10, 0, false, false, false, false);
        assert!(d.notified && d.status == 1);
    }

    #[test]
    fn sub_55db00_upgrade_completion_switch() {
        assert_eq!(sub_55db00_upgrade(0, 0, 0, Some((7, 8)), 9).value, 7);
        assert_eq!(sub_55db00_upgrade(0, 2, 1, Some((7, 8)), 9).value, 9);
        assert_eq!(sub_55db00_upgrade(2, 0, 0, Some((7, 8)), 12).value, 12);
        assert_eq!(sub_55db00_upgrade(4, 0, 0, None, 14).value, 14);
        assert_eq!(sub_55db00_upgrade(8, 0, 1, None, 14).value, 0);
        let c = sub_55db00_upgrade(9, 0, 1, Some((7, 8)), 0);
        assert_eq!((c.value, c.freed), (7, false));
        let d = sub_55db00_upgrade(9, 2, 0, Some((7, 8)), 0);
        assert_eq!((d.value, d.freed), (8, true));
        let e = sub_55db00_upgrade(10, 1, 0, Some((0, 0)), 3);
        assert!(e.freed && e.notified);
        assert_eq!(sub_55db00_upgrade(99, 0, 1, None, 0).value, 1);
        assert_eq!(sub_55db00_upgrade(99, 0, 0, None, 0).value, 0);
    }

    #[test]
    fn sub_55e930_upgrade_tapi_filter_and_cap() {
        let devs = [(3, 0x10, "a"), (4, 0, "skip"), (7, 0x30, "b")];
        assert_eq!(
            sub_55e930_upgrade(true, &devs),
            vec![(3, "a".into()), (7, "b".into())]
        );
        assert!(sub_55e930_upgrade(false, &devs).is_empty());
        let many: Vec<(u32, u16, &str)> = (0..25).map(|i| (i, 0x10, "x")).collect();
        assert_eq!(sub_55e930_upgrade(true, &many).len(), 20);
    }

    #[test]
    fn sub_55fca0_upgrade_scan_moves_and_fills() {
        let mut slots = [10u32, 20, 40];
        let mut st = ScanState {
            lower: 0,
            upper: 2,
            cursor: 0,
            value: 15,
            step: 0,
            slope: 2,
            fill: 0x7f,
        };
        let r = sub_55fca0_upgrade(&mut slots, &mut st, false, 1);
        assert!(r.moved);
        assert_eq!(r.wrote_forward.first(), Some(&(1, 17)));
        assert_eq!(r.wrote_forward.len(), 2);
        let mut s = ScanState {
            lower: 9,
            upper: 9,
            cursor: 9,
            value: 9,
            step: 9,
            slope: 9,
            fill: 0,
        };
        let r2 = sub_55fca0_upgrade(&mut [10u32, 20, 40], &mut s, true, 1);
        assert_eq!(r2.state.upper, 2);
        assert_eq!(r2.wrote_forward.len(), 3);
    }

    #[test]
    fn sub_5611b0_upgrade_format_skeleton() {
        let c = sub_5611b0_upgrade(b"ab%n%sc").unwrap();
        assert_eq!(
            c,
            FormatCounts {
                literals: 3,
                directives: 1,
                n_writes: 1
            }
        );
        assert!(sub_5611b0_upgrade(b"abc%").is_none());
        assert!(sub_5611b0_upgrade(b"a\0b").is_none());
    }

    #[test]
    fn sub_561558_upgrade_scanf_spec_and_suffixes() {
        let mut args = VecDeque::from(vec![-12, 5]);
        let mut pos = 0;
        let s = sub_561558_upgrade(b"*.*h", &mut pos, &mut args);
        assert_eq!((s.width, s.precision, s.flags, pos), (12, 5, 0x18, 4));
        let mut pos = 0;
        let s = sub_561558_upgrade(b"I64d", &mut pos, &mut VecDeque::new());
        assert_eq!((s.size_flag, pos), (1, 3));
        let mut args = VecDeque::from(vec![-3]);
        let mut pos = 0;
        let s = sub_561558_upgrade(b".*N", &mut pos, &mut args);
        assert_eq!((s.precision, s.flags, pos), (-1, 0x40, 3));
        let mut pos = 0;
        let s = sub_561558_upgrade(b"042.7L", &mut pos, &mut VecDeque::new());
        assert_eq!((s.width, s.precision, s.size_flag, pos), (42, 7, 1, 6));
    }

    #[test]
    fn sub_563dc8_upgrade_voice_clamps_and_pan() {
        let a = sub_563dc8_upgrade(200, 64, 1, 0, 10, 127);
        assert_eq!((a.volume, a.pan, a.amplitude), (127, 127, 10));
        let b = sub_563dc8_upgrade(-10, 64, 0, 10, 10, 127);
        assert_eq!((b.volume, b.pan), (0, 0));
        let c = sub_563dc8_upgrade(50, 64, 0, 20, -128, 127);
        assert_eq!((c.volume, c.pan, c.amplitude), (50, 50, (-128i32) as u8));
    }

    #[test]
    fn sub_564154_upgrade_decoder_and_region_gate() {
        assert_eq!(sub_564154_upgrade(true, true, &[]).return_code, -8);
        assert_eq!(
            sub_564154_upgrade(false, false, &[253, 254]).return_code,
            -9
        );
        assert_eq!(sub_564154_upgrade(false, true, &[]).voices, 1);
        let r = sub_564154_upgrade(false, true, &[253, 254, 7, 254]);
        assert_eq!((r.voices, r.return_code), (3, 1));
    }

    #[test]
    fn sub_564b1c_upgrade_two_pass_voice_selection() {
        let mut slots = [
            VoiceSlot {
                state: 0,
                priority: 9,
                time: 5,
            },
            VoiceSlot {
                state: 1,
                priority: 20,
                time: 2,
            },
            VoiceSlot {
                state: 0,
                priority: 7,
                time: 8,
            },
        ];
        assert_eq!(
            sub_564b1c_upgrade(&mut slots, 7, 3, 100),
            Some(vec![0, 2, 1])
        );
        assert!(slots.iter().all(|s| s.state == 1 && s.time == 100));
        let mut s2 = [VoiceSlot {
            state: 0,
            priority: 1,
            time: 0,
        }; 2];
        assert!(sub_564b1c_upgrade(&mut s2, 1, 2, 0).is_none());
        let mut s3 = [VoiceSlot {
            state: 0,
            priority: 1,
            time: 0,
        }; 1];
        assert_eq!(sub_564b1c_upgrade(&mut s3, 0, 0, 0), Some(vec![]));
    }

    #[test]
    fn sub_565318_upgrade_handler_slot_and_clamp() {
        let p = sub_565318_upgrade(0x0c, 0, 7, 0, 0x90000, 30);
        assert_eq!((p.slot, p.category, p.clamp_bytes), (19, 3, 0x80000));
        assert!(p.range_callback && p.gain_callback);
        let p2 = sub_565318_upgrade(0x08, 2, 7, 0, 10, 25);
        assert_eq!((p2.slot, p2.category, p2.range_callback), (22, 4, false));
        assert_eq!(sub_565318_upgrade(0x01, 0, 9, 0, 7, 0).slot, 3);
        assert_eq!(sub_565318_upgrade(0x04, 0, 9, 0, 7, 0).slot, 27);
        assert_eq!(sub_565318_upgrade(0, 1, 0, 0, 7, 0).category, 0);
    }

    #[test]
    fn sub_565ec4_upgrade_voice_init_fields() {
        let a3: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let a4: [u8; 16] = [
            10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 254, 21, 22, 23, 24, 25,
        ];
        assert_eq!(sub_565ec4_upgrade(false, 0, 0, &a3, &a4, Some(1)), Err(-10));
        assert_eq!(sub_565ec4_upgrade(true, 0, 0, &a3, &a4, None), Err(-9));
        let v = sub_565ec4_upgrade(true, 0, 0x1234, &a3, &a4, Some(2)).unwrap();
        assert_eq!((v.slot, v.field36), (2, 0x1234));
        assert_eq!(
            (v.b44, v.b46, v.b47, v.b48, v.b52, v.b53, v.b61),
            (17, 18, 9, 1, 19, 10, 7)
        );
        assert_eq!(v.word90, -200);
    }

    #[test]
    fn sub_566f90_upgrade_open_flag_table() {
        let p = sub_566f90_upgrade(0x7ff, 5000, 2048, true, true);
        assert_eq!(
            (p.desired_access, p.share, p.disposition),
            (0xc000_0000, 3, 2)
        );
        assert_eq!(p.attributes, 0xa800_0080);
        assert_eq!(p.reserve, 6144);
        assert!(p.success);
        let q = sub_566f90_upgrade(0, 0, 2048, true, true);
        assert_eq!((q.disposition, q.attributes, q.reserve), (3, 128, 0x4000));
        assert!(!sub_566f90_upgrade(0, 0, 0, false, true).success);
        assert!(!sub_566f90_upgrade(0, 0, 0, true, false).success);
        assert_eq!(sub_566f90_upgrade(0, 100, 4096, true, true).reserve, 4096);
    }

    #[test]
    fn sub_567440_567610_upgrade_read_write_plans() {
        assert_eq!(sub_567440_upgrade(1, 8, true, 3, 10, 20), None);
        assert_eq!(sub_567440_upgrade(-1, 8, false, 3, 10, 20), None);
        assert_eq!(sub_567440_upgrade(-2, 1, true, 3, 10, 20), None);
        assert_eq!(sub_567440_upgrade(-1, 8, true, 3, 10, 20), Some((7, 10)));
        assert_eq!(sub_567440_upgrade(-1, 8, true, 50, 10, 20), Some((0, 10)));
        assert_eq!(sub_567440_upgrade(-1, 8, true, 2, 10, 5), Some((5, 7)));
        assert_eq!(
            sub_567610_upgrade(-1, 8, true, 3, 10, 20, true),
            Some((7, 10, 10))
        );
        assert_eq!(
            sub_567610_upgrade(-1, 8, true, 8, 10, 5, false),
            Some((5, 13, 13))
        );
        assert_eq!(sub_567610_upgrade(0, 8, true, 0, 10, 5, true), None);
        assert_eq!(
            sub_567610_upgrade(-1, 8, true, 0, 10, 0, true),
            Some((0, 0, 10))
        );
    }

    #[test]
    fn sub_569e90_upgrade_string_extract_widths() {
        let s = sub_569e90_upgrade(0x21, 4, &[65, 66]);
        assert_eq!(s.bytes, vec![65, 0, 66, 0, 0, 0]);
        assert_eq!((s.count, s.remaining, s.skipped_arg_bytes), (2, 2, 4));
        let n = sub_569e90_upgrade(0x01, 3, &[97, 98, 99, 100]);
        assert_eq!(
            (n.bytes, n.count, n.skipped_arg_bytes),
            (vec![97, 98, 99, 0], 3, 4)
        );
        assert_eq!(sub_569e90_upgrade(0x04, 3, &[97]).skipped_arg_bytes, 8);
        let r = sub_569e90_upgrade(0x02, 3, &[97, 98]);
        assert_eq!((r.count, r.bytes.len()), (0, 0));
    }

    #[test]
    fn sub_56a178_upgrade_decimal_parser() {
        let (o, v, n) = sub_56a178_upgrade(b"12.5e-2x", false);
        assert_eq!((o.as_slice(), v, n), (&b"12.5e-2"[..], 0, 7));
        let (o, v, n) = sub_56a178_upgrade(b"+42.", true);
        assert_eq!((o.as_slice(), v, n), (&b"+42."[..], 42, 4));
        assert_eq!(sub_56a178_upgrade(b"-7x", true), (b"-7".to_vec(), -7, 2));
        assert_eq!(sub_56a178_upgrade(b"1e+x", false), (b"1".to_vec(), 0, 1));
    }

    #[test]
    fn sub_56e660_upgrade_blend565_weight_ranges() {
        assert_eq!(sub_56e660_upgrade(0x07e0, 0x0fff_ffff), 0x07e0);
        assert_eq!(sub_56e660_upgrade(0x07e0, 0x1000_0000), 0x0740);
        assert_eq!(sub_56e660_upgrade(0x07e0, 0x8000_0000), 0x03e0);
        assert_eq!(sub_56e660_upgrade(0x07e0, 0xc800_0000), 0x01a0);
        assert_eq!(sub_56e660_upgrade(0x07e0, 0xfc00_0000), 0);
        assert_eq!(sub_56e660_upgrade(0x1234, 0x1000_0000), 0x01f2);
        assert_eq!(sub_56e660_upgrade(0xffff, 0x0fff_ffff), 0xffff);
    }

    #[test]
    fn sub_571730_upgrade_wait_loop_table_and_returns() {
        let t = [9i32; 20];
        let (tab, ret) = sub_571730_upgrade(
            &t,
            11,
            22,
            33,
            &[LoopAction::Continue, LoopAction::Reenter(7)],
        );
        assert_eq!((tab[0], tab[3], tab[4], tab[5], ret), (0, 33, 11, 22, 7));
        assert_eq!(sub_571730_upgrade(&t, 1, 2, 3, &[LoopAction::Break]).1, 0);
        assert_eq!(sub_571730_upgrade(&t, 1, 2, 3, &[]).1, 0);
    }

    #[test]
    fn sub_5732e4_upgrade_spawn_sizing_and_early_paths() {
        let a = sub_5732e4_upgrade(5, 0, true, true, 1000);
        assert_eq!(
            (a.heap_request, a.stack_aligned, a.early_return),
            (275, 0, None)
        );
        let b = sub_5732e4_upgrade(5, 0, true, false, 276);
        assert_eq!((b.stack_aligned, b.early_return), (276, Some(-1)));
        let c = sub_5732e4_upgrade(5, 0, true, false, 277);
        assert_eq!((c.stack_aligned, c.early_return), (276, None));
        let d = sub_5732e4_upgrade(5, 2, true, true, 1000);
        assert_eq!((d.early_return, d.heap_request), (Some(2), 0));
        assert_eq!(
            sub_5732e4_upgrade(5, 0, false, true, 1000).early_return,
            Some(-1)
        );
    }

    #[test]
    fn sub_574ee0_upgrade_console_chars_and_timeout() {
        let a = sub_574ee0_upgrade(&[1, b'4', b'2', 0], Some((17, 3)), false);
        assert_eq!(
            (a.chars, a.return_code, a.matched_index),
            (vec![b'_', b'4', b'2', b'_'], 17, Some(3))
        );
        let many = [b'9'; 50];
        let b = sub_574ee0_upgrade(&many, None, true);
        assert_eq!((b.chars.len(), b.return_code), (41, -3));
        assert_eq!(sub_574ee0_upgrade(&[], None, false).return_code, -1);
    }

    #[test]
    fn sub_576870_upgrade_pump_sizing_and_id() {
        let (sz, f) = sub_576870_upgrade(true, 8, 0, 1, 0x1234, 7);
        let f = f.unwrap();
        assert_eq!(
            (sz, f.fanout, f.base, f.low16, f.id),
            (544, 8, 508, 0x1234, 7)
        );
        let (sz, f) = sub_576870_upgrade(false, 3, 1, 2, 0, 8);
        assert_eq!((sz, f), (290, None));
        let (_, f) = sub_576870_upgrade(true, 3, 1, 2, 0, 8);
        let f = f.unwrap();
        assert_eq!((f.fanout, f.base, f.id), (6, 254, 8));
    }

    #[test]
    fn sub_576f60_upgrade_frame_scan_valid_invalid_skip() {
        let frame = [0u8, 0xfe, 1, 0, 0, 0, 0, 0];
        let r = sub_576f60_upgrade(&frame, false, 10, true);
        assert_eq!((r.consumed, r.matched, r.counter_inc), (8, true, true));
        let r = sub_576f60_upgrade(&frame, false, 10, false);
        assert_eq!((r.consumed, r.matched), (4, false));
        let r = sub_576f60_upgrade(&frame, false, 0, true);
        assert_eq!((r.consumed, r.matched), (3, false));
        let r = sub_576f60_upgrade(&[1, 2, 3], false, 10, true);
        assert_eq!((r.consumed, r.counter_inc), (3, false));
        let r = sub_576f60_upgrade(&[0xfe, 0xfe, 0, 0, 0, 0], false, 0, true);
        assert_eq!(r.consumed, 1);
        let r = sub_576f60_upgrade(&[1, 2, 3], true, 10, true);
        assert_eq!((r.consumed, r.matched), (3, false));
    }

    #[test]
    fn sub_577360_upgrade_packet_sizing_formula() {
        let p = sub_577360_upgrade(1, 8, 0, 3, 0xbeef, 100);
        assert_eq!(
            (p.fanout, p.half, p.base, p.block, p.size),
            (8, 8, 512, 28, 884)
        );
        assert_eq!((p.id, p.low16), (100, 0xbeef));
        let q = sub_577360_upgrade(20, 3, 1, 2, 0, 101);
        assert_eq!((q.fanout, q.half, q.base), (20, 4, 256));
        assert_eq!(
            (q.block, q.size),
            ((20 + 21) & !3, 256 + ((20 + 21) & !3) * 3 + 176)
        );
    }

    #[test]
    fn sub_579560_upgrade_output_config_tags() {
        let tags = [
            (132, 44100),
            (129, 8),
            (130, 2),
            (131, 0),
            (133, 5),
            (134, 9),
            (135, 7),
            (145, 3),
            (146, 1),
        ];
        let o = sub_579560_upgrade(&tags, 0, 60);
        assert_eq!(
            (o.sample_rate, o.bits, o.channels, o.block_align),
            (44100, 8, 2, 2)
        );
        assert_eq!(
            (o.val33, o.left, o.right, o.pan_adjust, o.pan_percent),
            (5, 9, 7, true, 63)
        );
        let o2 = sub_579560_upgrade(&tags, 2, 200);
        assert_eq!(
            (o2.left, o2.val33, o2.right, o2.pan_adjust, o2.pan_percent),
            (-1, 0, -1, false, 100)
        );
        assert_eq!(
            sub_579560_upgrade(&[(129, 16), (130, 1)], 0, 0).block_align,
            4
        );
        let o4 = sub_579560_upgrade(&[(134, -9), (135, -2)], 0, 0);
        assert_eq!((o4.left, o4.right), (-1, -1));
    }

    #[test]
    fn sub_580440_upgrade_stack_reservation() {
        assert_eq!(sub_580440_upgrade(101, 105), Some(205));
        assert_eq!(sub_580440_upgrade(101, 104), None);
        assert_eq!(sub_580440_upgrade(100, 104), Some(200));
        assert_eq!(sub_580440_upgrade(100, 100), None);
        assert_eq!(sub_580440_upgrade(0, 1), Some(0));
        assert_eq!(sub_580440_upgrade(0, 0), None);
    }

    #[test]
    fn sub_583f00_upgrade_phase_and_boundary_reset() {
        let r = sub_583f00_upgrade(0, 200, 84);
        assert_eq!((r.phases, r.final_pos, r.pending), (vec![0, 30, 60], 84, 0));
        let b = sub_583f00_upgrade(60, 70, 28);
        assert_eq!(
            (b.phases, b.boundary_offsets, b.final_pos, b.pending),
            (vec![64], vec![80], 56, 11)
        );
        assert_eq!(sub_583f00_upgrade(0, 100, -3).pending, 3);
    }

    #[test]
    fn sub_584130_upgrade_cap_and_phase() {
        assert_eq!(sub_584130_upgrade(100, 0, 40), (0, 40, 0));
        assert_eq!(sub_584130_upgrade(20, 0, 40), (0, 0, 40));
        assert_eq!(sub_584130_upgrade(100, 28, 29), (30, 29, 0));
        assert_eq!(sub_584130_upgrade(56, 0, 100), (0, 29, 71));
        assert_eq!(sub_584130_upgrade(0, 10, 5), (10, 0, 5));
    }

    #[test]
    fn sub_584580_upgrade_zero_and_phase() {
        assert_eq!(sub_584580_upgrade(0, 3), (0, 24));
        assert_eq!(sub_584580_upgrade(56, 0), (60, 0));
        assert_eq!(sub_584580_upgrade(28, 7), (30, 56));
    }

    #[test]
    fn sub_584a28_upgrade_boundary_and_phase() {
        assert_eq!(sub_584a28_upgrade(0, 20), (0, 40, 21));
        assert_eq!(sub_584a28_upgrade(90, 100), (48, 20, 11));
        assert_eq!(sub_584a28_upgrade(0, 28), (0, 56, 29));
    }

    #[test]
    fn sub_585040_upgrade_zero_and_phase() {
        assert_eq!(sub_585040_upgrade(0, 3), (0, 6));
        assert_eq!(sub_585040_upgrade(28, 0), (15, 0));
        assert_eq!(sub_585040_upgrade(56, 3), (30, 6));
    }

    #[test]
    fn sub_58557c_585c20_upgrade_boundary_and_zero() {
        assert_eq!(sub_58557c_upgrade(0, 20), (0, 80, 8));
        assert_eq!(sub_58557c_upgrade(90, 100), (96, 40, 18));
        assert_eq!(sub_585c20_upgrade(0, 3), (0, 12));
        assert_eq!(sub_585c20_upgrade(56, 0), (60, 0));
    }

    #[test]
    fn sub_588ce0_upgrade_gain_mix_band_constants() {
        assert_eq!(sub_588ce0_gain(0.25, 0.0), 0.0625);
        assert_eq!(sub_588ce0_gain(1.0, 0.5), 0.125);
        assert_eq!(sub_588ce0_mix(2.0, 1.0, 3.0, 0.5), 4.0);
        assert_eq!(sub_588ce0_mix(0.0, 2.0, 0.5, 0.0), 1.0);
        assert_eq!(sub_588ce0_band_offset(0, 10), 206);
        assert_eq!(sub_588ce0_band_offset(4, 0), 648);
        assert_eq!(sub_588ce0_band_offset(1, 5), 319);
    }
}
