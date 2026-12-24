//! Complete retail models for 25 partial ledger rows whose addresses are at
//! least `0x004D0000`.  Each body was re-derived from
//! `re/decompiled/all/*.c` and the retail x86 stream.  Callback arguments,
//! return values, side-effect ordering and branch constants that the earlier
//! helpers omitted are pinned by the tests in this module.

#![allow(dead_code, clippy::too_many_arguments)]

use std::fmt::Write as _;

// ---------------------------------------------------------------------------
// 0x004DACE0 - clip codes for a two-vertex draw packet
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4dace0Bounds {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
    pub max_z: i32,
}

pub const SUB_4DACE0_TEMPLATE_Z: u32 = 0x3f7f_ff00;

fn sub_4dace0_clip(x: i32, y: i32, z: i32, bounds: &Sub4dace0Bounds, gate: bool) -> u8 {
    if gate || z < 0 || z >= bounds.max_z {
        return 16;
    }
    let mut code = 0u8;
    if y < 0 || y < bounds.min_y {
        code = 8;
    } else if y > bounds.max_y {
        code = 4;
    }
    if x < 0 || x < bounds.min_x {
        code |= 1;
    } else if x > bounds.max_x {
        code |= 2;
    }
    code
}

/// `sub_4DACE0`: the template's two vertices carry z `0x3f7fff00`; the function
/// fills x/y/color on both, writes the two low-byte clip codes at +20, calls
/// `sub_469170(1, 0)`, and passes both 32-byte vertices to `sub_4543D0`.
pub fn sub_4dace0_upgrade(
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    color: u32,
    z: u32,
    bounds: &Sub4dace0Bounds,
    z_gate_negative: bool,
    mut state_call: impl FnMut(u32, u32),
    mut draw: impl FnMut(&[[u32; 8]; 2]),
) -> ([u8; 2], [[u32; 8]; 2]) {
    let mut vertices = [[0u32; 8]; 2];
    vertices[0][3] = z;
    vertices[1][3] = z;
    vertices[0][0] = x1 as u32;
    vertices[0][1] = y1 as u32;
    vertices[0][4] = color;
    vertices[1][0] = x2 as u32;
    vertices[1][1] = y2 as u32;
    vertices[1][4] = color;
    let f0 = sub_4dace0_clip(x1, y1, z as i32, bounds, z_gate_negative);
    let f1 = sub_4dace0_clip(x2, y2, z as i32, bounds, false);
    vertices[0][5] = f0 as u32;
    vertices[1][5] = f1 as u32;
    state_call(1, 0);
    draw(&vertices);
    ([f0, f1], vertices)
}

// ---------------------------------------------------------------------------
// 0x004D12C0 - clipped textured quad
// ---------------------------------------------------------------------------

fn sub_4d12c0_vertex(x: f32, y: f32, u: f32, v: f32, color: u32) -> [u32; 8] {
    let mut out = [0u32; 8];
    out[0] = y.to_bits();
    out[1] = x.to_bits();
    out[4] = color;
    out[6] = v.to_bits();
    out[7] = u.to_bits();
    out
}

#[allow(clippy::too_many_arguments)]
pub fn sub_4d12c0_upgrade(
    bounds: [f32; 4],
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
    color: u32,
    state_if_a11_nonzero: u32,
    state_if_a11_zero: u32,
    a11: bool,
    fast_mode: bool,
    mut set_state: impl FnMut(u32, u32),
    mut draw: impl FnMut(&[[u32; 8]; 4]),
) -> (i32, Option<[[u32; 8]; 4]>) {
    let x_min = if x0 <= bounds[0] { bounds[0] } else { x0 };
    let right_limit = bounds[2] - 1.0f32;
    let x_max = if right_limit <= x1 { right_limit } else { x1 };
    let y_min = if y0 <= bounds[1] { bounds[1] } else { y0 };
    let bottom_limit = bounds[3] - 1.0f32;
    let y_max = if bottom_limit <= y1 { bottom_limit } else { y1 };
    if x_min < x_max && y_min < y_max {
        let du = u1 - u0;
        let dv = v1 - v0;
        let width = x1 - x0;
        let height = y1 - y0;
        let u_min = (x_min - x0) * du / width + u0;
        let u_max = (x_max - x1) * du / width + u1;
        let v_min = (y_min - y0) * dv / height + v0;
        let v_max = (y_max - y1) * dv / height + v1;
        let vertices = [
            sub_4d12c0_vertex(x_min, y_min, u_min, v_min, color),
            sub_4d12c0_vertex(x_min, y_max, u_min, v_max, color),
            sub_4d12c0_vertex(x_max, y_max, u_max, v_max, color),
            sub_4d12c0_vertex(x_max, y_min, u_max, v_min, color),
        ];
        set_state(
            1,
            if a11 {
                state_if_a11_nonzero
            } else {
                state_if_a11_zero
            },
        );
        if fast_mode {
            set_state(0x2bf, 1);
        }
        draw(&vertices);
        if fast_mode {
            set_state(0x2bf, 0);
        }
        (0, Some(vertices))
    } else {
        (1, None)
    }
}

// ---------------------------------------------------------------------------
// 0x004D0310 - hud<group>.pos parsing
// ---------------------------------------------------------------------------

pub const SUB_4D0310_DELIMITERS: &str = ": -(,)\t\n\r";

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4d0310Arrays {
    pub bc: Vec<f32>,
    pub c0: Vec<f32>,
    pub c4: Vec<f32>,
    pub c8: Vec<f32>,
}

impl Default for Sub4d0310Arrays {
    fn default() -> Self {
        Self {
            bc: vec![0.0; 640],
            c0: vec![0.0; 640],
            c4: vec![0.0; 640],
            c8: vec![0.0; 640],
        }
    }
}

/// `sub_4D0310`: opens `root + "hud%d.pos"` for i=0..5, clears the final byte
/// of the loaded text (`sub_545940()-1 = 0`), tokenizes with
/// `": -(,)\t\n\r"` and parses 16 rows of five sscanf fields.  The second and
/// first numbers land at `bc[40*j+8*i+1]` and `bc[40*j+8*i]`; the third/fourth
/// add to `c0`/`bc` and write `c8`/`c4`.  Each file is closed.  Returns 4.
pub fn sub_4d0310_upgrade(
    arrays: &mut Sub4d0310Arrays,
    root: &str,
    contents: &[&str; 5],
    opened_paths: &mut Vec<String>,
) -> i32 {
    for i in 0..5 {
        let path = format!("{root}hud{i}.pos");
        opened_paths.push(path);
        let mut text = contents[i].to_string();
        if !text.is_empty() {
            text.pop();
        }
        let mut tokens = text
            .split(|c: char| SUB_4D0310_DELIMITERS.contains(c))
            .filter(|t| !t.is_empty());
        for j in 0..16 {
            let _label = tokens.next().unwrap_or("");
            let f1: f32 = tokens.next().and_then(|t| t.parse().ok()).unwrap_or(0.0);
            let f2: f32 = tokens.next().and_then(|t| t.parse().ok()).unwrap_or(0.0);
            let f3: f32 = tokens.next().and_then(|t| t.parse().ok()).unwrap_or(0.0);
            let f4: f32 = tokens.next().and_then(|t| t.parse().ok()).unwrap_or(0.0);
            let idx = 40 * j + 8 * i;
            arrays.bc[idx + 1] = f1;
            arrays.bc[idx] = f2;
            arrays.c8[idx] = arrays.c0[idx] + f3;
            arrays.c4[idx] = arrays.bc[idx] + f4;
        }
    }
    4
}

