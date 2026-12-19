//! Retail 4.50 alignment batch 215 (`0x00480000..0x00500000`).
//!
//! Every item below started as an `untouched`, non-library, non-thunk,
//! `decompiled_ok` inventory entry.  The bodies were read from
//! `re/decompiled/all/*.c` and the numeric constants were checked against the
//! `build/rdc/pairfinal.full.bin` snapshot (for example `flt_59967B = 1.2`,
//! `dbl_597CED = 0.1`, `flt_59A4B5 = 0.5`, `dword_680F94 = 1.0`,
//! `dbl_59A58D = 0.03125`).  Helpers isolate the deterministic arithmetic,
//! state transitions and record sizes; callbacks and display/FILE side effects
//! stay outside the pure kernels and those rows are marked `partial` in the
//! batch snippet.
//!
//! No assertion looks at rendered output; tests compare integer words, IEEE-754
//! bit patterns and state records only.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x004B3A20 -- point through a 3x3 basis plus translation
// ---------------------------------------------------------------------------

/// `sub_4B3A20`: returns `None` when `index >= count` (the C function returns
/// 0 in that case), otherwise multiplies the indexed point by the row-major
/// 3x3 basis at `a3[0..9]` and adds the translation `(a5, a6, a7)`.
pub fn sub_4b3a20_transform(
    index: usize,
    count: usize,
    points: &[[f32; 3]],
    basis: &[f32; 9],
    offset: [f32; 3],
) -> Option<[f32; 3]> {
    if index >= count {
        return None;
    }
    let p = *points.get(index)?;
    let mut out = [0.0f32; 3];
    for axis in 0..3 {
        out[axis] =
            p[0] * basis[axis] + p[1] * basis[3 + axis] + p[2] * basis[6 + axis] + offset[axis];
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// 0x004CE5E0 -- width dependent UI scale set
// ---------------------------------------------------------------------------

/// Result of `sub_4CE5E0`: the five floats stored at `flt_7CB068..flt_7CB078`
/// and the integer bit pattern that the routine returns in `eax`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WidthScaling {
    pub return_bits: u32,
    pub f68: f32,
    pub f6c: f32,
    pub f70: f32,
    pub f74: f32,
    pub f78: f32,
}

/// `sub_4CE5E0`: three buckets on the width (`<=320`, `321..511`, `>=512`).
/// For wide screens the five scale values are `width * k * 0.0015625` in
/// double precision, with `k = 1.2, 1.0, 0.8, 0.6, 0.5`.
pub fn sub_4ce5e0_scaling(width: i32) -> WidthScaling {
    if width >= 512 {
        let w = f64::from(width);
        let unit = 0.0015625f32 as f64;
        WidthScaling {
            return_bits: width as u32,
            f68: (w * (1.2f32 as f64) * unit) as f32,
            f6c: (w * unit) as f32,
            f70: (w * (0.8f32 as f64) * unit) as f32,
            f74: (w * (0.6f32 as f64) * unit) as f32,
            f78: (w * (0.5f32 as f64) * unit) as f32,
        }
    } else if width > 320 {
        WidthScaling {
            return_bits: 0x3f00_0000,
            f68: 0.8,
            f6c: 0.7,
            f70: 0.65,
            f74: 0.5,
            f78: 0.4,
        }
    } else {
        WidthScaling {
            return_bits: 0x3f4c_cccd,
            f68: 1.2,
            f6c: 1.0,
            f70: 0.8,
            f74: 0.6,
            f78: 0.5,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004CA9F0 -- project a point and build its viewport clip flag byte
// ---------------------------------------------------------------------------

/// Constants read from the pairfinal snapshot by `sub_4CA9F0`.
pub const SUB_4CA9F0_K: f32 = f32::from_bits(0x44b4_da6e); // 1446.825927734375
pub const SUB_4CA9F0_K_NEG: f32 = f32::from_bits(0xc4b4_da6e); // -1446.825927734375
pub const SUB_4CA9F0_ZERO_W: f32 = f32::from_bits(0x3780_0080); // 0.000015259022
pub const SUB_4CA9F0_W_LIMIT: i32 = 0x3f80_0000; // dword_680F94 = 1.0f
pub const SUB_4CA9F0_X_MIN: i32 = 0; // dword_680F78 = 0.0f
pub const SUB_4CA9F0_X_MAX: i32 = 0x4570_0000; // dword_680F7C = 3840.0f
pub const SUB_4CA9F0_Y_MIN: i32 = 0x42f0_0000; // dword_680F80 = 120.0f
pub const SUB_4CA9F0_Y_MAX: i32 = 0x44ff_0000; // dword_680F84 = 2040.0f
pub const SUB_4CA9F0_CX: f32 = 1920.0; // flt_680F98
pub const SUB_4CA9F0_CY: f32 = 1020.0; // flt_680F9C

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectedPoint {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub inv_w: f32,
    pub flags: u8,
    pub tag: i32,
}

/// `sub_4CA9F0`: the nine matrix words live at `a2[17..=25]`, the output view
/// record is 32 bytes, flags bit 16 = behind/too close, 8 = above the top,
/// 4 = below the bottom, 1 = left of the screen and 2 = right of the screen.
pub fn sub_4ca9f0_project(point: [f32; 3], matrix: &[f32; 26], tag: i32) -> ProjectedPoint {
    let z_row = point[0] * matrix[17] + point[1] * matrix[20] + point[2] * matrix[23];
    let mut w = point[0] * matrix[19] + point[1] * matrix[22] + point[2] * matrix[25];
    if w.abs() == 0.0 {
        w = SUB_4CA9F0_ZERO_W;
    }
    let inv_w = 1.0f32 / w;
    let y_row = point[0] * matrix[18] + point[1] * matrix[21] + point[2] * matrix[24];
    let scale = SUB_4CA9F0_K * inv_w;
    let x = scale * z_row + SUB_4CA9F0_CX;
    let y = SUB_4CA9F0_K_NEG * inv_w * y_row + SUB_4CA9F0_CY;

    let w_bits = inv_w.to_bits() as i32;
    let mut flags = 0u8;
    if w_bits < 0 || w_bits >= SUB_4CA9F0_W_LIMIT {
        flags = 16;
    } else {
        let y_bits = y.to_bits() as i32;
        if y_bits < 0 || y_bits < SUB_4CA9F0_Y_MIN {
            flags = 8;
        } else if y_bits > SUB_4CA9F0_Y_MAX {
            flags = 4;
        }
        let x_bits = x.to_bits() as i32;
        if x_bits < 0 || x_bits < SUB_4CA9F0_X_MIN {
            flags |= 1;
        } else if x_bits > SUB_4CA9F0_X_MAX {
            flags |= 2;
        }
    }
    ProjectedPoint {
        x,
        y,
        w,
        inv_w,
        flags,
        tag,
    }
}

// ---------------------------------------------------------------------------
// 0x004DE3C0 -- geometry window scale and size
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeometryUpdate {
    pub scale: f32,
    pub value: f32,
    pub center_x: Option<f32>,
    pub center_y: Option<f32>,
}

/// `sub_4DE3C0`: `bounds = [dword_811550, dword_811558, dword_81154C,
/// dword_811554]` for one index (the decompiled expression uses those four
/// arrays in that order).  Mode 1 decays the scale by 0.1 (floor 1.0), mode 0
/// grows it by 0.1 (ceiling 4.0).
pub fn sub_4de3c0_update(mode: i32, bounds: [f32; 4], mut scale: f32) -> GeometryUpdate {
    let [v7, v8, v9, v10] = bounds;
    if mode == 1 {
        scale += -0.1f32;
        if (scale.to_bits() as i32) < 0x3f80_0000 {
            scale = 1.0;
        }
    } else if mode == 0 {
        scale += 0.1f32;
        if (scale.to_bits() as i32) > 0x4080_0000 {
            scale = 4.0;
        }
    }
    let span = if v8 - v7 <= v10 - v9 {
        v8 - v7
    } else {
        v10 - v9
    };
    let value = span * 0.5f32 * scale;
    let (center_x, center_y) = if scale.to_bits() == 0x3f80_0000 {
        (Some((v7 + v8) * 0.5f32), Some((v9 + v10) * 0.5f32))
    } else {
        (None, None)
    };
    GeometryUpdate {
        scale,
        value,
        center_x,
        center_y,
    }
}

// ---------------------------------------------------------------------------
// 0x004BFBB0 -- progress clamp and experience payload
// ---------------------------------------------------------------------------

/// `sub_4BFBB0`: `v3 = 100 - result`, then the nested branches compute
/// `clamp(v3, 1, 100)`.
pub fn sub_4bfbb0_clamped(result: i32) -> i32 {
    let v3 = 100i32.wrapping_sub(result);
    if v3 > 100 || v3 >= 1 {
        if v3 <= 100 {
            v3
        } else {
            100
        }
    } else {
        1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgressStep {
    pub clamped: Option<i32>,
    pub emitted: Option<(u32, i32)>,
}

/// `sub_4BFBB0`: when `dword_8287D0` is nonzero it emits `sub_469170(0xE,
/// a2 * 5 * v2)`; with the flag clear the original `result` is returned and
/// nothing is emitted.
pub fn sub_4bfbb0_step(result: i32, a2: i32, enabled: bool) -> ProgressStep {
    if !enabled {
        return ProgressStep {
            clamped: None,
            emitted: None,
        };
    }
    let clamped = sub_4bfbb0_clamped(result);
    ProgressStep {
        clamped: Some(clamped),
        emitted: Some((0xE, a2.wrapping_mul(5).wrapping_mul(clamped))),
    }
}

// ---------------------------------------------------------------------------
// 0x004F4C00 -- three branches for the 36-byte + point layout
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutBranch {
    /// Writes the point and copies `+340/+352` targets in ascending order.
    NearTarget,
    /// Same outer gate, but the 0.5/dot gate swaps `+328` and `+352`.
    SwapTarget,
    /// `a4` is above 0.9 and the forced flag is clear: copy 0x24 bytes from
    /// `+52` to `+328` and only store the point at `+340`.
    EarlyCopy,
}

/// `sub_4F4C00`: the C compares the IEEE-754 bits in `a4` against
/// `1063675494` (0.9f) and `1056964608` (0.5f); `flt_59A4B5` is 0.5.
pub fn sub_4f4c00_branch(flag6: u8, field504: u8, a4_bits: i32, dot: f32) -> LayoutBranch {
    let forced = flag6 != 0 && (field504 & 4) != 0;
    if a4_bits <= 1_063_675_494 || forced {
        if a4_bits >= 1_056_964_608 || dot.abs() <= 0.5 {
            LayoutBranch::NearTarget
        } else {
            LayoutBranch::SwapTarget
        }
    } else {
        LayoutBranch::EarlyCopy
    }
}

// ---------------------------------------------------------------------------
// 0x004F6EF0 -- 1/64 or 1/32 ratio quantisation and timer reset
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct F6ef0Step {
    pub scale: Option<f32>,
    pub scaled: Option<[f32; 3]>,
    pub reset: bool,
    pub next_timer: u8,
    pub next_ratio: f32,
}

/// `sub_4F6EF0`: only `64` and `32` pick a constant (`0.015625` and
/// `0.03125`); any other value divides by an uninitialised local in the
/// decompiled body, so it is reported as `None` here.
pub fn sub_4f6ef0_quantize(size: i32) -> Option<f32> {
    match size {
        64 => Some(0.015625),
        32 => Some(0.03125),
        _ => None,
    }
}

/// Deterministic part of `sub_4F6EF0`.  `ratios = v7[22..=24]`, `ratio =
/// v7[35]`, `timer = byte[136]`, `found` is the predicate result of
/// `sub_4F6DD0`.  The 0.03125 threshold is `dbl_59A58D` from the dump.
pub fn sub_4f6ef0_step(
    active: bool,
    depth_ok: bool,
    size: i32,
    ratios: [f32; 3],
    timer: u8,
    ratio: f32,
    found: bool,
) -> Option<F6ef0Step> {
    if !active || !depth_ok {
        return None;
    }
    let scale = sub_4f6ef0_quantize(size);
    let scaled = scale.map(|k| [ratios[0] * k, ratios[1] * k, ratios[2] * k]);
    if scale.is_none() || !found {
        return Some(F6ef0Step {
            scale,
            scaled,
            reset: false,
            next_timer: timer,
            next_ratio: ratio,
        });
    }
    if ratio > 0.03125 {
        Some(F6ef0Step {
            scale,
            scaled,
            reset: true,
            next_timer: size as u8,
            next_ratio: 0.0,
        })
    } else {
        let next_timer = timer.wrapping_sub(1);
        let reset = next_timer == 0;
        Some(F6ef0Step {
            scale,
            scaled,
            reset,
            next_timer: if reset { size as u8 } else { next_timer },
            next_ratio: if reset { 0.0 } else { ratio },
        })
    }
}

// ---------------------------------------------------------------------------
// 0x004F51A0 -- five origins-or-zero distances
// ---------------------------------------------------------------------------

/// `sub_4F51A0`: when the copied flags at `v8[16]` and `v8[19]` say so, the
/// routine takes five point differences; otherwise it clears the five output
/// floats.  The final vector length callback (`sub_5470C0`) is not modelled;
/// the returned differences are the inputs of that call.
pub fn sub_4f51a0_offsets(
    flag16: u32,
    flag19: u32,
    origin: [f32; 3],
    points: &[[f32; 3]; 5],
) -> Option<[[f32; 3]; 5]> {
    if flag16 == 0 || flag19 != 0 {
        return None;
    }
    let mut out = [[0.0f32; 3]; 5];
    for i in 0..5 {
        out[i] = [
            points[i][0] - origin[0],
            points[i][1] - origin[1],
            points[i][2] - origin[2],
        ];
    }
    Some(out)
}

/// The zero arm of `sub_4F51A0`: all five floats are set to zero.
pub fn sub_4f51a0_zeroed() -> [f32; 5] {
    [0.0; 5]
}

// ---------------------------------------------------------------------------
// 0x004CA100 -- six frees, 100, four set-up calls
// ---------------------------------------------------------------------------

pub const SUB_4CA100_FREE_SIZES: [u32; 5] = [1572, 12, 12, 68, 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4Ca100Setup {
    pub frees: [u32; 5],
    pub counter: i32,
    pub calls: [&'static str; 4],
}

/// `sub_4CA100`: five `sub_547C8C` frees with sizes 1572/12/12/68/4, the
/// global `dword_8B1BAC = 100`, then the four setup calls in fixed order.
pub fn sub_4ca100_setup() -> Sub4Ca100Setup {
    Sub4Ca100Setup {
        frees: SUB_4CA100_FREE_SIZES,
        counter: 100,
        calls: ["4C70A0", "4C93B0", "4C9C30", "4C95A0"],
    }
}

// ---------------------------------------------------------------------------
// 0x004EC710 -- add the high words of record offsets 32 and 34
// ---------------------------------------------------------------------------

/// `sub_4EC710`: with a non-null object, `a2 += (int at +32) >> 16` and
/// `a3 += (int at +34) >> 16`; both results are written to `dword_821B30/34`.
pub fn sub_4ec710_adjust(base_x: i32, base_y: i32, record: Option<(i32, i32)>) -> (i32, i32) {
    match record {
        Some((at_32, at_34)) => (
            base_x.wrapping_add(at_32 >> 16),
            base_y.wrapping_add(at_34 >> 16),
        ),
        None => (base_x, base_y),
    }
}

// ---------------------------------------------------------------------------
// 0x004860C0 -- save-file extension dispatch
// ---------------------------------------------------------------------------

/// `sub_4860C0`: mode 0..3 choose `rp4`, `gst`, `kot` or `trn` (strings read
/// from pairfinal at 0x5962F5, 0x596301, 0x5962FD, 0x5962F9) and the four
/// handlers `sub_484E10`, `sub_485270`, `sub_484FB0`, `sub_485100`.
pub fn sub_4860c0_route(mode: i32) -> Option<(&'static str, &'static str)> {
    match mode {
        0 => Some(("rp4", "484E10")),
        1 => Some(("gst", "485270")),
        2 => Some(("kot", "484FB0")),
        3 => Some(("trn", "485100")),
        _ => None,
    }
}

/// Builds the `%sSaves\\%s.<ext>` path of `sub_4860C0`.  The C also inspects
/// one returned name for mode 0 (and may empty the buffer); that comparison is
/// left to the caller and is why the batch row is partial.
pub fn sub_4860c0_path(root: &str, save_name: &str, mode: i32) -> Option<String> {
    let (ext, _) = sub_4860c0_route(mode)?;
    Some(format!("{}Saves\\{}.{}", root, save_name, ext))
}

// ---------------------------------------------------------------------------
// 0x0048E940 -- nth comma separated token parsed with "%d"
// ---------------------------------------------------------------------------

/// Minimal `sscanf("%d")` prefix parse (optional blanks, optional sign, at
/// least one decimal digit).
fn parse_c_int_prefix(token: &str) -> Option<i32> {
    let s = token.trim_start_matches(|c: char| c.is_ascii_whitespace());
    let bytes = s.as_bytes();
    let (negative, rest) = match bytes.first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    let value: i64 = digits.parse().ok()?;
    Some(if negative {
        (-value) as i32
    } else {
        value as i32
    })
}

/// `sub_48E940`: tokenises with the comma at 0x596FDE, walks `v15 == index`,
/// and returns the first successful `sscanf("%d")`; otherwise `None`.
pub fn sub_48e940_scan_int(tokens: &str, index: usize) -> Option<i32> {
    tokens.split(',').nth(index).and_then(parse_c_int_prefix)
}

// ---------------------------------------------------------------------------
// 0x004B1AA0 -- replace the extension and build 0000..0004 names
// ---------------------------------------------------------------------------

/// `sub_4B1AA0`: after `strrchr` the extension is overwritten with `qfs`
/// (0x5986F0) or `fsh` (0x5986F4).
pub fn sub_4b1aa0_replace_ext(path: &str, use_qfs: bool) -> Option<String> {
    let dot = path.rfind('.')?;
    let mut out = path[..=dot].to_string();
    out.push_str(if use_qfs { "qfs" } else { "fsh" });
    Some(out)
}

/// The five `sprintf("%04d", i)` names generated by `sub_4B1AA0`.
pub fn sub_4b1aa0_archive_names() -> [String; 5] {
    ["0000", "0001", "0002", "0003", "0004"].map(str::to_string)
}

// ---------------------------------------------------------------------------
// 0x004A2A20 -- 21 PB buttons, 0.1 minimum weight and 0x80 disabled flag
// ---------------------------------------------------------------------------

pub const SUB_4A2A20_SLOTS: usize = 21;
pub const SUB_4A2A20_MIN_WEIGHT: f64 = f64::from_bits(0x3fb9_9999_9999_999a); // 0.1

#[derive(Debug, Clone, PartialEq)]
pub struct TileAssignment {
    pub assigned: Vec<(usize, usize, f32)>,
    pub stopped: bool,
    pub disabled_from: usize,
}

/// `sub_4A2A20`: for i in 0..21 binds the next available car index `j`
/// (`sub_4A2910(j) == 0`), clamps its weight to at least `dbl_597CED` (0.1),
/// clears bits 0 and 7 with `& 0x7E`.  On exhaustion it stops and marks all
/// remaining slots with bit 0x80.
pub fn sub_4a2a20_assign(available: &[bool], weights: &[f32]) -> TileAssignment {
    let mut assigned = Vec::new();
    let mut j = 0usize;
    let mut i = 0usize;
    let mut stopped = false;
    while i < SUB_4A2A20_SLOTS {
        while j < SUB_4A2A20_SLOTS && !available.get(j).copied().unwrap_or(false) {
            j += 1;
        }
        if j >= SUB_4A2A20_SLOTS {
            stopped = true;
            break;
        }
        let mut weight = weights.get(j).copied().unwrap_or(0.0);
        if f64::from(weight) < SUB_4A2A20_MIN_WEIGHT {
            weight = 0.1;
        }
        assigned.push((i, j, weight));
        j += 1;
        i += 1;
    }
    TileAssignment {
        assigned,
        stopped,
        disabled_from: i,
    }
}

// ---------------------------------------------------------------------------
// 0x004DF880 -- mode/counter branch and two-probe call order
// ---------------------------------------------------------------------------

/// `sub_4DF880`: returns the callback addresses in the order the decompiled
/// code invokes them and increments `counter` only for modes 2/3 with both
/// auxiliary flags clear.
pub fn sub_4df880_step(
    mode: i32,
    flag_a: bool,
    flag_b: bool,
    counter: &mut i32,
    other_counter_zero: bool,
    menu_mode: i32,
    probe_ok: bool,
) -> Vec<u32> {
    let mut events = Vec::new();
    if mode == 2 || mode == 3 {
        if !flag_a && !flag_b {
            *counter = counter.wrapping_add(1);
        }
    } else if other_counter_zero {
        if menu_mode == 1 {
            events.push(0x5211F0);
            if probe_ok {
                events.push(0x5211F0);
            }
        } else if menu_mode != 0 {
            events.push(0x51DA60);
        } else {
            events.push(0x5211F0);
        }
    }
    events
}

// ---------------------------------------------------------------------------
// 0x004F2790 -- nested init with save/restore of dword_5C3998
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct F2790Run {
    pub restored_mode: i32,
    pub saved_mode_set_to_16: bool,
    pub create_critical_section: bool,
    pub init_ran: bool,
    pub init_mode: i32,
    pub events: Vec<&'static str>,
    pub new_823e04: Option<i32>,
    pub payload_v0: i32,
}

/// `sub_4F2790`: saves `dword_5C3998`, sets it to 16, creates the critical
/// section when missing and, when `dword_823DFC == 0`, sets `dword_82651C = 1`,
/// calls 0x557D80, maybe writes `dword_823E04 = v0` when 0x559750 is nonzero,
/// then `sub_4F25A0(9600, 8)`, and restores the saved word.  `v0` is the
/// decompiler's uninitialised `edx`, hence the row is partial.
pub fn sub_4f2790_run(
    saved_mode: i32,
    crit_exists: bool,
    init_flag: i32,
    qpc_result: i32,
    payload_v0: i32,
) -> F2790Run {
    let mut run = F2790Run {
        restored_mode: saved_mode,
        saved_mode_set_to_16: true,
        create_critical_section: !crit_exists,
        init_ran: init_flag == 0,
        init_mode: 1,
        events: Vec::new(),
        new_823e04: None,
        payload_v0,
    };
    if init_flag == 0 {
        run.events.push("557D80");
        if qpc_result != 0 {
            run.new_823e04 = Some(payload_v0);
        }
        run.events.push("4F25A0(9600,8)");
    }
    run
}

// ---------------------------------------------------------------------------
// 0x004FB9C0 -- audio state reset and eight panel resets
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fb9c0Reset {
    pub byte_5bd250: u8,
    pub dword_5c5790: i32,
    pub zero_words_8264c0: usize,
    pub zero_groups: [(usize, usize); 2],
    pub zero_word_826510: bool,
    pub zero_dword_826514: bool,
    pub temp_mode_16_when_not_net: bool,
    pub free_size: u32,
    pub panel_count: usize,
    pub panel_stride: usize,
}

/// `sub_4FB9C0`: zeroes 22 words at 8264C0, two 8-word groups at 8264EC and
/// 8264FC, clears 826510/826514, sets 0x5BD250 = 0 and 0x5C5790 = 3200; when
/// `dword_82651C != 2` it saves/sets/restores 0x5C3998 around 0x5574C0;
/// finally it frees 896 bytes and calls 0x4FB840 for 8 records (stride 28
/// dwords = 112 bytes).
pub fn sub_4fb9c0_reset() -> Fb9c0Reset {
    Fb9c0Reset {
        byte_5bd250: 0,
        dword_5c5790: 3200,
        zero_words_8264c0: 22,
        zero_groups: [(0x8264EC, 8), (0x8264FC, 8)],
        zero_word_826510: true,
        zero_dword_826514: true,
        temp_mode_16_when_not_net: true,
        free_size: 896,
        panel_count: 8,
        panel_stride: 28,
    }
}

// ---------------------------------------------------------------------------
// 0x004F2E40 -- 4-word event descriptor with callback 0x4F2EC0
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct F2e40Descriptor {
    pub words: [u32; 4],
    pub queue: u32,
    pub events: [&'static str; 2],
}

/// `sub_4F2E40`: fills the local descriptor with callback `sub_4F2EC0`,
/// `31`, `0`, `1` (at +4, +16, +20, +24) and posts it through 0x4E4DC0 with
/// `&dword_824444`/queue argument 0, then calls 0x4E4F10.
pub fn sub_4f2e40_descriptor() -> F2e40Descriptor {
    F2e40Descriptor {
        words: [0x4F2EC0, 31, 0, 1],
        queue: 0x824444,
        events: ["4E4DC0", "4E4F10"],
    }
}

// ---------------------------------------------------------------------------
// 0x004F4310 -- object refresh: field 224, optional callback and mask 0x1F
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct F4310Output {
    pub field_224: Option<i32>,
    pub events: Vec<&'static str>,
    pub field_468: i32,
    pub field_472: i32,
    pub changed: bool,
}

/// `sub_4F4310`: only when byte+4 is nonzero.  `dword_7C4CFC` selects between
/// field 224 = 0 and the result of 0x5425F0 (cleared to 0 when 0x439AB0 is
/// nonzero).  Then 0x4F3BF0, optionally 0x4F3D60 when word+322 != 0, and
/// field 468 = (field 312 != 0 ? byte[field316+8] : 1), field 472 = 468 & 0x1F.
#[allow(clippy::too_many_arguments)]
pub fn sub_4f4310_update(
    active: bool,
    global_7c4cfc: bool,
    abs_pos_ok: bool,
    restore_value: i32,
    has_word_322: bool,
    has_field_312: bool,
    byte_316_8: u8,
    prior_468: i32,
    prior_472: i32,
) -> F4310Output {
    if !active {
        return F4310Output {
            field_224: None,
            events: Vec::new(),
            field_468: prior_468,
            field_472: prior_472,
            changed: false,
        };
    }
    let field_224 = if global_7c4cfc {
        if abs_pos_ok {
            0
        } else {
            restore_value
        }
    } else {
        0
    };
    let mut events = vec!["4F3BF0"];
    if has_word_322 {
        events.push("4F3D60");
    }
    let field_468 = if has_field_312 {
        i32::from(byte_316_8)
    } else {
        1
    };
    F4310Output {
        field_224: Some(field_224),
        events,
        field_468,
        field_472: field_468 & 0x1F,
        changed: true,
    }
}

// ---------------------------------------------------------------------------
// 0x0049D3A0 -- repair widget handler wiring
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepairBinding {
    /// widget key, dword offset inside the widget, handler address
    Handler(&'static str, usize, u32),
    /// REPAIR_BARS: set bit 0 in byte+8
    OrFlags(&'static str, u8),
    /// REPAIR_3DOBJ: [23] controls 0x49CE30(1.0) and [69] = &unk_72B4F8
    ThreeD {
        reset_4481b0: bool,
        has_23: bool,
        set_69: bool,
    },
}

/// `sub_49D3A0`: the six widget lookups (strings at 0x59788F..), their handler
/// slots (`v1[33]` = +132, `v6[17]` = +68), the `& 1` flag on REPAIR_BARS and
/// the 3D-object branch.  `dword_72B420` is first cleared, then takes the
/// REPAIR_3DOBJ pointer.
pub fn sub_49d3a0_wire(repair_3dobj_has_23: bool) -> Vec<RepairBinding> {
    vec![
        RepairBinding::Handler("REPAIR_ALL", 132, 0x49CD30),
        RepairBinding::Handler("REPAIR_BODY", 132, 0x49C900),
        RepairBinding::Handler("REPAIR_ENGINE", 132, 0x49CA60),
        RepairBinding::Handler("REPAIR_SUSPENSION", 132, 0x49CB30),
        RepairBinding::Handler("REPAIR_STEERING", 132, 0x49CC30),
        RepairBinding::ThreeD {
            reset_4481b0: true,
            has_23: repair_3dobj_has_23,
            set_69: repair_3dobj_has_23,
        },
        RepairBinding::Handler("REPAIR_BARS", 68, 0x49D260),
        RepairBinding::OrFlags("REPAIR_BARS", 1),
    ]
}

// ---------------------------------------------------------------------------
// 0x004C1A50 -- mode-0 initialisation sequence
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct C1a50Step {
    pub target: u32,
    pub index: u32,
    pub bytes: [u32; 3],
}

/// `sub_4C1A50`: when `dword_7C4BE4 == 0` it looks up index 0 in 0x7C4B40 and
/// index 1 in 0x7C4B94, writes the two triplets at 0x7C4B51..53 and
/// 0x7C4BA5..A7, then calls 0x53DD40.
pub fn sub_4c1a50_setup(mode: i32) -> Option<[C1a50Step; 2]> {
    if mode != 0 {
        return None;
    }
    Some([
        C1a50Step {
            target: 0x7C4B40,
            index: 0,
            bytes: [0x7C4B51, 0x7C4B52, 0x7C4B53],
        },
        C1a50Step {
            target: 0x7C4B94,
            index: 1,
            bytes: [0x7C4BA5, 0x7C4BA6, 0x7C4BA7],
        },
    ])
}

// ---------------------------------------------------------------------------
// 0x004A10C0 -- five-entry widget registration
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct A10c0Registration {
    pub main_handle: u32,
    pub handles: [u32; 5],
    pub badges: [u32; 5],
    pub count: u32,
    pub menu_mode: u32,
    pub callback: &'static str,
    pub extra_flag: u32,
}

/// `sub_4A10C0`: the five `dword_72B6BC[i]` entries get a handle only when
/// `dword_5B8628[4*i] != 0`; 0x481A00 is called with count 5, `dword_7C4BF4`
/// as the mode and the final argument 1, callback `sub_4A1020`.
pub fn sub_4a10c0_register(
    main_handle: u32,
    handles: [u32; 5],
    present: [bool; 5],
    menu_mode: u32,
) -> A10c0Registration {
    let mut badges = [0u32; 5];
    for i in 0..5 {
        if present[i] {
            badges[i] = handles[i];
        }
    }
    A10c0Registration {
        main_handle,
        handles,
        badges,
        count: 5,
        menu_mode,
        callback: "4A1020",
        extra_flag: 1,
    }
}

// ---------------------------------------------------------------------------
// 0x004A0D40 -- dialog record with mode-dependent header count
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct A0d40Setup {
    pub header_count: u32,
    pub head_handles: [u32; 2],
    pub reply_handles: [u32; 2],
    pub text: String,
    pub flag_72b800: u32,
    pub call_args: [i32; 5],
    pub callback: &'static str,
}

/// `sub_4A0D40`: `dword_7C4BEC == 1` yields count 2 and two header handles;
/// otherwise count 1 and one handle.  The text is copied to `unk_72B700`,
/// `dword_72B800` is cleared, and the callback is `sub_4A0C30` when a1 != 0
/// else `sub_4A0B10`.  The final 0x4820F0 arguments are 2, 0, 0xA, 1, -1.
pub fn sub_4a0d40_setup(
    mode_one: bool,
    a1_nonzero: bool,
    text: &str,
    header_handles: [u32; 2],
    reply_handles: [u32; 2],
) -> A0d40Setup {
    A0d40Setup {
        header_count: if mode_one { 2 } else { 1 },
        head_handles: header_handles,
        reply_handles,
        text: text.to_string(),
        flag_72b800: 0,
        call_args: [2, 0, 0xA, 1, -1],
        callback: if a1_nonzero { "4A0C30" } else { "4A0B10" },
    }
}

// ---------------------------------------------------------------------------
// 0x004A1A10 -- car menu key to car index
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct A1a10State {
    pub car1: i32,
    pub car2: i32,
    pub opponent_slots: i32,
    pub cr_show: i32,
    pub present: i32,
    pub previous: i32,
}

/// `sub_4A1A10`: keys and the dump strings at 0x597B5A..0x597B97.  `car1`,
/// `car2`, `opponent`, `showcase`, `interior`, `slides` use strcmp;
/// `Cr_show` and `present` use stricmp; `Cr_garag` is case-sensitive.
pub fn sub_4a1a10_resolve(key: &str, state: &A1a10State) -> (i32, i32) {
    let selected = if key == "car1" {
        state.car1
    } else if key == "car2" {
        state.car2
    } else if key == "opponent" {
        if state.opponent_slots < 5 {
            state.car1
        } else {
            state.opponent_slots - 5
        }
    } else if key == "showcase" || key == "interior" || key == "slides" {
        -1
    } else if key.eq_ignore_ascii_case("Cr_show") {
        state.cr_show
    } else if key == "Cr_garag" {
        state.cr_show
    } else if key.eq_ignore_ascii_case("present") {
        state.present
    } else {
        state.previous
    };
    (selected, selected)
}

// ---------------------------------------------------------------------------
// 0x004E4FC0 -- append a node to the 0x4E4xxx list
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct E4Node {
    pub value: i32,
    pub next: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct E4Queue {
    pub nodes: Vec<E4Node>,
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub count: i32,
    pub limit: i32,
    pub flags: i32,
    pub serial: i32,
    pub recycled: bool,
}

/// State model of `sub_4E4FC0`: null queue (`a1 == null || *a1 == 0`) returns
/// 0; allocation failure returns 0; otherwise it optionally calls 0x4E58F0
/// when `limit != 0 && limit <= count`, appends the node whose first word is
/// the previous `v7+44` serial, updates head/tail and sets `v7+36 = 1`.
pub fn sub_4e4fc0_append(queue: &mut E4Queue, alloc_ok: bool, size: Option<usize>) -> bool {
    if !alloc_ok || size.is_none() {
        return false;
    }
    if queue.limit != 0 && queue.limit <= queue.count {
        queue.recycled = true;
    }
    queue.count = queue.count.wrapping_add(1);
    let idx = queue.nodes.len();
    queue.nodes.push(E4Node {
        value: queue.serial,
        next: None,
    });
    if let Some(tail) = queue.tail {
        queue.nodes[tail].next = Some(idx);
    }
    queue.tail = Some(idx);
    if queue.head.is_none() {
        queue.head = Some(idx);
    }
    queue.flags = 1;
    true
}

// ---------------------------------------------------------------------------
// 0x004BC770 -- word+94 == 2 chooses the third-argument handler
// ---------------------------------------------------------------------------

/// `sub_4BC770`: when the word at +94 equals 2 it calls `sub_4BAE50` with the
/// original third argument; otherwise `sub_4B9390` with third argument 0.
pub fn sub_4bc770_dispatch(word_94: u16, a3: u32) -> (&'static str, u32) {
    if word_94 == 2 {
        ("4BAE50", a3)
    } else {
        ("4B9390", 0)
    }
}

// ---------------------------------------------------------------------------
// 0x004DE2C0 -- four-way selector plus the zero-primary default
// ---------------------------------------------------------------------------

/// `sub_4DE2C0`: when the dword at +8 is zero the call is `sub_4DDF90(a1,
/// v3, 3, 1)`; otherwise the dword at +19 selects:
/// 0 -> (3, 0), 1 -> (0, 1), 2 -> (1, 1), 3 -> (2, 1), everything else none.
pub fn sub_4de2c0_route(primary_is_zero: bool, mode: u32) -> Option<(u32, u32)> {
    if primary_is_zero {
        return Some((3, 1));
    }
    match mode {
        0 => Some((3, 0)),
        1 => Some((0, 1)),
        2 => Some((1, 1)),
        3 => Some((2, 1)),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x0049CA60 / 0x0049CB30 / 0x0049CC30 -- three repair thresholds
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RepairTrigger {
    pub meter: Option<&'static str>,
    pub flag: Option<&'static str>,
    pub free_size: Option<u32>,
    pub progress_add: bool,
    pub delta: f32,
}

fn repair_trigger(
    meter: Option<&'static str>,
    flag: &'static str,
    free_size: Option<u32>,
    threshold: f32,
) -> RepairTrigger {
    RepairTrigger {
        meter,
        flag: Some(flag),
        free_size,
        progress_add: true,
        delta: -threshold,
    }
}

/// `sub_49CA60`: engine repair triggers when `(dword_72B4D8 & 0x7FFFFFFF) !=
/// 0` and the measured value is strictly greater than `flt_72B574`.  It clears
/// the meter, sets `dword_72B584 = 1`, adds the threshold to `flt_72B4F4`,
/// subtracts it via `sub_476B80(..., -threshold)` and calls 0x5057A0 / 0x49C440.
pub fn sub_49ca60_trigger(
    current: f32,
    threshold: f32,
    meter_nonzero: bool,
) -> Option<RepairTrigger> {
    if meter_nonzero && current > threshold {
        Some(repair_trigger(Some("72B4D8"), "72B584", None, threshold))
    } else {
        None
    }
}

/// `sub_49CB30`: body repair triggers when the value is `>= flt_72B578` and
/// any of `dword_72B4B4/4B8/4BC/4C0` has a nonzero magnitude.  It calls
/// 0x547C8C(16), sets `dword_72B588 = 1` and subtracts `flt_72B578`.
pub fn sub_49cb30_trigger(
    current: f32,
    threshold: f32,
    any_vector_nonzero: bool,
) -> Option<RepairTrigger> {
    if current >= threshold && any_vector_nonzero {
        Some(repair_trigger(None, "72B588", Some(16), threshold))
    } else {
        None
    }
}

/// `sub_49CC30`: suspension repair triggers when the value is `> flt_72B57C`
/// and any of `dword_72B4C4/C8/CC/D0` is nonzero.  It calls 0x547C8C(16), sets
/// `dword_72B58C = 1` and subtracts `flt_72B57C`.
pub fn sub_49cc30_trigger(
    current: f32,
    threshold: f32,
    any_vector_nonzero: bool,
) -> Option<RepairTrigger> {
    if current > threshold && any_vector_nonzero {
        Some(repair_trigger(None, "72B58C", Some(16), threshold))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x004A6B20 -- maximum text width plus 45
// ---------------------------------------------------------------------------

/// `sub_4A6B20`: starts from the measured `name...` width, walks the item
/// widths and replaces the result whenever the high word of `dword at +40`
/// (the fixed `bound`) is smaller than the item width, then adds 45.
pub fn sub_4a6b20_width(initial: i16, bound: i16, item_widths: &[i16]) -> i16 {
    let mut width = initial;
    for &item in item_widths {
        if bound < item {
            width = item;
        }
    }
    width.wrapping_add(45)
}

// ---------------------------------------------------------------------------
// 0x0049E6D0 -- nonzero text sound/coordinates event sequence
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct E6d0Plan {
    pub saved_mode_16: bool,
    pub text: Option<String>,
    pub events: Vec<(u32, i32)>,
    pub coords: Option<(i32, i32)>,
    pub net_mode: bool,
    pub restored_mode: i32,
}

/// `sub_49E6D0`: for a non-empty string it saves `dword_5C3998`, sets it to
/// 16, copies the text, emits `sub_469170(0x2BF, 4)` when `(dword_8287C0 &
/// 1) != 0`, branches on `dword_729284` (network transforms vs sound 0x49DF90
/// plus `sub_553600((float)x, (float)y, 0, text)`), emits `(1, v8)`, re-emits
/// `(0x2BF, 0)` under the same bit, and restores the saved word.
pub fn sub_49e6d0_plan(
    text: &str,
    flags_8287c0: u8,
    net_mode: bool,
    x: i32,
    y: i32,
    saved_mode: i32,
) -> E6d0Plan {
    if text.is_empty() {
        return E6d0Plan {
            saved_mode_16: false,
            text: None,
            events: Vec::new(),
            coords: None,
            net_mode,
            restored_mode: saved_mode,
        };
    }
    let mut events = Vec::new();
    if flags_8287c0 & 1 != 0 {
        events.push((0x2BF, 4));
    }
    if !net_mode {
        events.push((1, 0));
    }
    if flags_8287c0 & 1 != 0 {
        events.push((0x2BF, 0));
    }
    E6d0Plan {
        saved_mode_16: true,
        text: Some(text.to_string()),
        events,
        coords: if net_mode { None } else { Some((x, y)) },
        net_mode,
        restored_mode: saved_mode,
    }
}

// ---------------------------------------------------------------------------
// 0x0049FA40 -- text alignment offsets
// ---------------------------------------------------------------------------

/// `sub_49FA40`: alignment codes 1/4 subtract the full measured width, codes
/// 2/5 subtract half of it; the other codes leave `a2` unchanged.
pub fn sub_49fa40_x(align: i32, a2: i32, text_width: i32) -> i32 {
    match align {
        1 | 4 => a2.wrapping_sub(text_width),
        2 | 5 => a2.wrapping_sub(text_width / 2),
        _ => a2,
    }
}

/// Right part of `sub_49FA40`: when the text is longer than `a7` the width is
/// measured on the `a7`-character prefix and decremented by 1; otherwise the
/// result is `7 * (a7 - len) + full_width`.
pub fn sub_49fa40_overhang(a7: i32, len: i32, prefix_width: i32, full_width: i32) -> i32 {
    if len > a7 {
        prefix_width - 1
    } else {
        7i32.wrapping_mul(a7 - len) + full_width
    }
}

// ---------------------------------------------------------------------------
// 0x004ACA70 -- key-13 list navigation and menu return codes
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaMenu {
    RaceNow,
    ExitProgram,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcaState {
    pub has_list: bool,
    pub has_handler: bool,
    pub handler_ret: i32,
    pub mode_7c4bec: i32,
    pub net_82651c: i32,
    pub word_82650c: u16,
    pub event_4ea890: bool,
    pub entry96: bool,
    pub toggle_7c4d3c: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcaOutcome {
    pub result: i32,
    pub events: Vec<u32>,
    pub next_7c4d3c: Option<bool>,
}

/// `sub_4ACA70` list branch: increments the index, wraps to 0 on a zero
/// `word` entry and skips zero entries of the optional presence table until
/// it returns to the start; the key-13 handler returns 2.
pub fn sub_4aca70_next_index(current: i32, text: &[u16], used: Option<&[u8]>) -> i32 {
    let start = current;
    let mut index = current;
    loop {
        index += 1;
        if index < 0 || text.get(index as usize).copied().unwrap_or(0) == 0 {
            index = 0;
        }
        match used {
            Some(rows) => {
                if rows.get(index as usize).copied().unwrap_or(0) != 0 || index == start {
                    break;
                }
            }
            None => break,
        }
    }
    index
}

/// `sub_4ACA70` no-list branch: key 13 is required; a present +132 handler
/// returns its value; otherwise the widget name decides between 6, 10, 5 and
/// 3 and the RaceNow/keyboard path may call 0x516730 or toggle 7C4D3C.
pub fn sub_4aca70_menu(key13: bool, menu: AcaMenu, state: &AcaState) -> AcaOutcome {
    let mut events = Vec::new();
    let mut next_toggle = None;
    let result = if state.has_list {
        if key13 {
            2
        } else {
            0
        }
    } else if !key13 {
        0
    } else if state.has_handler {
        state.handler_ret
    } else {
        match menu {
            AcaMenu::RaceNow => {
                if state.mode_7c4bec < 2 {
                    6
                } else {
                    if state.net_82651c == 2 {
                        events.push(0x516730);
                    } else if state.word_82650c != 0 {
                        if state.event_4ea890 {
                            next_toggle = Some(true);
                        }
                    } else {
                        next_toggle = Some(!state.toggle_7c4d3c);
                    }
                    0
                }
            }
            AcaMenu::ExitProgram => 10,
            AcaMenu::Other => {
                if state.entry96 {
                    5
                } else {
                    3
                }
            }
        }
    };
    AcaOutcome {
        result,
        events,
        next_7c4d3c: next_toggle,
    }
}

// ---------------------------------------------------------------------------
// 0x004C3570 -- grid/racer initialisation constants
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct C3570Initial {
    pub selector_offset: usize,
    pub words_20_24_28_32_36_100: [u32; 6],
    pub bytes_40_43: [u8; 4],
    pub words_44_48_52_56: [u32; 4],
    pub word_104: i32,
    pub copy_60_len: usize,
    pub copy_60_from_selector: bool,
    pub random_range: u8,
}

/// `sub_4C3570`: `a4 == 0` selects `&byte_7C4B30`, `a4 == 1` selects
/// `&byte_7C4B84` (the decompiled `if` leaves `v9` uninitialised otherwise);
/// copies the selector header words, optionally picks a random lane in `1..7`
/// excluding 2/3, copies 0x1C bytes from `v9+52` for low mode values and
/// mirrors the three result words to +88/+92/+96.  The pure kernel records
/// the field map and the 7/2/3 random exclusions; actual random draws and
/// pointer side effects are not modelled.
pub fn sub_4c3570_header(selector: u8) -> C3570Initial {
    let _ = selector;
    C3570Initial {
        selector_offset: 0,
        words_20_24_28_32_36_100: [0, 0, 1, 0, 0, 0],
        bytes_40_43: [0; 4],
        words_44_48_52_56: [0; 4],
        word_104: 0,
        copy_60_len: 0x1C,
        copy_60_from_selector: true,
        random_range: 7,
    }
}

// ---------------------------------------------------------------------------
// 0x004C1570 -- per-frame target selection state machine
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum C1570Branch {
    Inactive,
    Waiting,
    IssueCommand,
    Settle,
    FrameUpdate,
}

/// `sub_4C1570` deterministic decision: requires `sub_4C14E0(target)` to be
/// true and the target to still equal `dword_741CC8`; picks the early-out or
/// active branch from `mode <= 1 || other_mode == 2`, then splits on the
/// target float at +220 >= 0 and word at +420, and decrements the +0x741CC0
/// counter (or fires the two update callbacks when +0x7C4714/18 are set).
pub fn sub_4c1570_branch(
    target_ok: bool,
    same_target: bool,
    mode: i32,
    other_mode: i32,
    target_value_nonneg: bool,
    word_420: u16,
    has_ccc: bool,
    timer_d60: i32,
    flag_741cc0: i32,
    flag_7c470c: bool,
    flag_7c4714: bool,
    flag_7c4718: bool,
    flag_7c4710: bool,
) -> (C1570Branch, Vec<&'static str>) {
    let mut events = Vec::new();
    if !target_ok || !same_target {
        return (C1570Branch::Inactive, events);
    }
    if mode > 1 && other_mode != 2 {
        events.push("4C1850");
        events.push("4C1890");
        return (C1570Branch::IssueCommand, events);
    }
    if !target_value_nonneg {
        if !has_ccc {
            events.push("4C1850");
            events.push("4C1890");
            return (C1570Branch::Waiting, events);
        }
        return (C1570Branch::Waiting, events);
    }
    if word_420 != 0 {
        events.push("4C1850");
        events.push("4C1890");
        return (C1570Branch::IssueCommand, events);
    }
    let mut branch = C1570Branch::Settle;
    if has_ccc {
        if flag_7c4714 || flag_7c4718 {
            if flag_7c4714 {
                events.push("4C0960");
            } else {
                events.push("4C0CB0");
            }
            branch = C1570Branch::FrameUpdate;
        }
        if flag_7c470c {
            events.push("4C11B0");
        }
        if timer_d60 > 0 {
            events.push("4C1850");
        } else if flag_741cc0 <= 0 {
            branch = C1570Branch::FrameUpdate;
        }
        if flag_7c4710 {
            events.push("4C1030");
        }
    }
    (branch, events)
}

// ---------------------------------------------------------------------------
// 0x004FBBF0 -- copy 30 words, collect 7 entries, reset index array
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fbbf0Plan {
    pub word_82656a_low_clear: bool,
    pub word_826566_high_init: u16,
    pub byte_826544: u8,
    pub dword_82657c_from_net: bool,
    pub word_8264c2_zero: bool,
    pub loop_last: i16,
    pub stride_dwords: usize,
    pub cleared_word_8264fc_len: usize,
    pub copy_len_words: usize,
    pub broadcast_from: i16,
    pub broadcast_limit_from_hi: bool,
}

/// `sub_4FBBF0`: writes `word_82656A low = 0`, `word_826566 high = 1`,
/// `byte_826544 = 1`, `dword_82657C = dword_82651C`, `word_8264C2 = 0`;
/// walks i < 7 (starting from the high word of `sub_517670`), selects
/// `dword_826168[28*i] != 0` into 0x826524, stores `dword_826548` only in net
/// mode 2, then fills seven words through `sub_4FBB50`, copies 30 words into
/// `v4`, broadcasts records 1.. on the critical section and returns 0x4EA750.
pub fn sub_4fbbf0_plan() -> Fbbf0Plan {
    Fbbf0Plan {
        word_82656a_low_clear: true,
        word_826566_high_init: 1,
        byte_826544: 1,
        dword_82657c_from_net: true,
        word_8264c2_zero: true,
        loop_last: 6,
        stride_dwords: 28,
        cleared_word_8264fc_len: 8,
        copy_len_words: 30,
        broadcast_from: 1,
        broadcast_limit_from_hi: true,
    }
}

// ---------------------------------------------------------------------------
// 0x004C1EA0 -- save config.dat snapshot
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct C1ea0Plan {
    pub gates: [(&'static str, bool); 4],
    pub alloc_size: u32,
    pub copy_size: u32,
    pub clear_dword: usize,
    pub path_suffix: &'static str,
}

/// `sub_4C1EA0`: only when `dword_825D6C == 0`, `dword_7C4BE4 == 0`,
/// `sub_49E800(0x18A4, this)` and `dword_82581C == 0`; allocates 6308 bytes,
/// copies 6308 from `dword_7C3C04`, clears dword 1016, formats
/// `%sconfig.dat` and calls 0x551720 / 0x545B30.
pub fn sub_4c1ea0_plan() -> C1ea0Plan {
    C1ea0Plan {
        gates: [
            ("825D6C==0", true),
            ("7C4BE4==0", true),
            ("49E800(0x18A4)", true),
            ("82581C==0", true),
        ],
        alloc_size: 6308,
        copy_size: 6308,
        clear_dword: 1016,
        path_suffix: "config.dat",
    }
}

// ---------------------------------------------------------------------------
// 0x004E9610 -- demo slide rotation
// ---------------------------------------------------------------------------

pub const SUB_4E9610_SLIDES: [&str; 4] =
    ["NFStitle.mad", "demoav1.mad", "demoav2.mad", "demoav3.mad"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct E9610Step {
    pub events: Vec<&'static str>,
    pub new_slide: Option<i32>,
    pub result: i32,
    pub stored_pos: Option<(i32, i32)>,
    pub cleared_slide: Option<&'static str>,
}

/// `sub_4E9610`: early returns 0 when `dword_825D44` or `dword_825D54` is
/// nonzero.  When `dword_7C3CE4 == 1` it calls 0x4E95F0 and returns 0.
/// Position change stores `(dword_821B30, dword_821B34)` in `81EB2C/30`;
/// same position and `dword_9E6D54 - dword_821558 >= 5120` advances the slide
/// modulo 4, calls 0x420500, the .mad name handler, `sub_4200A0(98,
/// dword_7C3CF0, v2, 1)`, then 0x4E95F0 and returns 1.
pub fn sub_4e9610_step(
    gate_825d44: bool,
    gate_825d54: bool,
    alternate_mode: bool,
    pos: (i32, i32),
    last_pos: (i32, i32),
    elapsed: i32,
    slide: i32,
) -> E9610Step {
    if gate_825d44 || gate_825d54 {
        return E9610Step {
            events: Vec::new(),
            new_slide: None,
            result: 0,
            stored_pos: None,
            cleared_slide: None,
        };
    }
    let mut events = Vec::new();
    if alternate_mode {
        events.push("4E95F0");
        return E9610Step {
            events,
            new_slide: None,
            result: 0,
            stored_pos: None,
            cleared_slide: None,
        };
    }
    if pos != last_pos {
        events.push("4E95F0");
        return E9610Step {
            events,
            new_slide: None,
            result: 0,
            stored_pos: Some(pos),
            cleared_slide: None,
        };
    }
    if elapsed < 5120 {
        return E9610Step {
            events: Vec::new(),
            new_slide: None,
            result: 0,
            stored_pos: None,
            cleared_slide: None,
        };
    }
    let idx = slide.rem_euclid(4);
    events.push("420500");
    events.push("4E94A0");
    events.push("4200A0(98,dword_7C3CF0,v2,1)");
    events.push("4E95F0");
    E9610Step {
        events,
        new_slide: Some((slide + 1) % 4),
        result: 1,
        stored_pos: None,
        cleared_slide: Some(SUB_4E9610_SLIDES[idx as usize]),
    }
}

// ---------------------------------------------------------------------------
// 0x004A3E20 -- per-car score and ordinal accumulation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct A3e20Outcome {
    pub scores: Vec<(usize, u16)>,
    pub totals: Vec<(usize, u16)>,
    pub ordinals: Vec<(usize, u16)>,
    pub counter_bumped: bool,
}

/// `sub_4A3E20`: for each present car it writes the score table value at
/// word offset `34 + 2*slot`, adds it at `66 + 2*slot`, then assigns running
/// ordinals at `2 + 2*slot` for slots 0..=8.  In net mode 2 the score source
/// is `dword_5B8868[8*v11 + i]`, otherwise `word(&dword_5B87F6 + i + 1)`.
/// When `sub_52C4F0` is nonzero the first word of `byte_7C4C3A` is bumped.
pub fn sub_4a3e20_accumulate(
    present: &[bool],
    slots: &[usize],
    scores: &[u16],
    bump_counter: bool,
) -> A3e20Outcome {
    let mut totals: Vec<(usize, u16)> = Vec::new();
    let mut score_out = Vec::new();
    for (i, &is_present) in present.iter().enumerate() {
        if !is_present {
            continue;
        }
        let slot = slots.get(i).copied().unwrap_or(0);
        let score = scores.get(i).copied().unwrap_or(0);
        score_out.push((slot, score));
        let pos = totals.iter().position(|&(s, _)| s == slot);
        match pos {
            Some(p) => totals[p].1 = totals[p].1.wrapping_add(score),
            None => totals.push((slot, score)),
        }
    }
    let mut ordinals = Vec::new();
    let mut ordinal = 0u16;
    for (i, &is_present) in present.iter().take(9).enumerate() {
        if is_present {
            let slot = slots.get(i).copied().unwrap_or(0);
            ordinals.push((slot, ordinal));
            ordinal += 1;
        }
    }
    A3e20Outcome {
        scores: score_out,
        totals,
        ordinals,
        counter_bumped: bump_counter,
    }
}

// ---------------------------------------------------------------------------
// 0x004B8FC0 / 0x004B8DE0 -- per-lane slot table walks
// ---------------------------------------------------------------------------

/// `sub_4B8FC0`: for each lane `i < count` with a non-null table entry it
/// calls `sub_5347D0` three times and stores the words at +2, +8 and +14.
/// The pure helper returns the entries visited; the three call results fill
/// `[entry[2], entry[8], entry[14]]`.
pub fn sub_4b8fc0_visit(count: usize, present: &[bool]) -> Vec<(usize, [usize; 3])> {
    let mut out = Vec::new();
    for i in 0..count {
        if present.get(i).copied().unwrap_or(false) {
            out.push((i, [2, 8, 14]));
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct B8de0Entry {
    pub word2: u16,
    pub word3: u16,
    pub word4: u16,
    pub word9: u16,
    pub word10: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct B8de0Rect {
    pub at_140: u16,
    pub at_142: u16,
    pub at_144: u16,
    pub at_146: u16,
}

/// `sub_4B8DE0`: the two table families (`off_5B9680` for `dword_729284 != 0`,
/// `off_5B9920` otherwise).  Network mode adds `v9[2]/v9[3]` to base words
/// at +12/+14 and copies `v9[0]/v9[1]` to the scratch words.  Non-network
/// mode selects `v8[9]/v8[10]` when `v8[2] == 0xFFFF`, else `v8[3]/v8[4]`,
/// and calls `sub_535480` to fill the scratch pair.  `present` supplies the
/// table null check; output words are at offsets 140, 142, 144, 146.
pub fn sub_4b8de0_place(
    network: bool,
    present: bool,
    entry: B8de0Entry,
    base_12: u16,
    base_14: u16,
    scratch: (u16, u16),
) -> Option<B8de0Rect> {
    if !present {
        return None;
    }
    let (at_140, at_144, at_146) = if network {
        (entry.word3.wrapping_add(base_14), scratch.0, scratch.1)
    } else if entry.word3 == 0xFFFF {
        (entry.word10.wrapping_add(base_14), scratch.0, scratch.1)
    } else {
        (entry.word4.wrapping_add(base_14), scratch.0, scratch.1)
    };
    let at_142 = if network {
        entry.word2.wrapping_add(base_12)
    } else if entry.word3 == 0xFFFF {
        entry.word9.wrapping_add(base_12)
    } else {
        entry.word3.wrapping_add(base_12)
    };
    if network {
        // network mode copies v9[0]/v9[1] into +144/+146 instead of scratch
        return Some(B8de0Rect {
            at_140,
            at_142,
            at_144: entry.word9,
            at_146: entry.word10,
        });
    }
    Some(B8de0Rect {
        at_140,
        at_142,
        at_144,
        at_146,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch215_point_transform_and_view_projection_match_dump_words() {
        let basis = [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0];
        let points = [[1.0, 2.0, 3.0], [0.5, -1.0, 2.0]];
        let out = sub_4b3a20_transform(1, 2, &points, &basis, [10.0, 20.0, 30.0]).unwrap();
        assert_eq!(out, [11.0, 17.0, 38.0]);
        assert_eq!(sub_4b3a20_transform(2, 2, &points, &basis, [0.0; 3]), None);
        assert_eq!(out.map(f32::to_bits), [0x41300000, 0x41880000, 0x42180000]);

        let k = SUB_4CA9F0_K;
        assert_eq!(k.to_bits(), 0x44b4_da6e);
        assert_eq!(SUB_4CA9F0_K_NEG.to_bits(), 0xc4b4_da6e);
        let mut m = [0.0f32; 26];
        m[17] = 1.0;
        m[21] = 1.0;
        m[25] = 1.0;
        let inside = sub_4ca9f0_project([0.0, 0.0, 2.0], &m, 7);
        assert_eq!(inside.flags, 0);
        assert_eq!(inside.x.to_bits(), 0x44f0_0000);
        assert_eq!(inside.y.to_bits(), 0x447f_0000);
        assert_eq!(inside.inv_w.to_bits(), 0x3f00_0000);
        assert_eq!(inside.tag, 7);
        let left = sub_4ca9f0_project([-6.0, 0.0, 2.0], &m, 0);
        assert_eq!(left.flags, 1);
        assert_eq!(left.x.to_bits(), 0xc517_47a4);
        let right = sub_4ca9f0_project([6.0, 0.0, 2.0], &m, 0);
        assert_eq!(right.flags, 2);
        assert_eq!(right.x.to_bits(), 0x45c3_a3d2);
        let top = sub_4ca9f0_project([0.0, 2.0, 2.0], &m, 0);
        assert_eq!(top.flags, 8);
        assert_eq!(top.y.to_bits(), 0xc3d5_69b8);
        let bottom = sub_4ca9f0_project([0.0, -2.0, 2.0], &m, 0);
        assert_eq!(bottom.flags, 4);
        assert_eq!(bottom.y.to_bits(), 0x451a_2d37);
        let behind = sub_4ca9f0_project([0.0, 0.0, -1.0], &m, 0);
        assert_eq!(behind.flags, 16);
        assert_eq!(behind.inv_w.to_bits(), 0xbf80_0000);
        let zero_w = sub_4ca9f0_project([0.0, 0.0, 0.0], &m, 0);
        assert_eq!(zero_w.w.to_bits(), 0x3780_0080);
        assert_eq!(zero_w.inv_w.to_bits(), 0x477f_ff00);
        assert_eq!(zero_w.flags, 16);
    }

    #[test]
    fn batch215_width_scaling_geometry_and_layout_thresholds_match_dump() {
        let s512 = sub_4ce5e0_scaling(512);
        assert_eq!(s512.return_bits, 512);
        assert_eq!(s512.f68.to_bits(), 0x3f75_c290);
        assert_eq!(s512.f6c.to_bits(), 0x3f4c_cccd);
        assert_eq!(s512.f70.to_bits(), 0x3f23_d70b);
        assert_eq!(s512.f74.to_bits(), 0x3ef5_c290);
        assert_eq!(s512.f78.to_bits(), 0x3ecc_cccd);
        let s321 = sub_4ce5e0_scaling(321);
        assert_eq!(s321.return_bits, 0x3f00_0000);
        assert_eq!(s321.f6c.to_bits(), 0x3f33_3333);
        assert_eq!(s321.f70.to_bits(), 0x3f26_6666);
        let s320 = sub_4ce5e0_scaling(320);
        assert_eq!(s320.return_bits, 0x3f4c_cccd);
        assert_eq!(s320.f68.to_bits(), 0x3f99_999a);
        assert_eq!(s320.f6c, 1.0);
        let s800 = sub_4ce5e0_scaling(800);
        assert_eq!(s800.return_bits, 800);
        assert_eq!(s800.f68.to_bits(), 0x3fc0_0001);
        assert_eq!(s800.f6c.to_bits(), 0x3fa0_0000);

        // pairfinal 0x81154C..0x811558 for index 0:
        // v9=76.5, v7=4.5, v10=526.5, v8=391.5.
        let bounds = [4.5, 391.5, 76.5, 526.5];
        let g = sub_4de3c0_update(2, bounds, 1.0);
        assert_eq!(g.scale, 1.0);
        assert_eq!(g.value, 193.5);
        assert_eq!(g.center_x, Some(198.0));
        assert_eq!(g.center_y, Some(301.5));
        let up = sub_4de3c0_update(1, bounds, 1.0);
        assert_eq!(up.scale, 1.0);
        let grow = sub_4de3c0_update(0, bounds, 3.95);
        assert_eq!(grow.scale, 4.0);
        assert_eq!(grow.center_x, None);
        let shrink = sub_4de3c0_update(1, bounds, 2.0);
        assert_eq!(shrink.scale, 1.9);
        assert_eq!(shrink.value.to_bits(), (387.0f32 * 0.5 * 1.9).to_bits());

        assert_eq!(sub_4bfbb0_step(70, 10, true).clamped, Some(30));
        assert_eq!(sub_4bfbb0_step(70, 10, true).emitted, Some((0xE, 1500)));
        assert_eq!(sub_4bfbb0_step(0, 10, true).clamped, Some(100));
        assert_eq!(sub_4bfbb0_step(0, 10, true).emitted, Some((0xE, 5000)));
        assert_eq!(sub_4bfbb0_step(250, 3, true).clamped, Some(1));
        assert_eq!(sub_4bfbb0_step(250, 3, true).emitted, Some((0xE, 15)));
        assert_eq!(
            sub_4bfbb0_step(37, 10, false),
            ProgressStep {
                clamped: None,
                emitted: None
            }
        );

        assert_eq!(
            sub_4f4c00_branch(0, 0, 0x3e80_0000, 0.9),
            LayoutBranch::SwapTarget
        );
        assert_eq!(
            sub_4f4c00_branch(0, 0, 0x3f19_999a, 0.9),
            LayoutBranch::NearTarget
        );
        assert_eq!(
            sub_4f4c00_branch(0, 0, 0x3f19_999a, 0.5),
            LayoutBranch::NearTarget
        );
        assert_eq!(
            sub_4f4c00_branch(1, 0, 0x3f80_0000, 0.0),
            LayoutBranch::EarlyCopy
        );
        assert_eq!(
            sub_4f4c00_branch(1, 4, 0x3f80_0000, 0.0),
            LayoutBranch::NearTarget
        );
    }

    #[test]
    fn batch215_repair_and_text_width_helpers_match_decompiled_constants() {
        let t = sub_49ca60_trigger(0.8, 0.5, true).unwrap();
        assert_eq!(t.flag, Some("72B584"));
        assert_eq!(t.delta, -0.5);
        assert_eq!(t.free_size, None);
        assert!(sub_49ca60_trigger(0.5, 0.5, true).is_none());
        assert!(sub_49ca60_trigger(0.8, 0.5, false).is_none());
        let b = sub_49cb30_trigger(0.5, 0.5, true).unwrap();
        assert_eq!(b.flag, Some("72B588"));
        assert_eq!(b.free_size, Some(16));
        assert_eq!(b.delta, -0.5);
        assert!(sub_49cb30_trigger(0.5, 0.5, false).is_none());
        let c = sub_49cc30_trigger(0.51, 0.5, true).unwrap();
        assert_eq!(c.flag, Some("72B58C"));
        assert_eq!(c.free_size, Some(16));
        assert_eq!(c.delta, -0.5);
        assert!(sub_49cc30_trigger(0.5, 0.5, true).is_none());

        assert_eq!(sub_4a6b20_width(80, 100, &[90, 120, 110]), 155);
        assert_eq!(sub_4a6b20_width(80, 100, &[90, 110]), 155);
        assert_eq!(sub_4a6b20_width(80, 100, &[80, 90]), 125);
        assert_eq!(sub_4a6b20_width(200, 100, &[]), 245);

        assert_eq!(sub_49fa40_x(1, 300, 80), 220);
        assert_eq!(sub_49fa40_x(4, 300, 80), 220);
        assert_eq!(sub_49fa40_x(2, 300, 80), 260);
        assert_eq!(sub_49fa40_x(5, 300, 81), 260);
        assert_eq!(sub_49fa40_x(0, 300, 80), 300);
        assert_eq!(sub_49fa40_overhang(10, 12, 50, 99), 49);
        assert_eq!(sub_49fa40_overhang(10, 9, 50, 63), 70);
    }

    #[test]
    fn batch215_strings_and_constants_match_pairfinal_snapshot() {
        // flt_59967B..flt_59968B and dbl_597CED / flt_59A4B5 read from the dump.
        assert_eq!(SUB_4A2A20_MIN_WEIGHT.to_bits(), 0.1f64.to_bits());
        assert_eq!(sub_4860c0_route(0), Some(("rp4", "484E10")));
        assert_eq!(sub_4860c0_route(1), Some(("gst", "485270")));
        assert_eq!(sub_4860c0_route(2), Some(("kot", "484FB0")));
        assert_eq!(sub_4860c0_route(3), Some(("trn", "485100")));
        assert_eq!(sub_4860c0_route(4), None);
        assert_eq!(
            sub_4860c0_path("E:\\NFS4\\", "slot1", 2).as_deref(),
            Some("E:\\NFS4\\Saves\\slot1.kot")
        );
        // Comma token table at 0x596FDE; sscanf("%d") accepts a numeric prefix.
        assert_eq!(sub_48e940_scan_int("5, 12, -7,foo,9", 0), Some(5));
        assert_eq!(sub_48e940_scan_int("5, 12, -7,foo,9", 1), Some(12));
        assert_eq!(sub_48e940_scan_int("5, 12, -7,foo,9", 2), Some(-7));
        assert_eq!(sub_48e940_scan_int("5, 12, -7,foo,9", 3), None);
        assert_eq!(sub_48e940_scan_int("5, 12, -7,foo,9", 4), Some(9));
        assert_eq!(sub_48e940_scan_int("5, 12", 2), None);
        assert_eq!(
            sub_4b1aa0_replace_ext("DATA\\TRACKS\\UK\\TR.QFS", true).as_deref(),
            Some("DATA\\TRACKS\\UK\\TR.qfs")
        );
        assert_eq!(
            sub_4b1aa0_replace_ext("TR.BIN", false).as_deref(),
            Some("TR.fsh")
        );
        assert_eq!(
            sub_4b1aa0_archive_names(),
            ["0000", "0001", "0002", "0003", "0004"]
        );
        // Key strings read at 0x597B5A..0x597B97.
        let st = A1a10State {
            car1: 7,
            car2: 9,
            opponent_slots: 2,
            cr_show: 13,
            present: 17,
            previous: 21,
        };
        assert_eq!(sub_4a1a10_resolve("car1", &st), (7, 7));
        assert_eq!(sub_4a1a10_resolve("car2", &st), (9, 9));
        assert_eq!(sub_4a1a10_resolve("opponent", &st), (7, 7));
        let st6 = A1a10State {
            opponent_slots: 8,
            ..st
        };
        assert_eq!(sub_4a1a10_resolve("opponent", &st6), (3, 3));
        assert_eq!(sub_4a1a10_resolve("showcase", &st), (-1, -1));
        assert_eq!(sub_4a1a10_resolve("interior", &st), (-1, -1));
        assert_eq!(sub_4a1a10_resolve("slides", &st), (-1, -1));
        assert_eq!(sub_4a1a10_resolve("cr_SHOW", &st), (13, 13));
        assert_eq!(sub_4a1a10_resolve("Cr_garag", &st), (13, 13));
        assert_eq!(sub_4a1a10_resolve("Cr_GARAG", &st), (21, 21));
        assert_eq!(sub_4a1a10_resolve("PRESENT", &st), (17, 17));
        assert_eq!(sub_4a1a10_resolve("unknown", &st), (21, 21));
    }

    #[test]
    fn batch215_tile_assignment_and_state_transitions_match_counts() {
        let mut available = vec![false; 21];
        available[0] = true;
        available[3] = true;
        available[20] = true;
        let weights = vec![0.05f32; 21];
        let tiles = sub_4a2a20_assign(&available, &weights);
        assert_eq!(tiles.assigned, vec![(0, 0, 0.1), (1, 3, 0.1), (2, 20, 0.1)]);
        assert!(tiles.stopped);
        assert_eq!(tiles.disabled_from, 3);
        assert_eq!(tiles.assigned.len(), 3);
        let mut all = vec![true; 21];
        all[20] = false;
        let tiles20 = sub_4a2a20_assign(&all, &weights);
        assert_eq!(tiles20.assigned.len(), 20);
        assert!(tiles20.stopped);
        assert_eq!(tiles20.disabled_from, 20);

        let mut counter = 0;
        let ev = sub_4df880_step(2, false, false, &mut counter, true, 0, false);
        assert!(ev.is_empty());
        assert_eq!(counter, 1);
        let ev = sub_4df880_step(2, true, false, &mut counter, true, 0, false);
        assert!(ev.is_empty());
        assert_eq!(counter, 1);
        let ev = sub_4df880_step(0, false, false, &mut counter, true, 1, true);
        assert_eq!(ev, vec![0x5211F0, 0x5211F0]);
        let ev = sub_4df880_step(0, false, false, &mut counter, true, 1, false);
        assert_eq!(ev, vec![0x5211F0]);
        let ev = sub_4df880_step(0, false, false, &mut counter, true, 2, true);
        assert_eq!(ev, vec![0x51DA60]);
        let ev = sub_4df880_step(0, false, false, &mut counter, false, 1, true);
        assert!(ev.is_empty());
        let ev = sub_4df880_step(0, false, false, &mut counter, true, 0, false);
        assert_eq!(ev, vec![0x5211F0]);

        let run = sub_4f2790_run(55, true, 0, 1, 0x1234);
        assert_eq!(run.restored_mode, 55);
        assert_eq!(run.new_823e04, Some(0x1234));
        assert_eq!(run.events, vec!["557D80", "4F25A0(9600,8)"]);
        assert!(!run.create_critical_section);
        let run2 = sub_4f2790_run(77, false, 1, 0, 9);
        assert_eq!(run2.restored_mode, 77);
        assert!(!run2.init_ran);
        assert_eq!(run2.new_823e04, None);
        assert!(run2.events.is_empty());
        assert!(run2.create_critical_section);
    }

    #[test]
    fn batch215_reset_and_descriptor_words_match_decompiled_constants() {
        let r = sub_4fb9c0_reset();
        assert_eq!(r.byte_5bd250, 0);
        assert_eq!(r.dword_5c5790, 3200);
        assert_eq!(r.zero_words_8264c0, 22);
        assert_eq!(r.zero_groups, [(0x8264EC, 8), (0x8264FC, 8)]);
        assert_eq!(r.free_size, 896);
        assert_eq!(r.panel_count, 8);
        assert_eq!(r.panel_stride, 28);
        let d = sub_4f2e40_descriptor();
        assert_eq!(d.words, [0x4F2EC0, 31, 0, 1]);
        assert_eq!(d.queue, 0x824444);
        assert_eq!(d.events, ["4E4DC0", "4E4F10"]);

        let out = sub_4f4310_update(true, true, false, 42, true, true, 0x85, 9, 9);
        assert_eq!(out.field_224, Some(42));
        assert_eq!(out.events, vec!["4F3BF0", "4F3D60"]);
        assert_eq!(out.field_468, 0x85);
        assert_eq!(out.field_472, 0x05);
        let out2 = sub_4f4310_update(true, true, true, 42, false, false, 0x85, 9, 9);
        assert_eq!(out2.field_224, Some(0));
        assert_eq!(out2.field_468, 1);
        assert_eq!(out2.field_472, 1);
        let out3 = sub_4f4310_update(true, false, false, 42, false, false, 0, 9, 9);
        assert_eq!(out3.field_224, Some(0));
        let out4 = sub_4f4310_update(false, true, false, 42, true, true, 0x85, 9, 9);
        assert!(!out4.changed);
        assert_eq!(out4.field_468, 9);
    }

    #[test]
    fn batch215_widget_wiring_matches_dumped_names_and_handlers() {
        let wiring = sub_49d3a0_wire(true);
        assert_eq!(
            wiring[0],
            RepairBinding::Handler("REPAIR_ALL", 132, 0x49CD30)
        );
        assert_eq!(
            wiring[1],
            RepairBinding::Handler("REPAIR_BODY", 132, 0x49C900)
        );
        assert_eq!(
            wiring[2],
            RepairBinding::Handler("REPAIR_ENGINE", 132, 0x49CA60)
        );
        assert_eq!(
            wiring[3],
            RepairBinding::Handler("REPAIR_SUSPENSION", 132, 0x49CB30)
        );
        assert_eq!(
            wiring[4],
            RepairBinding::Handler("REPAIR_STEERING", 132, 0x49CC30)
        );
        assert_eq!(
            wiring[5],
            RepairBinding::ThreeD {
                reset_4481b0: true,
                has_23: true,
                set_69: true
            }
        );
        assert_eq!(
            wiring[6],
            RepairBinding::Handler("REPAIR_BARS", 68, 0x49D260)
        );
        assert_eq!(wiring[7], RepairBinding::OrFlags("REPAIR_BARS", 1));
        assert_eq!(wiring.len(), 8);

        let setup = sub_4c1a50_setup(0).unwrap();
        assert_eq!(setup[0].target, 0x7C4B40);
        assert_eq!(setup[0].index, 0);
        assert_eq!(setup[0].bytes, [0x7C4B51, 0x7C4B52, 0x7C4B53]);
        assert_eq!(setup[1].target, 0x7C4B94);
        assert_eq!(setup[1].index, 1);
        assert_eq!(setup[1].bytes, [0x7C4BA5, 0x7C4BA6, 0x7C4BA7]);
        assert!(sub_4c1a50_setup(1).is_none());

        let reg = sub_4a10c0_register(
            0x100,
            [0x11, 0x12, 0x13, 0x14, 0x15],
            [true, false, true, false, true],
            2,
        );
        assert_eq!(reg.main_handle, 0x100);
        assert_eq!(reg.badges, [0x11, 0, 0x13, 0, 0x15]);
        assert_eq!(reg.count, 5);
        assert_eq!(reg.menu_mode, 2);
        assert_eq!(reg.callback, "4A1020");
        assert_eq!(reg.extra_flag, 1);

        let d2 = sub_4a0d40_setup(true, true, "campaign", [0xA1, 0xA2], [0xB1, 0xB2]);
        assert_eq!(d2.header_count, 2);
        assert_eq!(d2.head_handles, [0xA1, 0xA2]);
        assert_eq!(d2.reply_handles, [0xB1, 0xB2]);
        assert_eq!(d2.text, "campaign");
        assert_eq!(d2.call_args, [2, 0, 0xA, 1, -1]);
        assert_eq!(d2.callback, "4A0C30");
        assert_eq!(d2.flag_72b800, 0);
        let d1 = sub_4a0d40_setup(false, false, "", [0xA1, 0], [0xB1, 0]);
        assert_eq!(d1.header_count, 1);
        assert_eq!(d1.callback, "4A0B10");
    }

    #[test]
    fn batch215_queue_append_and_selector_routes_match_decompile() {
        let mut q = E4Queue {
            nodes: Vec::new(),
            head: None,
            tail: None,
            count: 0,
            limit: 2,
            flags: 0,
            serial: 0x900,
            recycled: false,
        };
        assert!(!sub_4e4fc0_append(&mut q, false, Some(8)));
        assert!(sub_4e4fc0_append(&mut q, true, Some(8)));
        assert_eq!(q.head, Some(0));
        assert_eq!(q.tail, Some(0));
        assert_eq!(q.count, 1);
        assert_eq!(q.flags, 1);
        assert_eq!(q.nodes[0].value, 0x900);
        assert!(sub_4e4fc0_append(&mut q, true, Some(8)));
        assert!(!q.recycled);
        assert_eq!(q.nodes[0].next, Some(1));
        assert!(sub_4e4fc0_append(&mut q, true, Some(8)));
        assert!(q.recycled);
        assert_eq!(q.count, 3);
        assert_eq!(q.nodes[2].next, None);

        assert_eq!(sub_4bc770_dispatch(2, 77), ("4BAE50", 77));
        assert_eq!(sub_4bc770_dispatch(1, 77), ("4B9390", 0));
        assert_eq!(sub_4de2c0_route(true, 99), Some((3, 1)));
        assert_eq!(sub_4de2c0_route(false, 0), Some((3, 0)));
        assert_eq!(sub_4de2c0_route(false, 1), Some((0, 1)));
        assert_eq!(sub_4de2c0_route(false, 2), Some((1, 1)));
        assert_eq!(sub_4de2c0_route(false, 3), Some((2, 1)));
        assert_eq!(sub_4de2c0_route(false, 4), None);
    }

    #[test]
    fn batch215_free_sizes_offsets_and_quantisation_match_dump_constants() {
        let s = sub_4ca100_setup();
        assert_eq!(s.frees, [1572, 12, 12, 68, 4]);
        assert_eq!(s.counter, 100);
        assert_eq!(s.calls, ["4C70A0", "4C93B0", "4C9C30", "4C95A0"]);
        assert_eq!(
            sub_4ec710_adjust(100, 200, Some((0x0005_0007, -0x0000_FFFE))),
            (105, 199)
        );
        assert_eq!(sub_4ec710_adjust(100, 200, None), (100, 200));

        assert_eq!(sub_4f6ef0_quantize(64), Some(0.015625));
        assert_eq!(sub_4f6ef0_quantize(32), Some(0.03125));
        assert_eq!(sub_4f6ef0_quantize(16), None);
        assert_eq!(0.015625f32.to_bits(), 0x3c80_0000);
        assert_eq!(0.03125f32.to_bits(), 0x3d00_0000);
        let step = sub_4f6ef0_step(true, true, 64, [4.0, 8.0, 12.0], 5, 0.03125, true).unwrap();
        assert_eq!(step.scale, Some(0.015625));
        assert_eq!(step.scaled, Some([0.0625, 0.125, 0.1875]));
        assert!(!step.reset);
        assert_eq!(step.next_timer, 4);
        let step = sub_4f6ef0_step(true, true, 32, [1.0, 1.0, 1.0], 1, 0.03125, true).unwrap();
        assert!(step.reset);
        assert_eq!(step.next_timer, 32);
        assert_eq!(step.next_ratio, 0.0);
        let step = sub_4f6ef0_step(true, true, 64, [1.0, 1.0, 1.0], 5, 0.03126, true).unwrap();
        assert!(step.reset);
        assert_eq!(step.next_timer, 64);
        assert!(sub_4f6ef0_step(false, true, 64, [0.0; 3], 5, 0.0, true).is_none());
        assert!(sub_4f6ef0_step(true, false, 64, [0.0; 3], 5, 0.0, true).is_none());

        let origin = [1.0f32, 2.0, 3.0];
        let pts = [
            [4.0, 6.0, 8.0],
            [0.0, 0.0, 0.0],
            [-1.0, 1.0, 2.0],
            [2.0, 2.0, 2.0],
            [9.0, 9.0, 9.0],
        ];
        let off = sub_4f51a0_offsets(1, 0, origin, &pts).unwrap();
        assert_eq!(off[0], [3.0, 4.0, 5.0]);
        assert_eq!(off[1], [-1.0, -2.0, -3.0]);
        assert_eq!(off[4], [8.0, 7.0, 6.0]);
        assert!(sub_4f51a0_offsets(0, 0, origin, &pts).is_none());
        assert!(sub_4f51a0_offsets(1, 1, origin, &pts).is_none());
        assert_eq!(sub_4f51a0_zeroed(), [0.0; 5]);
    }

    #[test]
    fn batch215_menu_navigation_and_slide_rotation_match_tables() {
        let text = [5u16, 6, 7, 0, 9];
        assert_eq!(sub_4aca70_next_index(0, &text, None), 1);
        assert_eq!(sub_4aca70_next_index(1, &text, None), 2);
        assert_eq!(sub_4aca70_next_index(2, &text, None), 0);
        assert_eq!(sub_4aca70_next_index(4, &text, None), 0);
        assert_eq!(sub_4aca70_next_index(0, &text, Some(&[1, 0, 1, 1, 0])), 2);
        assert_eq!(sub_4aca70_next_index(0, &text, Some(&[0; 5])), 0);

        let mut st = AcaState {
            has_list: false,
            has_handler: false,
            handler_ret: 0,
            mode_7c4bec: 1,
            net_82651c: 0,
            word_82650c: 1,
            event_4ea890: false,
            entry96: false,
            toggle_7c4d3c: false,
        };
        assert_eq!(sub_4aca70_menu(false, AcaMenu::RaceNow, &st).result, 0);
        assert_eq!(sub_4aca70_menu(true, AcaMenu::RaceNow, &st).result, 6);
        st.mode_7c4bec = 2;
        let out = sub_4aca70_menu(true, AcaMenu::RaceNow, &st);
        assert_eq!(out.result, 0);
        assert_eq!(out.events, Vec::<u32>::new());
        st.net_82651c = 2;
        let out = sub_4aca70_menu(true, AcaMenu::RaceNow, &st);
        assert_eq!(out.events, vec![0x516730]);
        st.net_82651c = 0;
        st.word_82650c = 0;
        let out = sub_4aca70_menu(true, AcaMenu::RaceNow, &st);
        assert_eq!(out.next_7c4d3c, Some(true));
        assert_eq!(sub_4aca70_menu(true, AcaMenu::ExitProgram, &st).result, 10);
        assert_eq!(sub_4aca70_menu(true, AcaMenu::Other, &st).result, 3);
        st.entry96 = true;
        assert_eq!(sub_4aca70_menu(true, AcaMenu::Other, &st).result, 5);
        st.has_handler = true;
        st.handler_ret = 0x55;
        assert_eq!(sub_4aca70_menu(true, AcaMenu::Other, &st).result, 0x55);
        st.has_list = true;
        assert_eq!(sub_4aca70_menu(true, AcaMenu::Other, &st).result, 2);
        assert_eq!(sub_4aca70_menu(false, AcaMenu::Other, &st).result, 0);

        let step = sub_4e9610_step(false, false, false, (10, 20), (10, 20), 5120, 3);
        assert_eq!(step.result, 1);
        assert_eq!(step.new_slide, Some(0));
        assert_eq!(step.cleared_slide, Some("demoav3.mad"));
        assert!(step.events.contains(&"420500"));
        assert!(step.events.contains(&"4200A0(98,dword_7C3CF0,v2,1)"));
        let step = sub_4e9610_step(false, false, false, (10, 20), (10, 20), 5119, 0);
        assert_eq!(step.result, 0);
        assert!(step.events.is_empty());
        let step = sub_4e9610_step(false, false, false, (11, 20), (10, 20), 5120, 0);
        assert_eq!(step.result, 0);
        assert_eq!(step.stored_pos, Some((11, 20)));
        let step = sub_4e9610_step(true, false, false, (10, 20), (10, 20), 5120, 0);
        assert_eq!(step.result, 0);
        let step = sub_4e9610_step(false, false, true, (10, 20), (10, 20), 5120, 0);
        assert_eq!(step.result, 0);
        assert_eq!(step.events, vec!["4E95F0"]);
    }

    #[test]
    fn batch215_score_layout_and_lane_tables_match_offsets() {
        let out = sub_4a3e20_accumulate(
            &[true, false, true, true],
            &[1, 0, 1, 4],
            &[10, 999, 20, 5],
            true,
        );
        assert_eq!(out.scores, vec![(1, 10), (1, 20), (4, 5)]);
        assert_eq!(out.totals, vec![(1, 30), (4, 5)]);
        assert_eq!(out.ordinals, vec![(1, 0), (1, 1), (4, 2)]);
        assert!(out.counter_bumped);

        let visits = sub_4b8fc0_visit(3, &[true, false, true]);
        assert_eq!(visits, vec![(0, [2, 8, 14]), (2, [2, 8, 14])]);
        let entry = B8de0Entry {
            word2: 100,
            word3: 0xFFFF,
            word4: 7,
            word9: 11,
            word10: 12,
        };
        let r = sub_4b8de0_place(false, true, entry, 1000, 2000, (3, 4)).unwrap();
        assert_eq!(r.at_142, 1011);
        assert_eq!(r.at_140, 2012);
        assert_eq!(r.at_144, 3);
        assert_eq!(r.at_146, 4);
        let e2 = B8de0Entry { word3: 9, ..entry };
        let r = sub_4b8de0_place(false, true, e2, 1000, 2000, (3, 4)).unwrap();
        assert_eq!(r.at_142, 1009);
        assert_eq!(r.at_140, 2007);
        let r = sub_4b8de0_place(true, true, e2, 1000, 2000, (0, 0)).unwrap();
        assert_eq!(r.at_142, 1100);
        assert_eq!(r.at_140, 2009);
        assert_eq!(r.at_144, 11);
        assert_eq!(r.at_146, 12);
        assert!(sub_4b8de0_place(true, false, e2, 0, 0, (0, 0)).is_none());
    }

    #[test]
    fn batch215_sound_plan_and_setup_constants_match_decompiled_words() {
        let plan = sub_49e6d0_plan("hello", 1, false, 320, 240, 9);
        assert!(plan.saved_mode_16);
        assert_eq!(plan.text.as_deref(), Some("hello"));
        assert_eq!(plan.coords, Some((320, 240)));
        assert_eq!(plan.events, vec![(0x2BF, 4), (1, 0), (0x2BF, 0)]);
        assert_eq!(plan.restored_mode, 9);
        let plan = sub_49e6d0_plan("", 1, false, 320, 240, 9);
        assert!(!plan.saved_mode_16);
        assert!(plan.events.is_empty());
        assert_eq!(plan.coords, None);
        let plan = sub_49e6d0_plan("x", 0, true, 1, 2, 9);
        assert_eq!(plan.coords, None);

        let p = sub_4c3570_header(1);
        assert_eq!(p.words_20_24_28_32_36_100, [0, 0, 1, 0, 0, 0]);
        assert_eq!(p.copy_60_len, 0x1C);
        assert_eq!(p.random_range, 7);
        let plan = sub_4fbbf0_plan();
        assert_eq!(plan.loop_last, 6);
        assert_eq!(plan.stride_dwords, 28);
        assert_eq!(plan.cleared_word_8264fc_len, 8);
        assert_eq!(plan.copy_len_words, 30);
        let c = sub_4c1ea0_plan();
        assert_eq!(c.alloc_size, 6308);
        assert_eq!(c.copy_size, 6308);
        assert_eq!(c.clear_dword, 1016);
        assert_eq!(c.path_suffix, "config.dat");
        assert!(c.gates.iter().all(|&(_, v)| v));

        let (b, ev) = sub_4c1570_branch(
            true, true, 1, 0, true, 0, true, 0, 0, true, false, false, true,
        );
        assert_eq!(b, C1570Branch::FrameUpdate);
        assert!(ev.contains(&"4C11B0"));
        let (b, ev) = sub_4c1570_branch(
            true, true, 1, 0, true, 0, true, 1, 0, false, true, false, false,
        );
        assert_eq!(b, C1570Branch::FrameUpdate);
        assert_eq!(ev, vec!["4C0960", "4C1850"]);
        let (b, _) = sub_4c1570_branch(
            true, true, 1, 0, false, 0, false, 0, 0, false, false, false, false,
        );
        assert_eq!(b, C1570Branch::Waiting);
        let (b, _) = sub_4c1570_branch(
            true, true, 1, 0, true, 1, true, 0, 0, false, false, false, false,
        );
        assert_eq!(b, C1570Branch::IssueCommand);
        let (b, _) = sub_4c1570_branch(
            true, false, 1, 0, true, 0, true, 0, 0, true, false, false, true,
        );
        assert_eq!(b, C1570Branch::Inactive);
    }
}