// ---------------------------------------------------------------------------
// 0x004DEF50 - accel.txt input map or identity fallback
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4def50Event {
    Call(&'static str),
    Clear(u32),
    Probe(String),
    Open(String),
    Close(u32),
}

fn parse_c_int_prefix(token: &str) -> Option<i32> {
    let bytes = token.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let (radix, start) = if i + 1 < bytes.len()
        && bytes[i] == b'0'
        && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X')
    {
        (16u32, i + 2)
    } else if i < bytes.len() && bytes[i] == b'0' {
        (8u32, i)
    } else {
        (10u32, i)
    };
    let mut j = start;
    let mut value: i64 = 0;
    while j < bytes.len() {
        let digit = match bytes[j] {
            b'0'..=b'9' => (bytes[j] - b'0') as u32,
            b'a'..=b'f' => (bytes[j] - b'a' + 10) as u32,
            b'A'..=b'F' => (bytes[j] - b'A' + 10) as u32,
            _ => break,
        };
        if digit >= radix {
            break;
        }
        value = value.wrapping_mul(radix as i64).wrapping_add(digit as i64);
        j += 1;
    }
    if j == start && radix != 8 {
        return None;
    }
    let signed = if negative { -value } else { value };
    Some(signed as i32)
}

/// `sub_4DEF50`: resets the bindings and tables, probes `root + "accel.txt"`
/// with `sub_547DE0`, and if it exists opens it (`sub_548540`) and reads 256
/// whitespace-separated `%i` values into `byte_81A9C0`.  On any missing file
/// or open failure the table becomes the identity permutation and the
/// function returns 255 (the last loop index); success returns `sub_545B30`'s
/// value.
pub fn sub_4def50_upgrade(
    root: &str,
    probe_exists: bool,
    open_handle: Option<u32>,
    file_text: Option<&str>,
    close_return: i32,
    log: &mut Vec<Sub4def50Event>,
) -> (i32, [u8; 256]) {
    log.push(Sub4def50Event::Call("sub_4668C0"));
    log.push(Sub4def50Event::Clear(376));
    log.push(Sub4def50Event::Clear(8));
    log.push(Sub4def50Event::Clear(128));
    log.push(Sub4def50Event::Clear(128));
    log.push(Sub4def50Event::Call("sub_4DE9B0"));
    log.push(Sub4def50Event::Call("sub_4DF7D0"));
    let path = format!("{root}accel.txt");
    log.push(Sub4def50Event::Probe(path.clone()));
    if probe_exists {
        log.push(Sub4def50Event::Open(path));
        if let Some(handle) = open_handle {
            let mut table = [0u8; 256];
            if let Some(text) = file_text {
                let mut tokens = text.split_ascii_whitespace();
                for slot in table.iter_mut() {
                    let token = tokens.next().unwrap_or("0");
                    *slot = parse_c_int_prefix(token).unwrap_or(0) as u8;
                }
            }
            log.push(Sub4def50Event::Close(handle));
            return (close_return, table);
        }
    }
    let mut table = [0u8; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        *slot = i as u8;
    }
    (255, table)
}

// ---------------------------------------------------------------------------
// 0x004E1890 - track glow INI rows
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Upgrade23GlowRecord {
    pub packed: u32,
    pub offset4: i16,
    pub at6: u8,
    pub at7: u8,
    pub value: f32,
    pub at12: i32,
    pub at16: i32,
    pub at20: i32,
}

/// `sub_4E1890`: writes all 32 `glow%d` values to the `track glows` section
/// with the exact `"[%d,%d,%d,%d], %d, %d, %d, %0.2f, (%d, %d), T%d"`
/// format.  The four packed bytes are emitted high-to-low, the two parenthesised
/// fields are signed `value / 64` (C truncation), and the return value is 31.
pub fn sub_4e1890_upgrade(
    records: &[Upgrade23GlowRecord; 32],
    file_name: &str,
    mut write_ini: impl FnMut(&str, &str, &str, &str),
) -> i32 {
    let mut result = 0;
    for (i, r) in records.iter().enumerate() {
        let b3 = (r.packed >> 24) & 0xff;
        let b2 = (r.packed >> 16) & 0xff;
        let b1 = (r.packed >> 8) & 0xff;
        let b0 = r.packed & 0xff;
        let key = format!("glow{i}");
        let value = format!(
            "[{},{},{},{}], {}, {}, {}, {:.2}, ({}, {}), T{}",
            b3,
            b2,
            b1,
            b0,
            r.offset4,
            r.at6,
            r.at7,
            r.value,
            r.at12 / 64,
            r.at16 / 64,
            r.at20
        );
        write_ini("track glows", &key, &value, file_name);
        result = i as i32;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004E6380 - HUD text label
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4e6380Fields {
    pub word10: i32,
    pub word12: i32,
    pub word144: i32,
    pub text_88: Option<u32>,
    pub flag_92: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4e6380Event {
    BgMode1(i32, i32),
    BgMode2(i32, i32, i32, i32),
    Text {
        ptr: u32,
        x: i32,
        y: i32,
        a4: i32,
        a5: i32,
        color: i32,
    },
    Emit(i32),
}

pub fn sub_4e6380_upgrade(
    fields: &Sub4e6380Fields,
    a2: bool,
    background_mode1: bool,
    second_emit_return: u32,
    log: &mut Vec<Sub4e6380Event>,
) -> u32 {
    let v4 = fields.word10 >> 16;
    let mut v5 = (fields.word12 >> 16) - 16;
    let v6 = fields.word144 >> 16;
    if fields.flag_92 != 0 {
        v5 = (fields.word12 >> 16) - 37;
    }
    let color = if a2 { -1 } else { -13305387 };
    if background_mode1 {
        log.push(Sub4e6380Event::BgMode1(-12701608, -16777028));
    } else {
        log.push(Sub4e6380Event::BgMode2(
            -12701608, -12701608, -16777028, -16777028,
        ));
    }
    if let Some(ptr) = fields.text_88 {
        log.push(Sub4e6380Event::Text {
            ptr,
            x: v4 + (v6 >> 1),
            y: v5,
            a4: 0,
            a5: 2,
            color,
        });
    }
    log.push(Sub4e6380Event::Emit(-16757826));
    if fields.flag_92 != 0 {
        log.push(Sub4e6380Event::Emit(-16757826));
        return second_emit_return;
    }
    0x4e63_80
}

// ---------------------------------------------------------------------------
// 0x004E6E00 - new effect record header
// ---------------------------------------------------------------------------

pub const SUB_4E6E00_HEADER_WORD0: u32 = 24;
pub const SUB_4E6E00_SEED_BASE: u32 = 40;
pub const SUB_4E6E00_SEED_FACTOR: f64 = 0.75;
pub const SUB_4E6E00_FIELD_PARAM: f32 = 9.0;

/// `sub_4E6E00`: allocates through `sub_4E6BD0`; on success fills the 8-word
/// header `[24, 1, 0, a4, a1, a2, a3, 0]`, computes seed
/// `(int)(40 * 0.75)`, adds `sub_4E6C30(ptr, ptr+32, 30, 40, 9.0)` to word 7,
/// sets `dword_81DD0C = ptr` and returns the pointer.
pub fn sub_4e6e00_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    mut allocate: impl FnMut() -> Option<u32>,
    mut build_steps: impl FnMut(u32, u32, i32, u32, f32) -> u32,
    owner: &mut Option<u32>,
) -> Option<([u32; 8], u32)> {
    let ptr = allocate()?;
    let mut header = [SUB_4E6E00_HEADER_WORD0, 1, 0, a4, a1, a2, a3, 0];
    let seed = (SUB_4E6E00_SEED_BASE as f64 * SUB_4E6E00_SEED_FACTOR) as i32;
    let extra = build_steps(
        ptr,
        ptr.wrapping_add(32),
        seed,
        SUB_4E6E00_SEED_BASE,
        SUB_4E6E00_FIELD_PARAM,
    );
    header[7] = header[7].wrapping_add(extra);
    *owner = Some(ptr);
    Some((header, ptr))
}

// ---------------------------------------------------------------------------
// 0x004EDC50 - car texture word conversion
// ---------------------------------------------------------------------------

pub fn sub_4edc50_convert_word(x: i16) -> u16 {
    let v = i32::from(x);
    if v >> 15 != 0 {
        (((v >> 2) & 0xF0F0) | ((v >> 3) & 0xFF00) | ((v >> 1) & 0xF00F)) as u16
    } else {
        0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4edc50Call {
    Alloc { tag: &'static str, size: u32 },
    Handler { a1: u32, buffer: u32, third: u32 },
    Free { buffer: u32 },
    Invalid { message: &'static str },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4edc50Outcome {
    Copied { buffer: u32 },
    Converted { buffer: u32, words: Vec<u16> },
    Invalid,
}

/// `sub_4EDC50`: mode 3 hands the source pointer to `[0x9E8004]`; mode 7
/// allocates `2*a3*a4` bytes (tag `""`, EBX=0x10), converts every signed i16
/// with the bit-twiddling formula, hands the buffer on, frees it and returns;
/// any other mode calls `sub_4010E0("Invalid car texture type")`.
pub fn sub_4edc50_upgrade(
    mode: i32,
    a1: u32,
    src: &[i16],
    source_pointer: u32,
    a3: u32,
    a4: u32,
    alloc_buffer: u32,
    log: &mut Vec<Sub4edc50Call>,
) -> Sub4edc50Outcome {
    match mode {
        3 => {
            log.push(Sub4edc50Call::Handler {
                a1,
                buffer: source_pointer,
                third: 0,
            });
            Sub4edc50Outcome::Copied {
                buffer: source_pointer,
            }
        }
        7 => {
            let count = a3.wrapping_mul(a4);
            let size = count.wrapping_mul(2);
            log.push(Sub4edc50Call::Alloc { tag: "", size });
            let words: Vec<u16> = (0..count as usize)
                .map(|i| sub_4edc50_convert_word(src.get(i).copied().unwrap_or(0)))
                .collect();
            log.push(Sub4edc50Call::Handler {
                a1,
                buffer: alloc_buffer,
                third: 0,
            });
            log.push(Sub4edc50Call::Free {
                buffer: alloc_buffer,
            });
            Sub4edc50Outcome::Converted {
                buffer: alloc_buffer,
                words,
            }
        }
        _ => {
            log.push(Sub4edc50Call::Invalid {
                message: "Invalid car texture type",
            });
            Sub4edc50Outcome::Invalid
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004F21A0 - claim an inbound connection slot
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4f21a0State {
    pub gate: i32,
    pub slots: [u16; 8],
    pub word_8264c2: u16,
    pub lock_held: bool,
}

impl Default for Sub4f21a0State {
    fn default() -> Self {
        Self {
            gate: 0,
            slots: [0; 8],
            word_8264c2: 0,
            lock_held: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4f21a0Event {
    Run2ca0,
    Enter,
    Leave,
    Notify { first: u32, bytes: Vec<u8> },
}

pub fn sub_4f21a0_upgrade(state: &mut Sub4f21a0State, slot: u32, log: &mut Vec<Sub4f21a0Event>) {
    log.push(Sub4f21a0Event::Run2ca0);
    if state.gate == 0 && slot < 8 {
        log.push(Sub4f21a0Event::Enter);
        state.lock_held = true;
        let idx = slot as usize;
        if state.slots[idx] != 0 {
            state.lock_held = false;
            log.push(Sub4f21a0Event::Leave);
        } else {
            state.slots[idx] = 2;
            state.lock_held = false;
            log.push(Sub4f21a0Event::Leave);
            let mut bytes = Vec::with_capacity(17);
            bytes.push(17);
            for word in state.slots {
                bytes.extend_from_slice(&word.to_le_bytes());
            }
            state.word_8264c2 = 1;
            log.push(Sub4f21a0Event::Notify { first: 0, bytes });
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004F3070 - validate and consume enumerated entries
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4f3070Call {
    Probe,
    Query {
        a: u32,
        b: u32,
        buffer_head: u32,
        size: u32,
    },
    Copy {
        index: usize,
        zero_offset: usize,
    },
}

pub fn sub_4f3070_upgrade(
    api_ok: bool,
    query_result: u32,
    count: u32,
    copy: bool,
    log: &mut Vec<Sub4f3070Call>,
) -> u32 {
    log.push(Sub4f3070Call::Probe);
    if !api_ok {
        return 0;
    }
    log.push(Sub4f3070Call::Query {
        a: 0,
        b: 0,
        buffer_head: 264,
        size: 6592,
    });
    let accepted = query_result == 0 || query_result == 8 || query_result == 603;
    if !accepted {
        return 0;
    }
    if copy {
        for i in 0..count as usize {
            log.push(Sub4f3070Call::Copy {
                index: i,
                zero_offset: i * 21 + 20,
            });
        }
    }
    count
}

// ---------------------------------------------------------------------------
// 0x004F73B0 - staged fade thresholds and their call order
// ---------------------------------------------------------------------------

pub type Sub4f73b0Event = (&'static str, Option<f32>);

fn sub_4f73b0_thresholds(fade: &[f32; 13]) -> [f32; 10] {
    let mut acc = fade[0];
    let mut out = [0.0f32; 10];
    for k in 0..3 {
        acc += fade[k + 1];
        out[k] = acc;
    }
    acc += fade[4];
    out[3] = acc;
    acc += fade[5];
    out[4] = acc;
    acc += fade[6];
    out[5] = acc;
    acc += fade[7];
    out[6] = acc;
    acc += fade[8];
    out[7] = acc;
    acc += fade[9];
    out[8] = acc;
    acc += fade[10];
    acc += fade[11];
    acc += fade[12];
    out[9] = acc;
    out
}

/// `sub_4F73B0`: runs the complete fade-in call sequence.  `fade` is the 13
/// dump values `flt_5BCEFC..2C` = `[0.25, 0.25, 0.5, 1, 20, 1, 35, 1, 1, 2,
/// 19, 10, 9]`; the ten cumulative arguments to `sub_4E7B80` are
/// `[0.5, 1, 2, 22, 23, 58, 59, 60, 62, 100]`.  `gate_after` are the six
/// `dword_82581C` checks after the `sub_4F7340` calls (return 1 if set), and
/// the three predicates are the nonzero returns of `sub_539CF0`,
/// `sub_444220` and `sub_520F20`.
pub fn sub_4f73b0_upgrade(
    fade: &[f32; 13],
    gate_after: [bool; 6],
    pred_539cf0: i32,
    pred_444220: i32,
    pred_520f20: i32,
    log: &mut Vec<Sub4f73b0Event>,
) -> i32 {
    let t = sub_4f73b0_thresholds(fade);
    let mut push = |name: &'static str, value: Option<f32>| log.push((name, value));
    for (name, value) in [
        ("469170", None),
        ("487840", None),
        ("51A710", None),
        ("519890", None),
        ("51A080", None),
        ("46D6E0", None),
        ("4E79B0", None),
        ("4CE5E0", None),
        ("4C6620", None),
        ("4E7B80", Some(fade[0])),
        ("552110", None),
        ("4C6C30", None),
        ("4F7340", None),
    ] {
        push(name, value);
    }
    if gate_after[0] {
        return 1;
    }
    push("4E7B80", Some(t[0]));
    push("4F7340", None);
    if gate_after[1] {
        return 1;
    }
    push("4E7B80", Some(t[1]));
    push("533FF0", None);
    push("4F7340", None);
    if gate_after[2] {
        return 1;
    }
    push("4E7B80", Some(t[2]));
    push("539CF0", None);
    if pred_539cf0 != 0 {
        return 1;
    }
    push("4E7B80", Some(t[3]));
    push("542520", None);
    push("4F7340", None);
    if gate_after[3] {
        return 1;
    }
    push("4E7B80", Some(t[4]));
    push("444220", None);
    if pred_444220 != 0 {
        return 1;
    }
    push("4E7B80", Some(t[5]));
    push("4610E0", None);
    push("522910", None);
    push("4F7340", None);
    if gate_after[4] {
        return 1;
    }
    push("4E7B80", Some(t[6]));
    push("43CBA0", None);
    push("4E7B80", Some(t[7]));
    push("511540", None);
    push("4F7340", None);
    if gate_after[5] {
        return 1;
    }
    push("4E7B80", Some(t[8]));
    push("520F20", None);
    if pred_520f20 != 0 {
        return 1;
    }
    push("4E7B80", Some(t[9]));
    0
}

// ---------------------------------------------------------------------------
// 0x004F8318 - command line parsing
// ---------------------------------------------------------------------------

pub const SUB_4F8318_OPTIONS: &[(&str, usize, &str)] = &[("PatchRestart", 1, "")];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4f8318Outcome {
    pub result: i32,
    pub option_flags: [u32; 8],
    pub dword_825d4c: u32,
    pub dword_8287a0: i32,
    pub message: Option<(String, String)>,
}

fn sub_4f8318_parse_int_prefix(text: &str) -> Option<i32> {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let start = i;
    let mut value = 0i64;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        value = value
            .checked_mul(10)?
            .checked_add(i64::from(bytes[i] - b'0'))?;
        i += 1;
    }
    if i == start {
        return None;
    }
    let signed = if negative { -value } else { value };
    Some(signed as i32)
}

/// `sub_4F8318`: scans argv from the last argument down to index 1.  The
/// switch table compares `argv[i]+1` case-insensitively (`-PatchRestart`
/// matches id 1 and sets `dword_825D40[1] = 1`); otherwise the upper-cased
/// argument must begin with `-D3D` and the remainder must parse with `%d`
/// into `dword_8287A0` while `dword_825D4C = 1`.  All arguments accepted
/// returns 1.  The first rejected argument returns 0 after building the
/// usage buffer and calling MessageBoxA with title "Invalid argument".
pub fn sub_4f8318_upgrade(args: &[&str]) -> Sub4f8318Outcome {
    let mut outcome = Sub4f8318Outcome {
        result: 1,
        option_flags: [0; 8],
        dword_825d4c: 0,
        dword_8287a0: 0,
        message: None,
    };
    let mut v12 = args.len();
    let mut v13 = true;
    while v12 > 1 {
        v12 -= 1;
        v13 = false;
        let arg = args[v12];
        for (name, id, _) in SUB_4F8318_OPTIONS {
            if arg
                .get(1..)
                .map(|tail| tail.eq_ignore_ascii_case(name))
                .unwrap_or(false)
            {
                outcome.option_flags[*id] = 1;
                v13 = true;
                break;
            }
        }
        let upper = arg.to_ascii_uppercase();
        if !v13 && upper.len() >= 4 && &upper[..4] == "-D3D" {
            if let Some(number) = sub_4f8318_parse_int_prefix(&upper[4..]) {
                outcome.dword_825d4c = 1;
                outcome.dword_8287a0 = number;
                v13 = true;
            }
        }
        if !v13 {
            break;
        }
    }
    if v13 {
        return outcome;
    }
    outcome.result = 0;
    let mut text = String::new();
    let _ = write!(
        text,
        "{}\tBuild: {}  {}  E.A. Seattle\n",
        "Need For Speed 4", "Feb 16 2001", "12:29:53"
    );
    text.push_str("  Switch (preceed with dash)\t   \tDescription\n");
    text.push_str("  =====================\t   \t==================================\n");
    for (name, _, desc) in SUB_4F8318_OPTIONS {
        let padding = " ".repeat(35usize.saturating_sub(name.len()));
        let _ = write!(text, "  {}{}\t\t{}\n", name, padding, desc);
    }
    outcome.message = Some(("Invalid argument".to_string(), text));
    outcome
}

// ---------------------------------------------------------------------------
// 0x004FC370 - connection retry dispatch
// ---------------------------------------------------------------------------

/// `sub_4FC370`: `a1 != 0` forces result 4 and clears a3.  If word_82650C is
/// nonzero the dword at a2+4 is read into result: 0 tail-calls
/// `sub_4FBBF0()`; 1 tail-calls `sub_4FC3F0(a3, 0)`; otherwise that dword is
/// returned.  With word_82650C == 0 the forced/initial result is returned.
pub fn sub_4fc370_upgrade(
    a1: u32,
    a2: u32,
    a2_field4: u32,
    a3: u32,
    word_82650c: u16,
    mut read_pending: impl FnMut() -> i32,
    mut handshake: impl FnMut(u32, u32) -> i32,
) -> i32 {
    let mut result = a2 as i32;
    let mut a3 = a3;
    if a1 != 0 {
        result = 4;
        a3 = 0;
    }
    if word_82650c != 0 {
        result = a2_field4 as i32;
        if result == 0 {
            return read_pending();
        }
        if result == 1 {
            return handshake(a3, 0);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00508B90 - display mode selection and post-init
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub508b90Context {
    pub flags116: u32,
    pub size112: i32,
    pub signed_byte117: i8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub508b90State {
    pub dword_5bed00: i32,
    pub dword_5becfc: i32,
    pub dword_828f58: i32,
}

/// `sub_508B90`: a negative byte at context+117, or (low nibble at +116 == 1
/// and size > 0x200000), or size > 0x400000 chooses (5BED00=256, 5BECFC=256);
/// otherwise (128, 256).  It always calls `sub_4F0080`, copies the current
/// tick into `dword_828F58`, and returns that tick.
pub fn sub_508b90_upgrade(
    context: &Sub508b90Context,
    tick: i32,
    mut init_lighting: impl FnMut(),
    state: &mut Sub508b90State,
) -> i32 {
    let high = context.signed_byte117 < 0
        || ((context.flags116 & 0xf) == 1 && context.size112 > 0x20_0000)
        || context.size112 > 0x40_0000;
    if high {
        state.dword_5bed00 = 256;
        state.dword_5becfc = 256;
    } else {
        state.dword_5bed00 = 128;
        state.dword_5becfc = 256;
    }
    init_lighting();
    state.dword_828f58 = tick;
    tick
}

// ---------------------------------------------------------------------------
// 0x005339E0 - fill descriptor words from three colour bytes
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub5339e0Descriptor {
    pub width: i16,
    pub height: i16,
    pub words: Vec<u16>,
}

/// `sub_5339E0`: looks up a descriptor with `(a2, a1)`, computes
/// `height*width` entries, and fills each 16-bit word with
/// `(a4>>3) | 32*(a2>>3) | (((4*(a3>>3)) | 0x80) << 8)`.  Returns the count.
pub fn sub_5339e0_upgrade(
    a1: u32,
    a2: u8,
    a3: u8,
    a4: u8,
    descriptors: &mut [Sub5339e0Descriptor],
    lookup: impl FnOnce(u8, u32) -> Option<usize>,
) -> Option<i32> {
    let index = lookup(a2, a1)?;
    let desc = &mut descriptors[index];
    let count = i32::from(desc.height) * i32::from(desc.width);
    let word =
        u16::from(a4 >> 3) | (u16::from(a2 >> 3) * 32) | (((u16::from(a3 >> 3) * 4) | 0x80) << 8);
    if desc.words.len() < count as usize {
        desc.words.resize(count as usize, 0);
    }
    for slot in desc.words.iter_mut().take(count as usize) {
        *slot = word;
    }
    Some(count)
}

// ---------------------------------------------------------------------------
// 0x004E59A0 - widget slot layout defaults
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4e59a0State {
    pub spacing_142: u16,
    pub count_144: u16,
    pub total_146: u16,
    pub step_148: u16,
    pub word_150: u16,
    pub word_152: u16,
    pub word_154: u16,
    pub word_156: u16,
    pub byte_158: u8,
    pub dword_160: u32,
    pub dword_172: u32,
    pub dword_180: u32,
    pub bytes_132: Vec<u8>,
    pub title_24: Option<String>,
    pub child_backref_172: Option<u32>,
}

impl Default for Sub4e59a0State {
    fn default() -> Self {
        Self {
            spacing_142: 0,
            count_144: 0,
            total_146: 0,
            step_148: 0,
            word_150: 0,
            word_152: 0,
            word_154: 0,
            word_156: 0,
            byte_158: 0,
            dword_160: 0,
            dword_172: 0,
            dword_180: 0,
            bytes_132: Vec::new(),
            title_24: None,
            child_backref_172: None,
        }
    }
}

/// `sub_4E59A0`: clears the cursor/count fields, supplies defaults
/// (spacing 0->10, count 0->1, total 0->280, step 0->16*spacing+8), and when
/// any of the count slot bytes is zero fills all of them with `total/count`.
/// If title (+24) is non-null it appends "_sb", calls `sub_492550` for the
/// context and `sub_47EE80(context, title)` to create the child widget, stores
/// it at +180 and writes the parent pointer at child+172.  Returns `this`.
pub fn sub_4e59a0_upgrade(
    state: &mut Sub4e59a0State,
    self_ptr: u32,
    context: u32,
    mut create_widget: impl FnMut(u32, &str) -> u32,
) -> u32 {
    state.dword_172 = 0;
    state.word_152 = 0;
    state.word_154 = 0;
    state.word_156 = 0;
    state.word_150 = 0;
    state.dword_160 = 0;
    state.byte_158 = 1;
    if state.spacing_142 == 0 {
        state.spacing_142 = 10;
    }
    if state.count_144 == 0 {
        state.count_144 = 1;
    }
    if state.total_146 == 0 {
        state.total_146 = 280;
    }
    if state.step_148 == 0 {
        state.step_148 = state.spacing_142.wrapping_mul(16).wrapping_add(8);
    }
    let count = state.count_144 as usize;
    state.bytes_132.resize(count, 0);
    if state.bytes_132[..count].iter().any(|&b| b == 0) {
        let fill = (state.total_146 as i32 / count as i32) as u8;
        for b in &mut state.bytes_132[..count] {
            *b = fill;
        }
    }
    if let Some(title) = state.title_24.clone() {
        let name = format!("{title}_sb");
        let widget = create_widget(context, &name);
        state.dword_180 = widget;
        state.child_backref_172 = if widget != 0 { Some(self_ptr) } else { None };
    } else {
        state.dword_180 = 0;
    }
    self_ptr
}

// ---------------------------------------------------------------------------
// 0x004E5110 - list-node refit and callback
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4e5110Node {
    pub next: Option<usize>,
    pub prev: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4e5110Event {
    Enter,
    Leave,
    Find {
        this: u32,
        key: i32,
    },
    SizeCall {
        arg: u32,
    },
    Free {
        node: usize,
    },
    Alloc {
        tag: &'static str,
        size: u32,
    },
    CallbackCopy {
        arg_ebx: u32,
        node: usize,
    },
    BlockCopy {
        arg_ebx: u32,
        node: usize,
        size: i32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4e5110World {
    pub valid_object: bool,
    pub this_token: u32,
    pub flag16: i32,
    pub lock_present: bool,
    pub flag24: i32,
    pub head28: Option<usize>,
    pub tail2c: Option<usize>,
    pub find: Option<usize>,
    pub nodes: Vec<Sub4e5110Node>,
    pub size_returns: [i32; 2],
    pub a4_ebx: u32,
    pub copy_callback: bool,
}

fn sub_4e5110_node_addr(index: usize) -> u32 {
    0x0001_0000u32.wrapping_add((index as u32).wrapping_mul(0x100))
}

/// `sub_4E5110`: looks up the node (`sub_4E5880(this, a2, 0)`), and when
/// +16 is zero calls `[this+12]` twice (first with EAX=EBX, second with
/// EAX=&node.data) and refits the node with `first+16` bytes when the first
/// result is larger.  The exact linking writes are mirrored.  Then the ECX
/// callback or `sub_548660(EBX, &node.data, size)` runs, +36 is set to 1,
/// the lock is left, and 1 is returned.  Missing node returns 0 after unlock.
pub fn sub_4e5110_upgrade(
    world: &mut Sub4e5110World,
    key: i32,
    log: &mut Vec<Sub4e5110Event>,
) -> i32 {
    if !world.valid_object {
        return 0;
    }
    let mut held = false;
    if world.lock_present {
        log.push(Sub4e5110Event::Enter);
        held = true;
    }
    log.push(Sub4e5110Event::Find {
        this: world.this_token,
        key,
    });
    let Some(found) = world.find else {
        if held {
            log.push(Sub4e5110Event::Leave);
        }
        return 0;
    };
    let mut used = found;
    let mut v14 = world.flag16;
    if world.flag16 == 0 {
        let first = world.size_returns[0];
        log.push(Sub4e5110Event::SizeCall { arg: world.a4_ebx });
        let second = world.size_returns[1];
        log.push(Sub4e5110Event::SizeCall {
            arg: sub_4e5110_node_addr(found),
        });
        v14 = first;
        if first > second {
            let old_next = world.nodes[found].next;
            let old_prev = world.nodes[found].prev;
            log.push(Sub4e5110Event::Free { node: found });
            let new_index = world.nodes.len();
            world.nodes.push(Sub4e5110Node::default());
            log.push(Sub4e5110Event::Alloc {
                tag: "_sb",
                size: first.wrapping_add(16) as u32,
            });
            world.nodes[new_index].next = old_next;
            if let Some(n) = old_next {
                world.nodes[n].prev = Some(new_index);
            } else {
                world.head28 = Some(new_index);
            }
            world.nodes[new_index].prev = old_next;
            if let Some(p) = old_prev {
                world.nodes[p].next = Some(new_index);
            } else {
                world.tail2c = Some(new_index);
            }
            world.nodes[found].next = None;
            world.nodes[found].prev = None;
            used = new_index;
        }
    }
    if world.copy_callback {
        log.push(Sub4e5110Event::CallbackCopy {
            arg_ebx: world.a4_ebx,
            node: used,
        });
    } else {
        log.push(Sub4e5110Event::BlockCopy {
            arg_ebx: world.a4_ebx,
            node: used,
            size: v14,
        });
    }
    world.flag24 = 1;
    if held {
        log.push(Sub4e5110Event::Leave);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x004E5420 - lookup, copy and finalize an object node
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4e5420Event {
    Acquire(i32, i32),
    Enter,
    Leave,
    Find(i32),
    Copy { dst: u32, src: u32, len: i32 },
    Finalize { this: u32, node: u32 },
    Free(u32),
}

/// `sub_4E5420`: null object returns 0; otherwise `sub_4E5530(a1,a2,a3)` is
/// called (its zero result returns immediately).  The lock at this+32 is
/// taken when present.  `a2 != 0` looks the node up with `sub_4E5880(this,
/// a2, 0)`, otherwise the node is at this+0x28.  A missing node unlocks and
/// returns 0.  A present node gets `sub_548660(&node+12, a4, this+0x10)` when
/// a4 != 0, then `sub_4E58F0(this, node)`, unlock, `sub_545B30(node)` and
/// returns 1.
pub fn sub_4e5420_upgrade(
    valid_object: bool,
    this_token: u32,
    a2: i32,
    a3: i32,
    a4: u32,
    lock_present: bool,
    head_node: u32,
    node_len: i32,
    find_node: Option<u32>,
    mut acquire: impl FnMut(i32, i32) -> i32,
    log: &mut Vec<Sub4e5420Event>,
) -> i32 {
    if !valid_object {
        return 0;
    }
    log.push(Sub4e5420Event::Acquire(a2, a3));
    let acquired = acquire(a2, a3);
    if acquired == 0 {
        return 0;
    }
    let mut held = false;
    if lock_present {
        log.push(Sub4e5420Event::Enter);
        held = true;
    }
    let node = if a2 != 0 {
        log.push(Sub4e5420Event::Find(a2));
        find_node.unwrap_or(0)
    } else {
        head_node
    };
    if node == 0 {
        if held {
            log.push(Sub4e5420Event::Leave);
        }
        return 0;
    }
    if a4 != 0 {
        log.push(Sub4e5420Event::Copy {
            dst: node.wrapping_add(12),
            src: a4,
            len: node_len,
        });
    }
    log.push(Sub4e5420Event::Finalize {
        this: this_token,
        node,
    });
    if held {
        log.push(Sub4e5420Event::Leave);
    }
    log.push(Sub4e5420Event::Free(node));
    1
}

// ---------------------------------------------------------------------------
// 0x004E1130 - build eight input-event codes for a player
// ---------------------------------------------------------------------------

/// `sub_4E1130`: pre-fills an 11-dword buffer through `sub_4E04D0(EAX=a1,
/// EDX=buf, ECX=a3, EBX=(a2!=0))`, writes player-tagged event codes, and
/// submits it through `sub_4E0450(EAX=a1, EDX=buf, EBX=(a2!=0))`.  With the
/// combo gate set the codes are `base+{0x80ff01, 0x7f0001, 0x17f0001,
/// 0x180ff01, 2, 258}`; without it only `base+2` and `base+258`.  The byte
/// at 7C3EC0[136*a2] adds `base+770` (bit 8) and `base+514` (bit 4).  Base is
/// `a2 << 28`.
pub fn sub_4e1130_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    combo: bool,
    flag8: bool,
    flag4: bool,
    mut prefill: impl FnMut(u32, u32, bool, &mut [u32; 11]),
    mut submit: impl FnMut(u32, u32, bool, &[u32; 11]) -> i32,
) -> i32 {
    let mut buf = [0u32; 11];
    let two = a2 != 0;
    prefill(a1, a3, two, &mut buf);
    let base = a2.wrapping_shl(28);
    if combo {
        buf[0] = base.wrapping_add(0x80ff01);
        buf[1] = base.wrapping_add(0x7f0001);
        buf[2] = base.wrapping_add(0x17f0001);
        buf[3] = base.wrapping_add(0x180ff01);
        buf[5] = base.wrapping_add(2);
        buf[6] = base.wrapping_add(258);
    } else {
        buf[2] = base.wrapping_add(2);
        buf[3] = base.wrapping_add(258);
    }
    if flag8 {
        buf[4] = base.wrapping_add(770);
    }
    if flag4 {
        buf[10] = base.wrapping_add(514);
    }
    submit(a1, a3, two, &buf)
}

// ---------------------------------------------------------------------------
// 0x004D3950 - limited quad draw
// ---------------------------------------------------------------------------

/// `sub_4D3950`: returns the `sub_4CEE80` result pointer unchanged unless
/// that UI record has +16 != 0 and +4 == 1.  Then the angular limit is
/// `min(abs(speed1084), *(this+1140)+384)`, `sub_4CEED0(2, v8, &v3)` supplies
/// four dwords `[v3,v4,v5,v6]`, the four corners `(v4,v3), (v6,v3),
/// (v6,v5), (v4,v5)` are drawn between `sub_469170(1, dword_7CB094)` and
/// `sub_4D3A70(limit)`, whose value is returned.
pub fn sub_4d3950_upgrade(
    ui_ptr: u32,
    field4: u32,
    field1: u32,
    speed1084: f32,
    radius: f32,
    state_word: u32,
    mut layout: impl FnMut(i32, i32) -> [i32; 4],
    mut set_state: impl FnMut(u32, u32),
    mut draw: impl FnMut([[i32; 2]; 4]),
    mut draw_scale: impl FnMut(f32) -> u32,
) -> u32 {
    if field4 == 0 || field1 != 1 {
        return ui_ptr;
    }
    let limit = if speed1084.abs() >= radius {
        radius
    } else {
        speed1084.abs()
    };
    let v = layout(2, field1 as i32);
    let quad = [[v[1], v[0]], [v[3], v[0]], [v[3], v[2]], [v[1], v[2]]];
    set_state(1, state_word);
    draw(quad);
    draw_scale(limit)
}

// ---------------------------------------------------------------------------
// 0x004D51C0 - phase-faded quad
// ---------------------------------------------------------------------------

/// `sub_4D51C0`: phase `((a1+a7)%a6)/a6`, doubled `v16` reflected about 1.0
/// when above 1.0, extent factor `max(0.25, 1-v16)*1.5`; alpha is
/// `trunc((1-v16)*255.0)` clamped to 0..255 and merged as `(alpha<<24) |
/// (a8 & 0xFFFFFF)`.  Corners are centred at (a2,a3) with half extents
/// `a4*v13` and `a5*v13`; the optional `sub_469840(color)` runs when
/// `dword_8287C0 & 1` is set, then the four corners are drawn.
pub fn sub_4d51c0_upgrade(
    a1: i32,
    a2: f32,
    a3: f32,
    a4: f32,
    a5: f32,
    a6: i32,
    a7: i32,
    a8: u32,
    flag_bit0: bool,
    mut set_color: impl FnMut(u32),
    mut draw: impl FnMut([[f32; 2]; 4]) -> i32,
) -> i32 {
    let phase = ((a1.wrapping_add(a7) % a6) as f64 / a6 as f64) as f32;
    let mut v16 = phase * 2.0f32;
    if v16 > 1.0f32 {
        v16 = 2.0f32 - v16;
    }
    let v9 = if 1.0f32 - v16 > 0.25f32 {
        1.0f32 - v16
    } else {
        0.25f32
    };
    let v13 = v9 * 1.5f32;
    let raw_alpha = ((1.0f64 - f64::from(v16)) * 255.0).trunc() as i32;
    let alpha = raw_alpha.clamp(0, 255) as u32;
    let color = (alpha << 24) | (a8 & 0x00ff_ffff);
    let hw = a4 * v13;
    let hh = a5 * v13;
    let quad = [
        [a2 - hw, a3 - hh],
        [a2 + hw, a3 - hh],
        [a2 + hw, a3 + hh],
        [a2 - hw, a3 + hh],
    ];
    if flag_bit0 {
        set_color(color);
    }
    draw(quad)
}

// ---------------------------------------------------------------------------
// 0x004F36B0 - six angular extent tests
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4f36b0Object {
    pub byte6: u8,
    pub flags504: u8,
    pub speed128: f32,
    pub dword7c4ccc: i32,
    pub mode160: i32,
    pub f124: f32,
    pub f128: f32,
    pub f132: f32,
    pub f144: f32,
    pub f148: f32,
    pub f152: f32,
}

pub const SUB_4F36B0_EPSILON: f32 = 0.013_888_889;

/// `sub_4F36B0`: first returns 1 when the high-speed flag gate is active and
/// `abs(speed128) > 0.9722222222222222`; mode 2 tail-calls `sub_4F5320`.
/// Otherwise it computes three half-angles `abs(f124/f128/f132)*0.5`, calls
/// `sub_547250` (atan2, returning double) six times in the exact decompiled
/// order, stores each f32 result, and applies the per-mode epsilon tests with
/// `flt_59A465 = 0.013888889`.  Mode 0/other uses any pair; mode 1 checks
/// (v28,v29) then the v30/v25 pair; mode 3 only when a152 > a144 checks
/// (v30,v25) then (v27,v24).
pub fn sub_4f36b0_upgrade(
    obj: &Sub4f36b0Object,
    mut sub_547250: impl FnMut(f32, f32) -> f64,
    mut sub_4f5320: impl FnMut() -> i32,
) -> i32 {
    let pre = (obj.byte6 != 0 && obj.dword7c4ccc != 0 && (obj.flags504 & 4) != 0)
        || ((obj.flags504 & 2) != 0 && (obj.flags504 & 1) == 0);
    if pre && f64::from(obj.speed128.abs()) > 0.9722222222222222 {
        return 1;
    }
    if obj.mode160 == 2 {
        return sub_4f5320();
    }
    let v21 = (f64::from(obj.f124.abs()) * 0.5) as f32;
    let v22 = (f64::from(obj.f128.abs()) * 0.5) as f32;
    let v23 = (f64::from(obj.f132.abs()) * 0.5) as f32;
    let v28 = sub_547250(v23 * obj.f148, v22 * obj.f152) as f32;
    let v29 = sub_547250(v21 * obj.f148, v22 * obj.f144) as f32;
    let v27 = sub_547250(v22 * obj.f152, v23 * obj.f148) as f32;
    let v24 = sub_547250(v21 * obj.f152, v23 * obj.f144) as f32;
    let v30 = sub_547250(v22 * obj.f144, v21 * obj.f148) as f32;
    let v25 = sub_547250(v23 * obj.f144, v21 * obj.f152) as f32;
    let close = |value: f32| value.abs() < SUB_4F36B0_EPSILON;
    let any_pair =
        || (close(v30) && close(v25)) || (close(v28) && close(v29)) || (close(v27) && close(v24));
    let answer = match obj.mode160 {
        0 => any_pair(),
        1 => {
            if close(v28) && close(v29) {
                true
            } else if close(v30) {
                close(v25)
            } else {
                false
            }
        }
        3 => {
            if obj.f152 > obj.f144 {
                if close(v30) && close(v25) {
                    true
                } else if close(v27) {
                    close(v24)
                } else {
                    false
                }
            } else {
                false
            }
        }
        _ => any_pair(),
    };
    i32::from(answer)
}

// ---------------------------------------------------------------------------
// 0x004D7D40 - select a racer under the cursor
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4d7d40Racer {
    pub flags504: u8,
    pub state684: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4d7d40Item {
    pub bounds: [f32; 4],
    pub racer: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4d7d40World {
    pub gate_count: i32,
    pub gate_bit0: u8,
    pub screen_w: i32,
    pub screen_h: i32,
    pub mode: i32,
    pub zoom_gate_8290ac: i32,
    pub racers: Vec<Sub4d7d40Racer>,
    pub groups: Vec<Vec<Sub4d7d40Item>>,
    pub dword_8adbf4: i32,
    pub unk_821b38: i32,
    pub dword_7c4d28: Vec<i32>,
}

/// `sub_4D7D40`: only active when `dword_829060 != 0` and `byte_821B39 & 1`.
/// It clears `dword_8ADBF4`, finds the first inclusive rectangle containing
/// (cursor_x,cursor_y), rejects a racer whose flags504 bit0 is set with
/// state684 3 or 4, and rejects all when mode==2 && zoom gate != 0.  Unless
/// mode>=2 and the cursor lies inside the zoom box `[0.3125w,0.6875w] x
/// [0.91h,0.9975h]`, it clears `unk_821B38`, stores the selected racer at
/// `dword_7C4D28[group]`, calls `sub_43A990(group, racer)` and returns true.
pub fn sub_4d7d40_upgrade(
    world: &mut Sub4d7d40World,
    group: usize,
    cursor_x: i32,
    cursor_y: i32,
    mut on_select: impl FnMut(usize, i32),
) -> bool {
    if world.gate_count == 0 || (world.gate_bit0 & 1) == 0 {
        return false;
    }
    world.dword_8adbf4 = 0;
    let mut hit = None;
    for (i, item) in world.groups[group].iter().enumerate() {
        let b = item.bounds;
        if f64::from(cursor_x) >= f64::from(b[0])
            && f64::from(cursor_y) >= f64::from(b[1])
            && f64::from(cursor_x) <= f64::from(b[2])
            && f64::from(cursor_y) <= f64::from(b[3])
        {
            hit = Some(i);
            break;
        }
    }
    let Some(item_index) = hit else {
        return false;
    };
    let item = world.groups[group][item_index];
    let racer = world.racers[item.racer];
    if (racer.flags504 & 1) != 0 && (racer.state684 == 3 || racer.state684 == 4) {
        return false;
    }
    if world.mode == 2 && world.zoom_gate_8290ac != 0 {
        return false;
    }
    let v6 = f64::from(world.screen_w) * 0.3125;
    let v7 = f64::from(world.screen_w) * 0.6875;
    let v4 = f64::from(world.screen_h) * 0.91;
    let v5 = f64::from(world.screen_h) * 0.9975;
    let inside_zoom = f64::from(cursor_x) >= v6
        && f64::from(cursor_x) <= v7
        && f64::from(cursor_y) >= v4
        && f64::from(cursor_y) <= v5;
    if world.mode < 2 || !inside_zoom {
        world.unk_821b38 = 0;
        world.dword_7c4d28[group] = item.racer as i32;
        on_select(group, item.racer as i32);
        true
    } else {
        false
    }
}

// ---------------------------------------------------------------------------
// 0x004F0A70 - triangle visibility and linked-list append
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4f0a70Vertex {
    pub x: f32,
    pub y: f32,
    pub color: u32,
    pub u: f32,
    pub v: f32,
    pub flags20: u8,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub4f0a70Face {
    pub flag7: u8,
    pub verts: [usize; 3],
    pub texture_index: u16,
    pub next: Option<usize>,
    pub texture_ptr: u32,
    pub colors: [u32; 3],
    pub uv: [f32; 6],
    pub uv_source: u32,
    pub extra_colors: [u32; 3],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub4f0a70World {
    pub vertices: Vec<Sub4f0a70Vertex>,
    pub faces: Vec<Sub4f0a70Face>,
    pub texture_table: Vec<u32>,
    pub head: Option<usize>,
    pub tail: Option<usize>,
}

fn sub_4f0a70_visible(world: &Sub4f0a70World, face_index: usize, dword_823c88: i32) -> bool {
    let face = &world.faces[face_index];
    if face.flag7 & 1 != 0 {
        return false;
    }
    let v0 = &world.vertices[face.verts[0]];
    let v1 = &world.vertices[face.verts[1]];
    let v2 = &world.vertices[face.verts[2]];
    if (v0.flags20 | v1.flags20 | v2.flags20) & 0x10 != 0 {
        return false;
    }
    let lhs = (v0.y - v1.y) * (v2.x - v1.x);
    let rhs = (v2.y - v1.y) * (v0.x - v1.x);
    dword_823c88 != i32::from(lhs > rhs)
}

/// `sub_4F0A70`: walks `count` faces starting at `group_start`.  A face is
/// visible when flag7 bit0 is clear, the OR of the three vertex flags20 has
/// bit 0x10 clear, and `dword_823C88 != (lhs > rhs)`.  It is accepted when
/// visibility is false, (`flag7 & 0x20 == 0 || dword_823C90 == 1`) and the
/// AND of the three vertex flags20 is zero.  Accepted faces enter the linked
/// list (head/tail), get flag7 |= 0x80, a texture pointer (flag7 & 0x10
/// overrides with dword_823CAC, otherwise `texture_table[(face+6)&0x3F]`),
/// three vertex colours (flag7 & 2 overlays the low 24 bits with
/// `| dword_5BD010`), optional UV copy from the three vertices and three
/// `dword_5BCFFC`/`dword_5BD008` extra colours when a3 != 0 and flag7 & 4 ==
/// 0, else a3 == 0 clears flag7 bit 0x40.
pub fn sub_4f0a70_upgrade(
    world: &mut Sub4f0a70World,
    group_start: usize,
    count: usize,
    a3: u32,
    dword_823c88: i32,
    dword_823c90: i32,
    dword_823cac: u32,
    dword_5bd010: u32,
    dword_5bcffc: u32,
    dword_5bd008: u32,
) -> i32 {
    if count == 0 {
        return 0;
    }
    let mut current_vis = sub_4f0a70_visible(world, group_start, dword_823c88);
    let mut next_vis = current_vis;
    for i in 0..count {
        let face_index = group_start + i;
        if i + 1 < count {
            next_vis = sub_4f0a70_visible(world, face_index + 1, dword_823c88);
        }
        let flag7 = world.faces[face_index].flag7;
        let verts = world.faces[face_index].verts;
        let vertex_flags_and = world.vertices[verts[0]].flags20
            & world.vertices[verts[1]].flags20
            & world.vertices[verts[2]].flags20;
        if !current_vis && (flag7 & 0x20 == 0 || dword_823c90 == 1) && vertex_flags_and == 0 {
            if let Some(tail) = world.tail {
                world.faces[tail].next = Some(face_index);
            } else {
                world.head = Some(face_index);
            }
            world.tail = Some(face_index);
            let texture_index = world.faces[face_index].texture_index as usize & 0x3F;
            let table_value = world.texture_table.get(texture_index).copied().unwrap_or(0);
            let vertex_colors = [
                world.vertices[verts[0]].color,
                world.vertices[verts[1]].color,
                world.vertices[verts[2]].color,
            ];
            let face = &mut world.faces[face_index];
            face.flag7 |= 0x80;
            face.texture_ptr = if face.flag7 & 0x10 != 0 {
                dword_823cac
            } else {
                table_value
            };
            face.colors = if face.flag7 & 2 != 0 {
                vertex_colors.map(|c| (c & 0x00ff_ffff) | dword_5bd010)
            } else {
                vertex_colors
            };
            if a3 != 0 {
                if face.flag7 & 4 == 0 {
                    face.flag7 |= 0x40;
                    let v0 = world.vertices[verts[0]];
                    let v1 = world.vertices[verts[1]];
                    let v2 = world.vertices[verts[2]];
                    face.uv = [v0.u, v0.v, v1.u, v1.v, v2.u, v2.v];
                    face.uv_source = a3;
                    let extra = if face.flag7 & 8 != 0 {
                        dword_5bd008
                    } else {
                        dword_5bcffc
                    };
                    face.extra_colors = [extra; 3];
                }
            } else {
                face.flag7 &= !0x40;
            }
        }
        current_vis = next_vis;
    }
    count as i32
}

// ---------------------------------------------------------------------------
// 0x004FB2F0 - registry PBA executable query
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4fb2f0Event {
    Open { subkey: &'static str },
    Query { value_name: String, size: u32 },
    Close,
}

/// `sub_4FB2F0`: null data or size 0 returns null before any registry call.
/// Otherwise it opens `SOFTWARE\\Electronic Arts\\Network Play System\\PBA`
/// (return value not branched on), sets Type=1, queries `value_name` with
/// `cbData=size`; a nonzero query status returns null without closing; on
/// success it closes the key and returns the data pointer.
pub fn sub_4fb2f0_upgrade(
    data_pointer: Option<u32>,
    size: u32,
    open_result: i32,
    query_result: i32,
    value_name: &str,
    value_type: &mut u32,
    log: &mut Vec<Sub4fb2f0Event>,
) -> Option<u32> {
    let _ = open_result;
    let data = data_pointer?;
    if size == 0 {
        return None;
    }
    log.push(Sub4fb2f0Event::Open {
        subkey: "SOFTWARE\\Electronic Arts\\Network Play System\\PBA",
    });
    *value_type = 1;
    log.push(Sub4fb2f0Event::Query {
        value_name: value_name.to_string(),
        size,
    });
    if query_result != 0 {
        return None;
    }
    log.push(Sub4fb2f0Event::Close);
    Some(data)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn fbits(x: f32) -> u32 {
        x.to_bits()
    }

    #[test]
    fn retail_align_upgrade23_sub_4dace0_clip_and_packet() {
        let bounds = Sub4dace0Bounds {
            min_x: 0,
            max_x: 100,
            min_y: 0,
            max_y: 200,
            max_z: 0x3f80_0000,
        };
        let mut calls = Vec::new();
        let mut drawn = None;
        let (flags, vertices) = sub_4dace0_upgrade(
            -1,
            10,
            101,
            10,
            0xAABBCCDD,
            SUB_4DACE0_TEMPLATE_Z,
            &bounds,
            false,
            |a, b| calls.push((a, b)),
            |v| drawn = Some(*v),
        );
        assert_eq!(flags, [1, 2]);
        assert_eq!(calls, vec![(1, 0)]);
        assert_eq!(vertices[0][3], 0x3f7f_ff00);
        assert_eq!(vertices[1][4], 0xAABBCCDD);
        assert_eq!(vertices[0][5], 1);
        assert_eq!(vertices[1][5], 2);
        assert_eq!(drawn.unwrap(), vertices);
        let b2 = Sub4dace0Bounds {
            max_z: 0x3f7f_ff00,
            ..bounds
        };
        let (f, _) =
            sub_4dace0_upgrade(5, 10, 5, 10, 0, 0x3f7f_ff00, &b2, false, |_, _| {}, |_| {});
        assert_eq!(f, [16, 16]);
        let (f, _) = sub_4dace0_upgrade(
            5,
            10,
            50,
            10,
            0,
            SUB_4DACE0_TEMPLATE_Z,
            &bounds,
            true,
            |_, _| {},
            |_| {},
        );
        assert_eq!(f, [16, 0]);
        let (f, _) = sub_4dace0_upgrade(
            -1,
            -1,
            200,
            500,
            0,
            SUB_4DACE0_TEMPLATE_Z,
            &bounds,
            false,
            |_, _| {},
            |_| {},
        );
        assert_eq!(f, [9, 6]);
    }

    #[test]
    fn retail_align_upgrade23_sub_4d12c0_clip_uv_and_states() {
        let mut states = Vec::new();
        let mut drawn = None;
        let (ret, quad) = sub_4d12c0_upgrade(
            [0.0, 0.0, 100.0, 100.0],
            -10.0,
            20.0,
            120.0,
            90.0,
            0.0,
            0.0,
            1.0,
            1.0,
            0x11223344,
            0x11,
            0x22,
            true,
            true,
            |a, b| states.push((a, b)),
            |v| drawn = Some(*v),
        );
        assert_eq!(ret, 0);
        assert_eq!(states, vec![(1, 0x11), (0x2bf, 1), (0x2bf, 0)]);
        let v = quad.unwrap();
        assert_eq!(v, drawn.unwrap());
        assert_eq!(v[0][0], fbits(20.0));
        assert_eq!(v[0][1], fbits(0.0));
        assert_eq!(v[0][6], fbits(0.0));
        assert_eq!(v[0][7], fbits(10.0 / 130.0));
        assert_eq!(v[1][0], fbits(90.0));
        assert_eq!(v[2][1], fbits(99.0));
        assert_eq!(v[2][7], fbits((99.0 - 120.0) / 130.0 + 1.0));
        assert_eq!(v[3][6], fbits(0.0));
        for vertex in v {
            assert_eq!(vertex[4], 0x11223344);
        }
        let mut states2 = Vec::new();
        let (ret, none) = sub_4d12c0_upgrade(
            [0.0, 0.0, 10.0, 10.0],
            20.0,
            20.0,
            30.0,
            30.0,
            0.0,
            0.0,
            1.0,
            1.0,
            0,
            0,
            0,
            false,
            false,
            |a, b| states2.push((a, b)),
            |_| {},
        );
        assert_eq!(ret, 1);
        assert!(none.is_none());
        assert!(states2.is_empty());
    }

    #[test]
    fn retail_align_upgrade23_sub_4d0310_parses_five_hud_files() {
        let mut arrays = Sub4d0310Arrays::default();
        for i in 0..640 {
            arrays.c0[i] = 1000.0 + i as f32;
        }
        let mut strings = Vec::new();
        for i in 0..5 {
            let mut s = String::new();
            for j in 0..16 {
                s.push_str(&format!(
                    "L: {} {} {} {}\n",
                    10.0 * j as f32 + i as f32,
                    100.0 * j as f32 + i as f32,
                    0.5,
                    0.25
                ));
            }
            strings.push(s);
        }
        let contents: [&str; 5] = [
            &strings[0],
            &strings[1],
            &strings[2],
            &strings[3],
            &strings[4],
        ];
        let mut opened = Vec::new();
        assert_eq!(
            sub_4d0310_upgrade(&mut arrays, "cfg/", &contents, &mut opened),
            4
        );
        assert_eq!(opened.len(), 5);
        for i in 0..5 {
            assert!(opened[i].ends_with(&format!("hud{i}.pos")));
            for j in 0..16 {
                let idx = 40 * j + 8 * i;
                assert_eq!(arrays.bc[idx + 1], 10.0 * j as f32 + i as f32);
                assert_eq!(arrays.bc[idx], 100.0 * j as f32 + i as f32);
                assert_eq!(arrays.c8[idx], 1000.5 + idx as f32);
                assert_eq!(arrays.c4[idx], arrays.bc[idx] + 0.25);
            }
        }
    }

    #[test]
    fn retail_align_upgrade23_sub_4def50_identity_parse_and_trace() {
        let mut log = Vec::new();
        let (ret, table) = sub_4def50_upgrade("root/", false, None, None, 0, &mut log);
        assert_eq!(ret, 255);
        assert_eq!(table, std::array::from_fn(|i| i as u8));
        assert!(log.contains(&Sub4def50Event::Probe("root/accel.txt".to_string())));
        assert!(!log.iter().any(|e| matches!(e, Sub4def50Event::Open(_))));
        let mut log2 = Vec::new();
        let (ret2, table2) = sub_4def50_upgrade("r", true, None, None, 0, &mut log2);
        assert_eq!(ret2, 255);
        assert_eq!(table2[0], 0);
        assert!(log2.contains(&Sub4def50Event::Open("raccel.txt".to_string())));
        let mut tokens = vec!["0".to_string(); 256];
        tokens[0] = "0x10".to_string();
        tokens[1] = "-5".to_string();
        tokens[2] = "010".to_string();
        tokens[3] = "255".to_string();
        tokens[255] = "7".to_string();
        let text = tokens.join(" ");
        let mut log3 = Vec::new();
        let (ret3, table3) = sub_4def50_upgrade("r", true, Some(0x44), Some(&text), 9, &mut log3);
        assert_eq!(ret3, 9);
        assert_eq!(
            (table3[0], table3[1], table3[2], table3[3], table3[255]),
            (16, 251, 8, 255, 7)
        );
        assert_eq!(log3.last(), Some(&Sub4def50Event::Close(0x44)));
    }

    #[test]
    fn retail_align_upgrade23_sub_4e1890_rows() {
        let mut records = [Upgrade23GlowRecord::default(); 32];
        records[0] = Upgrade23GlowRecord {
            packed: 0x80ff_0102,
            offset4: -123,
            at6: 7,
            at7: 8,
            value: 3.5,
            at12: -129,
            at16: 128,
            at20: -7,
        };
        let mut writes = Vec::new();
        let ret = sub_4e1890_upgrade(&records, "tracks.ini", |section, key, value, file| {
            writes.push((
                section.to_string(),
                key.to_string(),
                value.to_string(),
                file.to_string(),
            ));
        });
        assert_eq!(ret, 31);
        assert_eq!(writes.len(), 32);
        assert_eq!(
            writes[0],
            (
                "track glows".to_string(),
                "glow0".to_string(),
                "[128,255,1,2], -123, 7, 8, 3.50, (-2, 2), T-7".to_string(),
                "tracks.ini".to_string()
            )
        );
        assert_eq!(writes[31].1, "glow31");
    }

    #[test]
    fn retail_align_upgrade23_sub_4e6380_label_and_background() {
        let fields = Sub4e6380Fields {
            word10: 100 << 16,
            word12: 128 << 16,
            word144: 40 << 16,
            text_88: Some(0x9000),
            flag_92: 0,
        };
        let mut log = Vec::new();
        assert_eq!(
            sub_4e6380_upgrade(&fields, true, true, 0, &mut log),
            0x4e63_80
        );
        assert_eq!(
            log,
            vec![
                Sub4e6380Event::BgMode1(-12701608, -16777028),
                Sub4e6380Event::Text {
                    ptr: 0x9000,
                    x: 120,
                    y: 112,
                    a4: 0,
                    a5: 2,
                    color: -1
                },
                Sub4e6380Event::Emit(-16757826),
            ]
        );
        let fields2 = Sub4e6380Fields {
            flag_92: 1,
            text_88: None,
            ..fields
        };
        let mut log2 = Vec::new();
        assert_eq!(
            sub_4e6380_upgrade(&fields2, false, false, 0x77, &mut log2),
            0x77
        );
        assert_eq!(
            log2[0],
            Sub4e6380Event::BgMode2(-12701608, -12701608, -16777028, -16777028)
        );
        assert_eq!(log2.last(), Some(&Sub4e6380Event::Emit(-16757826)));
        assert_eq!(log2.len(), 3);
    }

    #[test]
    fn retail_align_upgrade23_sub_4e6e00_allocation_and_step_args() {
        let mut owner = None;
        let mut steps = Vec::new();
        let result = sub_4e6e00_upgrade(
            11,
            22,
            33,
            44,
            || Some(0x1000),
            |ptr, second, seed, base, param| {
                steps.push((ptr, second, seed, base, param));
                7
            },
            &mut owner,
        );
        assert_eq!(result, Some(([24, 1, 0, 44, 11, 22, 33, 7], 0x1000)));
        assert_eq!(steps, vec![(0x1000, 0x1020, 30, 40, 9.0)]);
        assert_eq!(owner, Some(0x1000));
        let mut owner2 = Some(5);
        let mut called = false;
        assert!(sub_4e6e00_upgrade(
            1,
            2,
            3,
            4,
            || None,
            |_, _, _, _, _| {
                called = true;
                0
            },
            &mut owner2
        )
        .is_none());
        assert!(!called);
        assert_eq!(owner2, Some(5));
    }

    #[test]
    fn retail_align_upgrade23_sub_4edc50_modes_and_words() {
        let mut log = Vec::new();
        assert_eq!(
            sub_4edc50_upgrade(3, 0x10, &[1, 2], 0x4000, 2, 2, 0x9000, &mut log),
            Sub4edc50Outcome::Copied { buffer: 0x4000 }
        );
        assert_eq!(
            log,
            vec![Sub4edc50Call::Handler {
                a1: 0x10,
                buffer: 0x4000,
                third: 0
            }]
        );
        let mut log7 = Vec::new();
        let src = [-32768i16, -1, 0, 1, 32767, -12345];
        assert_eq!(
            sub_4edc50_upgrade(7, 0x10, &src, 0, 6, 1, 0x9000, &mut log7),
            Sub4edc50Outcome::Converted {
                buffer: 0x9000,
                words: vec![0xF000, 0xFFFF, 0, 0, 0, 0xF9F3]
            }
        );
        assert_eq!(log7[0], Sub4edc50Call::Alloc { tag: "", size: 12 });
        assert_eq!(
            log7[1],
            Sub4edc50Call::Handler {
                a1: 0x10,
                buffer: 0x9000,
                third: 0
            }
        );
        assert_eq!(log7[2], Sub4edc50Call::Free { buffer: 0x9000 });
        let mut log5 = Vec::new();
        assert_eq!(
            sub_4edc50_upgrade(5, 1, &[], 0, 0, 0, 0, &mut log5),
            Sub4edc50Outcome::Invalid
        );
        assert_eq!(
            log5,
            vec![Sub4edc50Call::Invalid {
                message: "Invalid car texture type"
            }]
        );
    }

    #[test]
    fn retail_align_upgrade23_sub_4f21a0_claim_gate_and_payload() {
        let mut state = Sub4f21a0State::default();
        let mut log = Vec::new();
        sub_4f21a0_upgrade(&mut state, 3, &mut log);
        assert_eq!(state.slots[3], 2);
        assert_eq!(state.word_8264c2, 1);
        assert_eq!(
            log,
            vec![
                Sub4f21a0Event::Run2ca0,
                Sub4f21a0Event::Enter,
                Sub4f21a0Event::Leave,
                Sub4f21a0Event::Notify {
                    first: 0,
                    bytes: vec![17, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0]
                }
            ]
        );
        let mut log2 = Vec::new();
        sub_4f21a0_upgrade(&mut state, 3, &mut log2);
        assert_eq!(
            log2,
            vec![
                Sub4f21a0Event::Run2ca0,
                Sub4f21a0Event::Enter,
                Sub4f21a0Event::Leave
            ]
        );
        let mut no_gate = Sub4f21a0State {
            gate: 1,
            ..Default::default()
        };
        let mut log3 = Vec::new();
        sub_4f21a0_upgrade(&mut no_gate, 0, &mut log3);
        assert_eq!(log3, vec![Sub4f21a0Event::Run2ca0]);
        let mut log4 = Vec::new();
        sub_4f21a0_upgrade(&mut no_gate, 8, &mut log4);
        assert_eq!(log4, vec![Sub4f21a0Event::Run2ca0]);
    }

    #[test]
    fn retail_align_upgrade23_sub_4f3070_query_and_copy() {
        let mut log = Vec::new();
        assert_eq!(sub_4f3070_upgrade(false, 0, 4, true, &mut log), 0);
        assert_eq!(log, vec![Sub4f3070Call::Probe]);
        for (result, expected) in [
            (0u32, 3u32),
            (1, 0),
            (7, 0),
            (8, 3),
            (9, 0),
            (602, 0),
            (603, 3),
            (604, 0),
        ] {
            let mut l = Vec::new();
            assert_eq!(sub_4f3070_upgrade(true, result, 3, false, &mut l), expected);
            assert_eq!(l.len(), 2);
            assert_eq!(
                l[1],
                Sub4f3070Call::Query {
                    a: 0,
                    b: 0,
                    buffer_head: 264,
                    size: 6592
                }
            );
        }
        let mut l = Vec::new();
        assert_eq!(sub_4f3070_upgrade(true, 8, 2, true, &mut l), 2);
        assert_eq!(
            l[2],
            Sub4f3070Call::Copy {
                index: 0,
                zero_offset: 20
            }
        );
        assert_eq!(
            l[3],
            Sub4f3070Call::Copy {
                index: 1,
                zero_offset: 41
            }
        );
    }

    #[test]
    fn retail_align_upgrade23_sub_4f73b0_order_and_thresholds() {
        let fade = [
            0.25f32, 0.25, 0.5, 1.0, 20.0, 1.0, 35.0, 1.0, 1.0, 2.0, 19.0, 10.0, 9.0,
        ];
        let mut log = Vec::new();
        assert_eq!(sub_4f73b0_upgrade(&fade, [false; 6], 0, 0, 0, &mut log), 0);
        let fades: Vec<f32> = log
            .iter()
            .filter_map(|(n, v)| (*n == "4E7B80").then(|| v.unwrap()))
            .collect();
        assert_eq!(
            fades,
            vec![0.25, 0.5, 1.0, 2.0, 22.0, 23.0, 58.0, 59.0, 60.0, 62.0, 100.0]
        );
        assert_eq!(log.last(), Some(&("4E7B80", Some(100.0))));
        let mut log2 = Vec::new();
        assert_eq!(
            sub_4f73b0_upgrade(
                &fade,
                [false, false, true, false, false, false],
                0,
                0,
                0,
                &mut log2
            ),
            1
        );
        assert_eq!(log2.last(), Some(&("4F7340", None)));
        assert_eq!(log2.iter().filter(|(n, _)| *n == "4E7B80").count(), 3);
        let mut log3 = Vec::new();
        assert_eq!(sub_4f73b0_upgrade(&fade, [false; 6], 0, 1, 0, &mut log3), 1);
        assert_eq!(log3.last(), Some(&("444220", None)));
        let mut log4 = Vec::new();
        assert_eq!(sub_4f73b0_upgrade(&fade, [false; 6], 0, 0, 1, &mut log4), 1);
        assert_eq!(log4.last(), Some(&("520F20", None)));
    }

    #[test]
    fn retail_align_upgrade23_sub_4f8318_cli_and_usage() {
        let ok = sub_4f8318_upgrade(&["prog"]);
        assert_eq!(ok.result, 1);
        assert!(ok.message.is_none());
        let ok2 = sub_4f8318_upgrade(&["prog", "-d3d42", "-PATCHRESTART"]);
        assert_eq!(ok2.result, 1);
        assert_eq!(ok2.option_flags[1], 1);
        assert_eq!((ok2.dword_825d4c, ok2.dword_8287a0), (1, 42));
        let bad = sub_4f8318_upgrade(&["prog", "-D3D", "x"]);
        assert_eq!(bad.result, 0);
        let (title, text) = bad.message.unwrap();
        assert_eq!(title, "Invalid argument");
        assert!(text.contains("Need For Speed 4\tBuild: Feb 16 2001  12:29:53  E.A. Seattle\n"));
        assert!(text.contains("  Switch (preceed with dash)\t   \tDescription\n"));
        assert!(text.contains("  =====================\t   \t==================================\n"));
        assert!(text.contains("  PatchRestart                       \t\t\n"));
        assert_eq!(sub_4f8318_upgrade(&["prog", "-D3Dx"]).result, 0);
    }

    #[test]
    fn retail_align_upgrade23_sub_4fc370_dispatch() {
        let mut pending = 0;
        let mut hs = None;
        assert_eq!(
            sub_4fc370_upgrade(
                0,
                0x1234,
                2,
                9,
                0,
                || {
                    pending += 1;
                    77
                },
                |a, b| {
                    hs = Some((a, b));
                    88
                }
            ),
            0x1234
        );
        assert_eq!(pending, 0);
        assert_eq!(hs, None);
        assert_eq!(sub_4fc370_upgrade(1, 0x1234, 2, 9, 0, || 0, |_, _| 0), 4);
        assert_eq!(
            sub_4fc370_upgrade(
                0,
                0x1234,
                0,
                9,
                1,
                || {
                    pending += 1;
                    0x55
                },
                |_, _| 0
            ),
            0x55
        );
        assert_eq!(pending, 1);
        let mut h = Vec::new();
        assert_eq!(
            sub_4fc370_upgrade(
                1,
                0x1234,
                1,
                0xABCD,
                1,
                || 0,
                |a, b| {
                    h.push((a, b));
                    0x66
                }
            ),
            0x66
        );
        assert_eq!(h, vec![(0, 0)]);
        assert_eq!(sub_4fc370_upgrade(0, 0x1234, 7, 1, 1, || 0, |_, _| 0), 7);
    }

    #[test]
    fn retail_align_upgrade23_sub_508b90_mode_selection() {
        let mut state = Sub508b90State::default();
        let mut inits = 0;
        let low = Sub508b90Context {
            flags116: 2,
            size112: 0x200000,
            signed_byte117: 0,
        };
        assert_eq!(
            sub_508b90_upgrade(&low, 123, || inits += 1, &mut state),
            123
        );
        assert_eq!(
            (state.dword_5bed00, state.dword_5becfc, state.dword_828f58),
            (128, 256, 123)
        );
        assert_eq!(inits, 1);
        for ctx in [
            Sub508b90Context {
                signed_byte117: -1,
                ..low
            },
            Sub508b90Context {
                flags116: 1,
                size112: 0x200001,
                ..low
            },
            Sub508b90Context {
                size112: 0x400001,
                ..low
            },
        ] {
            let mut st = Sub508b90State::default();
            sub_508b90_upgrade(&ctx, 1, || {}, &mut st);
            assert_eq!((st.dword_5bed00, st.dword_5becfc), (256, 256));
        }
        let mut st = Sub508b90State::default();
        let borderline = Sub508b90Context {
            flags116: 0x10,
            size112: 0x400000,
            signed_byte117: 0,
        };
        sub_508b90_upgrade(&borderline, 1, || {}, &mut st);
        assert_eq!(st.dword_5bed00, 128);
    }

    #[test]
    fn retail_align_upgrade23_sub_5339e0_lookup_and_words() {
        let mut descriptors = vec![
            Sub5339e0Descriptor {
                width: 4,
                height: 3,
                words: vec![0xEE; 20],
            },
            Sub5339e0Descriptor {
                width: 2,
                height: 2,
                words: vec![0xDD; 8],
            },
        ];
        let looked = RefCell::new(Vec::new());
        let ret = sub_5339e0_upgrade(0x1234, 168, 32, 24, &mut descriptors, |a, b| {
            looked.borrow_mut().push((a, b));
            Some(0)
        });
        assert_eq!(ret, Some(12));
        assert_eq!(*looked.borrow(), vec![(168, 0x1234)]);
        assert!(descriptors[0].words[..12].iter().all(|&w| w == 0x92A3));
        assert!(descriptors[0].words[12..].iter().all(|&w| w == 0xEE));
        assert!(descriptors[1].words.iter().all(|&w| w == 0xDD));
        assert_eq!(
            sub_5339e0_upgrade(1, 0, 0, 0, &mut descriptors, |_, _| None),
            None
        );
    }

    #[test]
    fn retail_align_upgrade23_sub_4e59a0_defaults_and_widget() {
        let mut state = Sub4e59a0State {
            word_150: 5,
            word_156: 6,
            dword_160: 7,
            dword_172: 8,
            bytes_132: vec![0],
            ..Default::default()
        };
        let mut created = Vec::new();
        assert_eq!(
            sub_4e59a0_upgrade(&mut state, 0x5000, 0x7777, |ctx, name| {
                created.push((ctx, name.to_string()));
                0
            }),
            0x5000
        );
        assert_eq!(
            (
                state.spacing_142,
                state.count_144,
                state.total_146,
                state.step_148
            ),
            (10, 1, 280, 168)
        );
        assert_eq!(state.bytes_132, vec![24u8]);
        assert_eq!(
            (
                state.word_150,
                state.word_152,
                state.word_154,
                state.word_156
            ),
            (0, 0, 0, 0)
        );
        assert_eq!(
            (
                state.byte_158,
                state.dword_160,
                state.dword_172,
                state.dword_180
            ),
            (1, 0, 0, 0)
        );
        assert!(created.is_empty());
        let mut state2 = Sub4e59a0State {
            spacing_142: 7,
            count_144: 3,
            total_146: 100,
            bytes_132: vec![0, 5, 6],
            title_24: Some("Panel".to_string()),
            ..Default::default()
        };
        let mut created2 = Vec::new();
        sub_4e59a0_upgrade(&mut state2, 0x5000, 0x7777, |ctx, name| {
            created2.push((ctx, name.to_string()));
            0xA000
        });
        assert_eq!(state2.step_148, 120);
        assert_eq!(state2.bytes_132, vec![33, 33, 33]);
        assert_eq!(created2, vec![(0x7777, "Panel_sb".to_string())]);
        assert_eq!(state2.dword_180, 0xA000);
        assert_eq!(state2.child_backref_172, Some(0x5000));
        let mut state3 = Sub4e59a0State {
            count_144: 3,
            total_146: 100,
            bytes_132: vec![5, 6, 7],
            ..Default::default()
        };
        sub_4e59a0_upgrade(&mut state3, 1, 2, |_, _| 0);
        assert_eq!(state3.bytes_132, vec![5, 6, 7]);
    }

    #[test]
    fn retail_align_upgrade23_sub_4e5110_refit_links_and_callbacks() {
        let mut world = Sub4e5110World {
            valid_object: false,
            this_token: 0x5000,
            flag16: 0,
            lock_present: true,
            flag24: 0,
            head28: None,
            tail2c: None,
            find: None,
            nodes: vec![],
            size_returns: [10, 20],
            a4_ebx: 0x2222,
            copy_callback: false,
        };
        let mut log = Vec::new();
        assert_eq!(sub_4e5110_upgrade(&mut world, 9, &mut log), 0);
        assert!(log.is_empty());
        world.valid_object = true;
        world.find = Some(0);
        world.nodes = vec![Sub4e5110Node::default()];
        let mut log2 = Vec::new();
        assert_eq!(sub_4e5110_upgrade(&mut world, 9, &mut log2), 1);
        assert_eq!(world.flag24, 1);
        assert_eq!(
            log2,
            vec![
                Sub4e5110Event::Enter,
                Sub4e5110Event::Find {
                    this: 0x5000,
                    key: 9
                },
                Sub4e5110Event::SizeCall { arg: 0x2222 },
                Sub4e5110Event::SizeCall { arg: 0x0001_0000 },
                Sub4e5110Event::BlockCopy {
                    arg_ebx: 0x2222,
                    node: 0,
                    size: 10
                },
                Sub4e5110Event::Leave,
            ]
        );
        let mut world2 = Sub4e5110World {
            valid_object: true,
            this_token: 0x5000,
            flag16: 0,
            lock_present: false,
            flag24: 0,
            head28: Some(0),
            tail2c: Some(1),
            find: Some(0),
            nodes: vec![
                Sub4e5110Node {
                    next: Some(1),
                    prev: None,
                },
                Sub4e5110Node {
                    next: None,
                    prev: Some(0),
                },
            ],
            size_returns: [50, 10],
            a4_ebx: 5,
            copy_callback: false,
        };
        let mut log3 = Vec::new();
        assert_eq!(sub_4e5110_upgrade(&mut world2, 1, &mut log3), 1);
        assert!(log3.contains(&Sub4e5110Event::Free { node: 0 }));
        assert!(log3.contains(&Sub4e5110Event::Alloc {
            tag: "_sb",
            size: 66
        }));
        assert!(world2.nodes.len() == 3);
        assert_eq!(world2.nodes[2].next, Some(1));
        assert_eq!(world2.nodes[2].prev, Some(1));
        assert_eq!(world2.nodes[1].prev, Some(2));
        assert_eq!(world2.head28, Some(0));
        assert_eq!(world2.tail2c, Some(2));
        let mut world3 = Sub4e5110World {
            valid_object: true,
            this_token: 0x5000,
            flag16: 7,
            lock_present: false,
            flag24: 0,
            head28: None,
            tail2c: None,
            find: Some(0),
            nodes: vec![Sub4e5110Node::default()],
            size_returns: [99, 1],
            a4_ebx: 5,
            copy_callback: true,
        };
        let mut log4 = Vec::new();
        assert_eq!(sub_4e5110_upgrade(&mut world3, 1, &mut log4), 1);
        assert_eq!(
            log4,
            vec![
                Sub4e5110Event::Find {
                    this: 0x5000,
                    key: 1
                },
                Sub4e5110Event::CallbackCopy {
                    arg_ebx: 5,
                    node: 0
                },
            ]
        );
    }

    #[test]
    fn retail_align_upgrade23_sub_4e5420_paths_and_order() {
        let mut log = Vec::new();
        assert_eq!(
            sub_4e5420_upgrade(
                false,
                0x5000,
                1,
                2,
                3,
                true,
                0,
                16,
                None,
                |_, _| 1,
                &mut log
            ),
            0
        );
        assert!(log.is_empty());
        let mut log2 = Vec::new();
        let mut acq2 = Vec::new();
        assert_eq!(
            sub_4e5420_upgrade(
                true,
                0x5000,
                1,
                2,
                0,
                true,
                0xAA,
                16,
                None,
                |a, b| {
                    acq2.push((a + b, b));
                    1
                },
                &mut log2
            ),
            0
        );
        assert_eq!(acq2, vec![(3, 2)]);
        assert_eq!(log2[0], Sub4e5420Event::Acquire(1, 2));
        assert!(log2.contains(&Sub4e5420Event::Find(1)));
        assert_eq!(log2.last(), Some(&Sub4e5420Event::Leave));
        let mut log3 = Vec::new();
        let mut acq3 = Vec::new();
        let ret = sub_4e5420_upgrade(
            true,
            0x5000,
            0,
            2,
            0xBB,
            true,
            0xAA,
            16,
            None,
            |a, b| {
                acq3.push((a, b));
                1
            },
            &mut log3,
        );
        assert_eq!(ret, 1);
        assert_eq!(acq3, vec![(0, 2)]);
        assert_eq!(
            log3,
            vec![
                Sub4e5420Event::Acquire(0, 2),
                Sub4e5420Event::Enter,
                Sub4e5420Event::Copy {
                    dst: 0xB6,
                    src: 0xBB,
                    len: 16
                },
                Sub4e5420Event::Finalize {
                    this: 0x5000,
                    node: 0xAA
                },
                Sub4e5420Event::Leave,
                Sub4e5420Event::Free(0xAA),
            ]
        );
        let mut log4 = Vec::new();
        assert_eq!(
            sub_4e5420_upgrade(
                true,
                0x5000,
                9,
                2,
                0,
                false,
                0,
                8,
                Some(0xCC),
                |_, _| 3,
                &mut log4
            ),
            1
        );
        assert!(log4.contains(&Sub4e5420Event::Find(9)));
        assert!(log4.contains(&Sub4e5420Event::Free(0xCC)));
    }

    #[test]
    fn retail_align_upgrade23_sub_4e1130_code_layout() {
        let pre = RefCell::new(Vec::new());
        let submitted = RefCell::new(None);
        let ret = sub_4e1130_upgrade(
            0x10,
            1,
            0x20,
            true,
            true,
            true,
            |a1, a3, two, buf| {
                pre.borrow_mut().push((a1, a3, two));
                for v in buf.iter_mut() {
                    *v = 9;
                }
            },
            |a1, a3, two, buf| {
                *submitted.borrow_mut() = Some((a1, a3, two, *buf));
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(*pre.borrow(), vec![(0x10, 0x20, true)]);
        let (a1, a3, two, buf) = submitted.borrow().unwrap();
        assert_eq!((a1, a3, two), (0x10, 0x20, true));
        assert_eq!(
            buf,
            [
                0x1080FF01, 0x107F0001, 0x117F0001, 0x1180FF01, 0x10000302, 0x10000002, 0x10000102,
                9, 9, 9, 0x10000202
            ]
        );
        let submitted2 = RefCell::new(None);
        sub_4e1130_upgrade(
            1,
            0,
            2,
            false,
            false,
            false,
            |_, _, _, buf| {
                *buf = [4; 11];
            },
            |_, _, two, buf| {
                *submitted2.borrow_mut() = Some((two, *buf));
                0
            },
        );
        let (two2, buf2) = submitted2.borrow().unwrap();
        assert!(!two2);
        assert_eq!(buf2, [4, 4, 2, 258, 4, 4, 4, 4, 4, 4, 4]);
    }

    #[test]
    fn retail_align_upgrade23_sub_4d3950_quad_scale() {
        let events = RefCell::new(Vec::new());
        let drawn = RefCell::new(None);
        let ret = sub_4d3950_upgrade(
            0x77,
            1,
            1,
            -20.0,
            10.0,
            0x55,
            |a, b| {
                events.borrow_mut().push(("layout", a, b));
                [10, 20, 30, 40]
            },
            |a, b| events.borrow_mut().push(("state", a as i32, b as i32)),
            |q| *drawn.borrow_mut() = Some(q),
            |v| {
                events.borrow_mut().push(("scale", v as i32, 0));
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(
            *drawn.borrow(),
            Some([[20, 10], [40, 10], [40, 30], [20, 30]])
        );
        assert_eq!(
            *events.borrow(),
            vec![("layout", 2, 1), ("state", 1, 0x55), ("scale", 10, 0)]
        );
        let called = Cell::new(false);
        assert_eq!(
            sub_4d3950_upgrade(
                0x77,
                0,
                1,
                5.0,
                10.0,
                0,
                |_, _| {
                    called.set(true);
                    [0; 4]
                },
                |_, _| called.set(true),
                |_| called.set(true),
                |_| {
                    called.set(true);
                    0
                }
            ),
            0x77
        );
        assert!(!called.get());
        assert_eq!(
            sub_4d3950_upgrade(
                0x77,
                1,
                2,
                5.0,
                10.0,
                0,
                |_, _| {
                    called.set(true);
                    [0; 4]
                },
                |_, _| called.set(true),
                |_| called.set(true),
                |_| {
                    called.set(true);
                    0
                }
            ),
            0x77
        );
        assert!(!called.get());
    }

    #[test]
    fn retail_align_upgrade23_sub_4d51c0_alpha_and_corners() {
        let mut color = None;
        let mut drawn = None;
        let ret = sub_4d51c0_upgrade(
            0,
            10.0,
            20.0,
            4.0,
            2.0,
            4,
            0,
            0x112233,
            true,
            |c| color = Some(c),
            |q| {
                drawn = Some(q);
                1
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(color, Some(0xFF112233));
        assert_eq!(
            drawn.unwrap(),
            [[4.0, 17.0], [16.0, 17.0], [16.0, 23.0], [4.0, 23.0]]
        );
        let mut drawn2 = None;
        let mut color2 = None;
        sub_4d51c0_upgrade(
            3,
            10.0,
            20.0,
            4.0,
            2.0,
            4,
            0,
            0x00ABCDEF,
            false,
            |c| color2 = Some(c),
            |q| {
                drawn2 = Some(q);
                0
            },
        );
        assert_eq!(color2, None);
        assert_eq!(
            drawn2.unwrap(),
            [[7.0, 18.5], [13.0, 18.5], [13.0, 21.5], [7.0, 21.5]]
        );
        let mut color3 = None;
        sub_4d51c0_upgrade(
            1,
            0.0,
            0.0,
            1.0,
            1.0,
            4,
            0,
            0x010203,
            true,
            |c| color3 = Some(c),
            |_| 0,
        );
        assert_eq!(color3, Some(0x7F010203));
    }

    #[test]
    fn retail_align_upgrade23_sub_4f36b0_all_branches_and_atan_pairs() {
        let base = Sub4f36b0Object {
            byte6: 0,
            flags504: 0,
            speed128: 0.0,
            dword7c4ccc: 0,
            mode160: 0,
            f124: 2.0,
            f128: 4.0,
            f132: 6.0,
            f144: 100.0,
            f148: 10.0,
            f152: 1.0,
        };
        let pairs = RefCell::new(Vec::new());
        assert_eq!(
            sub_4f36b0_upgrade(
                &base,
                |a, b| {
                    pairs.borrow_mut().push((a, b));
                    0.5
                },
                || 9
            ),
            0
        );
        assert_eq!(
            *pairs.borrow(),
            vec![
                (30.0, 2.0),
                (10.0, 200.0),
                (2.0, 30.0),
                (1.0, 300.0),
                (200.0, 10.0),
                (300.0, 1.0)
            ]
        );
        let series = [0.001f64, 0.001, 0.001, 0.001, 1.0, 1.0];
        let idx = Cell::new(0usize);
        assert_eq!(
            sub_4f36b0_upgrade(
                &base,
                |_, _| {
                    let i = idx.get();
                    idx.set(i + 1);
                    series[i]
                },
                || 9
            ),
            1
        );
        let mode1 = Sub4f36b0Object { mode160: 1, ..base };
        let k = Cell::new(0usize);
        assert_eq!(
            sub_4f36b0_upgrade(
                &mode1,
                |_, _| {
                    let i = k.get();
                    k.set(i + 1);
                    if i >= 4 {
                        0.001
                    } else {
                        0.5
                    }
                },
                || 9
            ),
            1
        );
        let k2 = Cell::new(0usize);
        assert_eq!(
            sub_4f36b0_upgrade(
                &mode1,
                |_, _| {
                    let i = k2.get();
                    k2.set(i + 1);
                    if i == 4 {
                        0.001
                    } else {
                        0.5
                    }
                },
                || 9
            ),
            0
        );
        let mode1c = Sub4f36b0Object { mode160: 1, ..base };
        let k3 = Cell::new(0usize);
        assert_eq!(
            sub_4f36b0_upgrade(
                &mode1c,
                |_, _| {
                    let i = k3.get();
                    k3.set(i + 1);
                    if i < 2 {
                        0.001
                    } else {
                        0.5
                    }
                },
                || 9
            ),
            1
        );
        let mode3_false = Sub4f36b0Object {
            mode160: 3,
            f152: 1.0,
            f144: 100.0,
            ..base
        };
        assert_eq!(sub_4f36b0_upgrade(&mode3_false, |_, _| 0.0, || 9), 0);
        let mode3_true = Sub4f36b0Object {
            mode160: 3,
            f152: 2.0,
            f144: 1.0,
            ..base
        };
        assert_eq!(sub_4f36b0_upgrade(&mode3_true, |_, _| 0.0, || 9), 1);
        let mode2 = Sub4f36b0Object { mode160: 2, ..base };
        let p2 = Cell::new(0);
        assert_eq!(
            sub_4f36b0_upgrade(
                &mode2,
                |_, _| 0.0,
                || {
                    p2.set(p2.get() + 1);
                    0x33
                }
            ),
            0x33
        );
        assert_eq!(p2.get(), 1);
        let guard = Sub4f36b0Object {
            byte6: 1,
            dword7c4ccc: 1,
            flags504: 4,
            speed128: 1.0,
            ..base
        };
        let calls = Cell::new(0);
        assert_eq!(
            sub_4f36b0_upgrade(
                &guard,
                |_, _| {
                    calls.set(calls.get() + 1);
                    0.0
                },
                || 0
            ),
            1
        );
        assert_eq!(calls.get(), 0);
        assert_eq!(SUB_4F36B0_EPSILON.to_bits(), 0x3c638e39);
    }

    #[test]
    fn retail_align_upgrade23_sub_4d7d40_hover_gate_and_zoom() {
        let mut world = Sub4d7d40World {
            gate_count: 2,
            gate_bit0: 1,
            screen_w: 1000,
            screen_h: 1000,
            mode: 0,
            zoom_gate_8290ac: 0,
            racers: vec![
                Sub4d7d40Racer {
                    flags504: 1,
                    state684: 3,
                },
                Sub4d7d40Racer {
                    flags504: 1,
                    state684: 4,
                },
                Sub4d7d40Racer {
                    flags504: 1,
                    state684: 0,
                },
            ],
            groups: vec![vec![
                Sub4d7d40Item {
                    bounds: [0.0, 0.0, 20.0, 20.0],
                    racer: 0,
                },
                Sub4d7d40Item {
                    bounds: [21.0, 21.0, 40.0, 40.0],
                    racer: 2,
                },
            ]],
            dword_8adbf4: 9,
            unk_821b38: 9,
            dword_7c4d28: vec![-1],
        };
        let mut picked = Vec::new();
        assert!(sub_4d7d40_upgrade(&mut world, 0, 30, 30, |g, r| picked.push((g, r))));
        assert_eq!(picked, vec![(0, 2)]);
        assert_eq!(
            (world.dword_8adbf4, world.unk_821b38, world.dword_7c4d28[0]),
            (0, 0, 2)
        );
        world.mode = 2;
        world.zoom_gate_8290ac = 1;
        assert!(!sub_4d7d40_upgrade(&mut world, 0, 30, 30, |_, _| {}));
        world.zoom_gate_8290ac = 0;
        assert!(sub_4d7d40_upgrade(&mut world, 0, 30, 30, |_, _| {}));
        world.groups[0][1].bounds = [400.0, 900.0, 600.0, 980.0];
        assert!(!sub_4d7d40_upgrade(&mut world, 0, 500, 950, |_, _| {}));
        assert!(sub_4d7d40_upgrade(&mut world, 0, 500, 905, |_, _| {}));
        world.mode = 0;
        world.gate_count = 0;
        assert!(!sub_4d7d40_upgrade(&mut world, 0, 30, 30, |_, _| {}));
    }

    #[test]
    fn retail_align_upgrade23_sub_4f0a70_visibility_texture_and_uv() {
        let mut world = Sub4f0a70World::default();
        world.texture_table = vec![0x33; 64];
        world.texture_table[3] = 0xAA;
        world.vertices = vec![
            Sub4f0a70Vertex {
                x: 0.0,
                y: 0.0,
                color: 0x112233,
                u: 0.1,
                v: 0.2,
                flags20: 0,
            },
            Sub4f0a70Vertex {
                x: 10.0,
                y: 0.0,
                color: 0x445566,
                u: 0.3,
                v: 0.4,
                flags20: 0,
            },
            Sub4f0a70Vertex {
                x: 0.0,
                y: 10.0,
                color: 0x778899,
                u: 0.5,
                v: 0.6,
                flags20: 0,
            },
            Sub4f0a70Vertex {
                x: 10.0,
                y: 10.0,
                color: 0,
                u: 0.0,
                v: 0.0,
                flags20: 0,
            },
            Sub4f0a70Vertex {
                x: 0.0,
                y: 10.0,
                color: 0xABCDEF,
                u: 0.7,
                v: 0.8,
                flags20: 0x10,
            },
        ];
        world.faces = vec![
            Sub4f0a70Face {
                flag7: 0,
                verts: [0, 1, 2],
                texture_index: 3,
                ..Default::default()
            },
            Sub4f0a70Face {
                flag7: 1,
                verts: [0, 1, 2],
                texture_index: 3,
                ..Default::default()
            },
            Sub4f0a70Face {
                flag7: 0x20 | 0x10 | 0x02,
                verts: [0, 1, 2],
                texture_index: 3,
                ..Default::default()
            },
            Sub4f0a70Face {
                flag7: 0,
                verts: [0, 1, 4],
                texture_index: 3,
                ..Default::default()
            },
            Sub4f0a70Face {
                flag7: 0,
                verts: [2, 1, 3],
                texture_index: 3,
                ..Default::default()
            },
        ];
        let ret = sub_4f0a70_upgrade(
            &mut world, 0, 5, 0x77, 1, 1, 0xCAFE, 0xFF000000, 0x01020304, 0x05060708,
        );
        assert_eq!(ret, 5);
        assert_eq!(world.head, Some(0));
        assert_eq!(world.faces[0].next, Some(1));
        assert_eq!(world.faces[1].next, Some(2));
        assert_eq!(world.faces[2].next, Some(3));
        assert_eq!(world.faces[3].next, Some(4));
        assert_eq!(world.tail, Some(4));
        assert_eq!(world.faces[2].flag7 & 0x80, 0x80);
        assert_eq!(world.faces[2].texture_ptr, 0xCAFE);
        assert_eq!(world.faces[2].colors, [0xFF112233, 0xFF445566, 0xFF778899]);
        assert_eq!(world.faces[2].uv, [0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
        assert_eq!(world.faces[2].uv_source, 0x77);
        assert_eq!(world.faces[2].extra_colors, [0x01020304; 3]);
        assert_eq!(world.faces[0].texture_ptr, 0xAA);
        assert_eq!(world.faces[0].colors, [0x112233, 0x445566, 0x778899]);
        assert_eq!(world.faces[0].flag7 & 0x40, 0x40);
        assert_eq!(world.faces[0].uv, [0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
        assert_eq!(world.faces[1].flag7 & 0x80, 0x80);
        assert_eq!(world.faces[3].flag7 & 0x80, 0x80);
        assert_eq!(world.faces[4].flag7 & 0x80, 0x80);
        let mut gate_world = Sub4f0a70World {
            vertices: world.vertices.clone(),
            faces: vec![Sub4f0a70Face {
                flag7: 0,
                verts: [0, 1, 2],
                texture_index: 3,
                ..Default::default()
            }],
            texture_table: world.texture_table.clone(),
            head: None,
            tail: None,
        };
        assert_eq!(
            sub_4f0a70_upgrade(&mut gate_world, 0, 1, 0, 0, 1, 0, 0, 0, 0),
            1
        );
        assert_eq!(gate_world.head, None);
        let mut no_uv = Sub4f0a70Face {
            flag7: 0x04,
            verts: [0, 1, 2],
            texture_index: 3,
            ..Default::default()
        };
        no_uv.uv = [9.0; 6];
        let mut w2 = Sub4f0a70World {
            vertices: world.vertices.clone(),
            faces: vec![no_uv],
            texture_table: world.texture_table.clone(),
            head: None,
            tail: None,
        };
        sub_4f0a70_upgrade(&mut w2, 0, 1, 0x77, 1, 1, 0, 0, 1, 2);
        assert_eq!(w2.faces[0].flag7 & 0x40, 0);
        assert_eq!(w2.faces[0].uv, [9.0; 6]);
        let mut w3 = Sub4f0a70World {
            vertices: world.vertices.clone(),
            faces: vec![Sub4f0a70Face {
                flag7: 0x40,
                verts: [0, 1, 2],
                texture_index: 3,
                ..Default::default()
            }],
            texture_table: world.texture_table.clone(),
            head: None,
            tail: None,
        };
        sub_4f0a70_upgrade(&mut w3, 0, 1, 0, 1, 1, 0, 0, 0, 0);
        assert_eq!(w3.faces[0].flag7 & 0x40, 0);
    }

    #[test]
    fn retail_align_upgrade23_sub_4fb2f0_registry_guards_and_close() {
        let mut log = Vec::new();
        let mut ty = 0;
        assert_eq!(
            sub_4fb2f0_upgrade(None, 8, 0, 0, "pba.exe", &mut ty, &mut log),
            None
        );
        assert!(log.is_empty());
        assert_eq!(
            sub_4fb2f0_upgrade(Some(0x1000), 0, 0, 0, "pba.exe", &mut ty, &mut log),
            None
        );
        assert!(log.is_empty());
        let mut log2 = Vec::new();
        let mut ty2 = 0;
        assert_eq!(
            sub_4fb2f0_upgrade(Some(0x1000), 8, 2, 5, "pba.exe", &mut ty2, &mut log2),
            None
        );
        assert_eq!(ty2, 1);
        assert_eq!(log2.len(), 2);
        assert!(matches!(log2[0], Sub4fb2f0Event::Open { .. }));
        let mut log3 = Vec::new();
        let mut ty3 = 0;
        assert_eq!(
            sub_4fb2f0_upgrade(Some(0x1000), 8, 2, 0, "pba.exe", &mut ty3, &mut log3),
            Some(0x1000)
        );
        assert_eq!(log3.last(), Some(&Sub4fb2f0Event::Close));
        assert_eq!(ty3, 1);
    }
}
