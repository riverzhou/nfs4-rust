//! Alignment batch 172: retail 4.50 code in `0x00500000..0x00590000`.
//!
//! Every function below restates one `re/decompiled/all/*.c` body as safe
//! Rust. Tests pin the Hex-Rays constants and, where the state is present in
//! the capture, the `build/rdc/pairfinal.full.bin` values.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Audio gain selectors and mixers (0x56815E / 0x57B2DE families)
// ---------------------------------------------------------------------------

/// `flt_5C6450` and `flt_5C7B00` are both `0x3C010203` in pairfinal, which is
/// not the nearest `f32` to `1/127` (`0x3C010204`).  At level 127 the product
/// therefore rounds to `0x3F7FFFFE`, not 1.0; the callers use dedicated unity
/// mixers for the both-full-level case.
pub const RETAIL_AUDIO_MIX_GAIN: f32 = f32::from_bits(0x3c01_0203);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonoMixKind {
    BothGains,
    Unity,
    LeftGainOnly,
    RightGainOnly,
    LeftGainRightUnity,
    LeftUnityRightGain,
    Silent,
}

impl MonoMixKind {
    /// Address of the retail mixer body selected by `sub_56815E`.
    pub const fn retail_entry(self) -> u32 {
        match self {
            Self::BothGains => 0x0056_81EE,
            Self::Unity => 0x0056_827E,
            Self::LeftGainOnly => 0x0056_82ED,
            Self::RightGainOnly => 0x0056_8369,
            Self::LeftGainRightUnity => 0x0056_83E6,
            Self::LeftUnityRightGain => 0x0056_846B,
            Self::Silent => 0x0056_84F1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MonoMixerSpec {
    pub gain_left: f32,
    pub gain_right: f32,
    pub kind: MonoMixKind,
}

/// `sub_56815E`: convert two 0..127 levels into the two stored gains and pick
/// one of the mono-to-stereo mixing bodies.  `a2` is the left level, `a3` the
/// right level; the full-level channels take the explicit unity path.
pub fn sub_56815e_select_mono_mixer(left_level: u32, right_level: u32) -> MonoMixerSpec {
    let gain_left = (left_level as f64 * RETAIL_AUDIO_MIX_GAIN as f64) as f32;
    let gain_right = (right_level as f64 * RETAIL_AUDIO_MIX_GAIN as f64) as f32;
    let kind = if left_level != 0 {
        if right_level != 0 {
            if left_level == 127 {
                if right_level == 127 {
                    MonoMixKind::Unity
                } else {
                    MonoMixKind::LeftUnityRightGain
                }
            } else if right_level == 127 {
                MonoMixKind::LeftGainRightUnity
            } else {
                MonoMixKind::BothGains
            }
        } else {
            MonoMixKind::LeftGainOnly
        }
    } else if right_level != 0 {
        MonoMixKind::RightGainOnly
    } else {
        MonoMixKind::Silent
    };
    MonoMixerSpec {
        gain_left,
        gain_right,
        kind,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StereoMixKind {
    BothGains,
    Unity,
    LeftGainOnly,
    RightGainOnly,
    LeftGainRightUnity,
    LeftUnityRightGain,
    Silent,
}

impl StereoMixKind {
    /// Address of the retail mixer body selected by `sub_57B2DE`.
    pub const fn retail_entry(self) -> u32 {
        match self {
            Self::BothGains => 0x0057_B36E,
            Self::Unity => 0x0057_B400,
            Self::LeftGainOnly => 0x0057_B471,
            Self::RightGainOnly => 0x0057_B4ED,
            Self::LeftGainRightUnity => 0x0057_B56C,
            Self::LeftUnityRightGain => 0x0057_B5F3,
            Self::Silent => 0x0057_B67B,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StereoMixerSpec {
    pub gain_left: f32,
    pub gain_right: f32,
    pub kind: StereoMixKind,
}

/// `sub_57B2DE`: the stereo-source sibling of `sub_56815E`.  The branch order
/// and the 0/127 special cases are identical; only the entry points differ.
pub fn sub_57b2de_select_stereo_mixer(left_level: u32, right_level: u32) -> StereoMixerSpec {
    let gain_left = (left_level as f64 * RETAIL_AUDIO_MIX_GAIN as f64) as f32;
    let gain_right = (right_level as f64 * RETAIL_AUDIO_MIX_GAIN as f64) as f32;
    let kind = if left_level != 0 {
        if right_level != 0 {
            if left_level == 127 {
                if right_level == 127 {
                    StereoMixKind::Unity
                } else {
                    StereoMixKind::LeftUnityRightGain
                }
            } else if right_level == 127 {
                StereoMixKind::LeftGainRightUnity
            } else {
                StereoMixKind::BothGains
            }
        } else {
            StereoMixKind::LeftGainOnly
        }
    } else if right_level != 0 {
        StereoMixKind::RightGainOnly
    } else {
        StereoMixKind::Silent
    };
    StereoMixerSpec {
        gain_left,
        gain_right,
        kind,
    }
}

// The retail mixers keep the accumulator in x87 doubles and store each result
// as f32.  These helpers reproduce the addition/multiply order explicitly.
fn add_sample(current: f32, sample: f32) -> f32 {
    (current as f64 + sample as f64) as f32
}

fn add_scaled_sample(current: f32, sample: f32, gain: f32) -> f32 {
    (sample as f64 * gain as f64 + current as f64) as f32
}

/// `sub_5681EE`: mono input into both stereo channels, each channel scaled by
/// its own gain (`a1[0]` left, `a1[1]` right), accumulated into `output`.
pub fn sub_5681ee_mix_mono_gains(
    gains: [f32; 2],
    frames: usize,
    input: &[f32],
    output: &mut [f32],
) {
    for (frame, &sample) in input.iter().take(frames).enumerate() {
        let left = frame * 2;
        output[left] = add_scaled_sample(output[left], sample, gains[0]);
        output[left + 1] = add_scaled_sample(output[left + 1], sample, gains[1]);
    }
}

/// `sub_56827E`: add the mono input unscaled to both stereo channels.
pub fn sub_56827e_mix_mono_unity(frames: usize, input: &[f32], output: &mut [f32]) {
    for (frame, &sample) in input.iter().take(frames).enumerate() {
        let left = frame * 2;
        output[left] = add_sample(output[left], sample);
        output[left + 1] = add_sample(output[left + 1], sample);
    }
}

/// `sub_5682ED`: add the scaled mono input to the left output channel only.
pub fn sub_5682ed_mix_mono_left_gain(
    gains: [f32; 2],
    frames: usize,
    input: &[f32],
    output: &mut [f32],
) {
    for (frame, &sample) in input.iter().take(frames).enumerate() {
        let left = frame * 2;
        output[left] = add_scaled_sample(output[left], sample, gains[0]);
    }
}

/// `sub_568369`: add the scaled mono input to the right output channel only.
pub fn sub_568369_mix_mono_right_gain(
    gains: [f32; 2],
    frames: usize,
    input: &[f32],
    output: &mut [f32],
) {
    for (frame, &sample) in input.iter().take(frames).enumerate() {
        let right = frame * 2 + 1;
        output[right] = add_scaled_sample(output[right], sample, gains[1]);
    }
}

/// `sub_5683E6`: mono input to stereo, left scaled by `a1[0]`, right unity.
pub fn sub_5683e6_mix_mono_left_gain_right_unity(
    gains: [f32; 2],
    frames: usize,
    input: &[f32],
    output: &mut [f32],
) {
    for (frame, &sample) in input.iter().take(frames).enumerate() {
        let left = frame * 2;
        output[left] = add_scaled_sample(output[left], sample, gains[0]);
        output[left + 1] = add_sample(output[left + 1], sample);
    }
}

/// `sub_56846B`: mono input to stereo, left unity, right scaled by `a1[1]`.
pub fn sub_56846b_mix_mono_left_unity_right_gain(
    gains: [f32; 2],
    frames: usize,
    input: &[f32],
    output: &mut [f32],
) {
    for (frame, &sample) in input.iter().take(frames).enumerate() {
        let left = frame * 2;
        output[left] = add_sample(output[left], sample);
        output[left + 1] = add_scaled_sample(output[left + 1], sample, gains[1]);
    }
}

/// `sub_57B36E`: stereo input to stereo output, left and right scaled
/// independently by `a1[0]` and `a1[1]`.
pub fn sub_57b36e_mix_stereo_gains(
    gains: [f32; 2],
    frames: usize,
    input: &[f32],
    output: &mut [f32],
) {
    for frame in 0..frames {
        let left = frame * 2;
        output[left] = add_scaled_sample(output[left], input[left], gains[0]);
        output[left + 1] = add_scaled_sample(output[left + 1], input[left + 1], gains[1]);
    }
}

/// `sub_57B471`: scale only the left channel of the stereo input into the
/// left output; the right output is left untouched.
pub fn sub_57b471_scale_stereo_left(
    gains: [f32; 2],
    frames: usize,
    input: &[f32],
    output: &mut [f32],
) {
    for frame in 0..frames {
        let left = frame * 2;
        output[left] = add_scaled_sample(output[left], input[left], gains[0]);
    }
}

/// `sub_57B4ED`: scale only the right channel of the stereo input into the
/// right output; the left output is left untouched.
pub fn sub_57b4ed_scale_stereo_right(
    gains: [f32; 2],
    frames: usize,
    input: &[f32],
    output: &mut [f32],
) {
    for frame in 0..frames {
        let left = frame * 2;
        output[left + 1] = add_scaled_sample(output[left + 1], input[left + 1], gains[1]);
    }
}

/// `sub_57B56C`: left stereo channel scaled by `a1[0]`, right channel unity.
pub fn sub_57b56c_mix_stereo_left_gain_right_unity(
    gains: [f32; 2],
    frames: usize,
    input: &[f32],
    output: &mut [f32],
) {
    for frame in 0..frames {
        let left = frame * 2;
        output[left] = add_scaled_sample(output[left], input[left], gains[0]);
        output[left + 1] = add_sample(output[left + 1], input[left + 1]);
    }
}

/// `sub_57B5F3`: left stereo channel unity, right channel scaled by `a1[1]`.
pub fn sub_57b5f3_mix_stereo_left_unity_right_gain(
    gains: [f32; 2],
    frames: usize,
    input: &[f32],
    output: &mut [f32],
) {
    for frame in 0..frames {
        let left = frame * 2;
        output[left] = add_sample(output[left], input[left]);
        output[left + 1] = add_scaled_sample(output[left + 1], input[left + 1], gains[1]);
    }
}

// ---------------------------------------------------------------------------
// Table/string helpers
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsvScan5136d0 {
    pub first_line_fields: u32,
    pub line_count: u32,
    /// `Some(len)` when the retail function returns the advanced buffer
    /// pointer; `None` for the empty-input branch, which returns `a3` instead.
    pub buffer_end_offset: Option<usize>,
}

/// `sub_5136D0`: count comma-separated fields on the first record and count
/// LF bytes in the whole buffer (both counters start at 1; CR and LF end the
/// comma scan, only LF contributes to the second counter).
pub fn sub_5136d0_scan_csv(buffer: &[u8]) -> CsvScan5136d0 {
    if buffer.is_empty() {
        return CsvScan5136d0 {
            first_line_fields: 0,
            line_count: 0,
            buffer_end_offset: None,
        };
    }
    let mut fields = 1u32;
    for &byte in buffer {
        if byte == b'\n' || byte == b'\r' {
            break;
        }
        if byte == b',' {
            fields += 1;
        }
    }
    let mut lines = 1u32;
    for &byte in buffer {
        if byte == b'\n' {
            lines += 1;
        }
    }
    CsvScan5136d0 {
        first_line_fields: fields,
        line_count: lines,
        buffer_end_offset: Some(buffer.len()),
    }
}

/// `sub_56AD10`: virtual-key code to the sound/input table index.  Only the
/// seven explicit codes map to a non-zero index; 0x0F (15) maps to 126 while
/// 0x10 (16) maps to 120.
pub fn sub_56ad10_map_virtual_key(key: u32) -> i32 {
    match key {
        1 => 121,
        4 => 122,
        8 => 123,
        0x0F => 126,
        0x10 => 120,
        0x18 => 127,
        0x20 => 125,
        _ => 0,
    }
}

/// `sub_56BE80`: signed character class used by the track tokenizer.
pub fn sub_56be80_map_character(ch: u32) -> i32 {
    match ch {
        0x40 => 0,
        0x41 => 1,
        0x42 => 7,
        0x43 => 4,
        0x6D => 6,
        0x78 => 3,
        0x7A => 0,
        0x7B => 1,
        0x7D => 5,
        0x7E => 2,
        0x7F => 4,
        _ => -1,
    }
}

/// `sub_552230`: the byte classifier returns 1 for `0x01`, `'D'` (0x44),
/// `'V'` (0x56), ``'`'`` (0x60) and `'y'` (0x79), and 4 for every other byte.
pub fn sub_552230_classify_byte(byte: u8) -> u32 {
    match byte {
        0x01 | 0x44 | 0x56 | 0x60 | 0x79 => 1,
        _ => 4,
    }
}

/// `sub_56B580`: pack the low nibble of each input byte into an output byte
/// stream, even index into the low nibble, odd index into the high nibble.
/// The untouched half of the last output byte keeps its old contents.
pub fn sub_56b580_pack_nibbles(input: &[u8], output: &mut [u8], count: usize) -> usize {
    let mut written = 0usize;
    while written < count {
        let input_byte = input[written];
        let output_byte = output.get_mut(written >> 1);
        let Some(output_byte) = output_byte else {
            break;
        };
        if written & 1 == 0 {
            *output_byte = (*output_byte & 0xF0) | (input_byte & 0x0F);
        } else {
            *output_byte = (*output_byte & 0x0F) | ((input_byte & 0x0F) << 4);
        }
        written += 1;
    }
    written
}

/// `sub_56DB90`: for every set bit in the 8-bit mask (bit 7 first), write the
/// three bytes of the RGB value at offsets `3*i..3*i+2`.  Unset bit groups
/// are left untouched.  The return value is always the advanced byte count 24.
pub fn sub_56db90_expand_palette_mask(mask: u8, rgb: u32, output: &mut [u8; 24]) -> usize {
    for group in 0..8 {
        if (mask & (0x80 >> group)) != 0 {
            let offset = group * 3;
            output[offset] = (rgb >> 16) as u8;
            output[offset + 1] = (rgb >> 8) as u8;
            output[offset + 2] = rgb as u8;
        }
    }
    24
}

/// `sub_56DD30`: decode the header of a retail image container.  The second
/// byte must be 0xFB or 0x32, the first byte masked with 0xFE must be one of
/// 0x10, 0x18, 0x30, 0x32, 0x34, 0x46 or 0x4A, and the result is the 24-bit
/// big-endian word at bytes 2..4.  Invalid headers return `None` (retail 0).
pub fn sub_56dd30_parse_image_header(header: &[u8; 6]) -> Option<u32> {
    if header[1] != 0xFB && header[1] != 0x32 {
        return None;
    }
    let tag = header[0] & 0xFE;
    let known = matches!(tag, 0x10 | 0x18 | 0x30 | 0x32 | 0x34 | 0x46 | 0x4A);
    if !known {
        return None;
    }
    Some((u32::from(header[2]) << 16) | (u32::from(header[3]) << 8) | u32::from(header[4]))
}

// ---------------------------------------------------------------------------
// Screen-state tables
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenModeUpdate521830 {
    pub return_value: u32,
    /// `[dword_8574F4, dword_8574F8, dword_8574FC]` after the switch.
    pub values: [u32; 3],
}

/// `sub_521830`: resolution-mode switch.  `mode` is `dword_7C4BEC`; `split`
/// is `dword_82651C`; the input array is the old `[8574F4, 8574F8, 8574FC]`.
/// Mode 2 takes the same branch as mode 4 with `split == 1`; unknown modes
/// keep the old values unchanged.
pub fn sub_521830_apply_screen_mode(
    mode: u32,
    split: u32,
    current: [u32; 3],
) -> ScreenModeUpdate521830 {
    let [mut v0, mut v1, mut v2] = current;
    match mode {
        0 | 1 => v0 = 4,
        2 => {
            v1 = 16;
            v0 = 8;
        }
        3 => {
            v0 = 4;
            v1 = 4;
        }
        4 => match split {
            1 => {
                v2 = 2;
                v1 = 16;
                v0 = 8;
            }
            2 => {
                v0 = 32;
                v2 = 4;
                v1 = 32;
            }
            _ => {
                v0 = 16;
                v1 = 32;
                v2 = 16;
            }
        },
        _ => {}
    }
    ScreenModeUpdate521830 {
        return_value: mode,
        values: [v0, v1, v2],
    }
}

/// `sub_538420`: in override mode (`dword_729284 != 0`) state 0 maps to
/// (7, 1) and states 8..=11 map to (16, 16); other states leave both outputs
/// unchanged.  Without override, states above 8 become (0, 0) and the rest
/// read `(dword_8ADC04[20*state], dword_8ADC08[20*state])`; the caller supplies
/// those table rows as `lut`.  The state word itself is preserved.
pub fn sub_538420_map_screen_state(
    state: u32,
    override_active: bool,
    previous: (u32, u32),
    lut: &[(u32, u32)],
) -> (u32, (u32, u32)) {
    let mapped = if override_active {
        match state {
            0 => (7, 1),
            8..=11 => (16, 16),
            _ => previous,
        }
    } else if state > 8 {
        (0, 0)
    } else {
        lut.get(state as usize).copied().unwrap_or((0, 0))
    };
    (state, mapped)
}

/// `sub_51EDC0`: countdown state update and clamp.  `elapsed` is the retail
/// `dword_9E6D54 - dword_855474` delta; bit 0 of `flags` (0x8287C0) snaps the
/// running counter to 0 (non-negative) or -74 (negative), otherwise positive
/// elapsed time is subtracted.  The final value is clamped to -74..=74.
pub fn sub_51edc0_update_countdown(counter: i32, flags: u32, elapsed: i32) -> i32 {
    let mut value = counter;
    if value != 0 {
        if (flags & 1) != 0 {
            value = if value >= 0 { 0 } else { -74 };
        } else if elapsed > 0 {
            let next = value.wrapping_sub(elapsed);
            if value >= 0 {
                value = if next <= 0 { 0 } else { next };
            } else {
                value = next;
            }
        }
    }
    if value >= -74 {
        if value > 74 {
            74
        } else {
            value
        }
    } else {
        -74
    }
}

/// `sub_545470`: interval-tree walk.  Nodes are laid out as `tag:u16`,
/// `key:i32` at +4, left pointer at +16 and right pointer at +20; `sentinel`
/// is the node tagged 16979 (0x4253).  `prefer_right` selects the +20 child
/// (`a3 != 0`), otherwise the +16 child.  Returns the last non-sentinel node
/// visited, or `None` when the walk stops on the sentinel immediately.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntervalNode545470 {
    pub tag: u16,
    pub key: i32,
    pub left: Option<usize>,
    pub right: Option<usize>,
}

pub const INTERVAL_SENTINEL_TAG_545470: u16 = 16979;

pub fn sub_545470_lookup(
    nodes: &[IntervalNode545470],
    sentinel: usize,
    lookup: i32,
    prefer_right: bool,
) -> Option<usize> {
    let mut target = lookup.wrapping_sub(1);
    if target < 0 {
        target = 0;
    }
    let mut current = sentinel;
    let mut candidate = None;
    loop {
        let mut node = if prefer_right {
            nodes[current].right?
        } else {
            nodes[current].left?
        };
        while target >= nodes[node].key {
            node = if prefer_right {
                nodes[node].right?
            } else {
                nodes[node].left?
            };
        }
        if nodes[node].tag == INTERVAL_SENTINEL_TAG_545470 {
            break;
        }
        target = nodes[node].key;
        candidate = Some(node);
        current = node;
    }
    candidate
}

// ---------------------------------------------------------------------------
// Point translation and the 16-slot expiry table
// ---------------------------------------------------------------------------

/// `sub_5537D0`: add the delta from `center` to `new_center` to every point
/// record, then store `new_center`.  Each record is 32 bytes (8 floats) and
/// only x/y/z at offsets 0/4/8 are touched.  The returned value is the bit
/// pattern of `new_center[2]`, which retail returns in eax.
pub fn sub_5537d0_translate_points(
    points: &mut [[f32; 8]],
    center: &mut [f32; 3],
    new_center: [f32; 3],
) -> u32 {
    let delta = [
        new_center[0] - center[0],
        new_center[1] - center[1],
        new_center[2] - center[2],
    ];
    for point in points {
        point[0] += delta[0];
        point[1] += delta[1];
        point[2] += delta[2];
    }
    center[0] = new_center[0];
    center[1] = new_center[1];
    center[2] = new_center[2];
    new_center[2].to_bits()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slot54a6a0 {
    pub id: u32,
    pub value: u32,
    pub expires_at: u32,
    pub flag: u32,
}

/// `sub_54A6A0`: 16-entry id/value/expiry table.  Reuse the slot holding
/// `id`; otherwise skip `pending` zero slots and take the next zero slot.
/// Store `expires_at = clock + duration`, clear the flag and return `value`
/// on success; return 16 when no slot is available.
pub fn sub_54a6a0_store_slot(
    slots: &mut [Slot54a6a0; 16],
    pending: u32,
    clock: u32,
    id: u32,
    value: u32,
    duration: u32,
) -> u32 {
    let mut skip = pending;
    let mut target = None;
    for (index, slot) in slots.iter().enumerate() {
        if slot.id == id {
            target = Some(index);
        } else if slot.id == 0 && target.is_none() {
            if skip == 0 {
                target = Some(index);
            } else {
                skip -= 1;
            }
        }
    }
    if let Some(index) = target {
        slots[index] = Slot54a6a0 {
            id,
            value,
            expires_at: clock.wrapping_add(duration),
            flag: 0,
        };
        value
    } else {
        16
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatPrefix5616ac {
    /// Byte at offset +30 of the output structure.
    pub flags: u8,
    /// Whether the leading ``'0'`` flag was seen, i.e. byte +22 becomes 48.
    pub zero_marker: bool,
    /// Number of leading flag characters consumed.
    pub consumed: usize,
}

/// `sub_5616AC`: consume leading `-`, `#`, `+`, space and `0` format flags.
/// `-` sets bit 3; `#` sets bit 0; `+` sets bit 2 and clears bit 1; a space
/// sets bit 1 only when bit 2 is clear; `0` records the byte-48 marker.
pub fn sub_5616ac_parse_format_prefix(input: &[u8]) -> FormatPrefix5616ac {
    let mut flags = 0u8;
    let mut zero_marker = false;
    let mut consumed = 0usize;
    while let Some(&byte) = input.get(consumed) {
        match byte {
            b'-' => flags |= 8,
            b'#' => flags |= 1,
            b'+' => {
                flags |= 4;
                flags &= 0xFD;
            }
            b' ' => {
                if (flags & 4) == 0 {
                    flags |= 2;
                }
            }
            b'0' => zero_marker = true,
            _ => break,
        }
        consumed += 1;
    }
    FormatPrefix5616ac {
        flags,
        zero_marker,
        consumed,
    }
}

/// `sub_566670`: recompute the 8-bit volume stored at offset +45 of one
/// 100-byte voice block.  The first formula multiplies four 7-bit style
/// factors and divides by 2048383 (=127^3); an optional attenuation table
/// scales by a signed byte / 127, and an optional lookup table replaces the
/// result with `lookup[volume]`.
#[derive(Clone, Copy, Debug)]
pub struct VoiceGainInputs566670<'a> {
    pub field9_hi16: i32,
    pub byte44: i8,
    pub field7_hi16: i32,
    pub global_byte: i8,
    pub attenuation: Option<(&'a [i8], u8)>,
    pub lookup: Option<&'a [u8]>,
}

pub fn sub_566670_volume_byte(inputs: VoiceGainInputs566670<'_>) -> u8 {
    let product = inputs
        .field9_hi16
        .wrapping_mul(i32::from(inputs.byte44))
        .wrapping_mul(inputs.field7_hi16)
        .wrapping_mul(i32::from(inputs.global_byte));
    let mut volume = (product / 2_048_383) as u8;
    if let Some((table, index)) = inputs.attenuation {
        let factor = table.get(usize::from(index)).copied().unwrap_or(0);
        let scaled = (i32::from(volume as i8).wrapping_mul(i32::from(factor))) / 127;
        volume = scaled as u8;
    }
    if let Some(table) = inputs.lookup {
        volume = table.get(usize::from(volume)).copied().unwrap_or(0);
    }
    volume
}

// ---------------------------------------------------------------------------
// Signed fixed-width helpers (0x568740 / 0x5687E0)
// ---------------------------------------------------------------------------

/// Restoring 32-step 64-by-32 division used by `sub_5687E0`.  For the retail
/// callers the high word is below the divisor (quotient fits in 32 bits);
/// when it is not (or the divisor is zero), every step subtracts and the
/// quotient saturates to 0xFFFF_FFFF, matching the 32-step decompiled loop.
fn restoring_udiv32(dividend: u64, divisor: u32) -> u32 {
    let mut low = dividend as u32;
    let mut remainder = (dividend >> 32) as u32;
    let mut quotient = 0u32;
    for _ in 0..32 {
        quotient <<= 1;
        remainder = ((low >> 31).wrapping_add(remainder.wrapping_mul(2))) as u32;
        low = low.wrapping_mul(2);
        if remainder >= divisor {
            quotient += 1;
            remainder -= divisor;
        }
    }
    quotient
}

/// `sub_568740`: signed 32x32 -> 64-bit multiply.  The retail code records
/// the two signs separately (their xor is the result sign), multiplies the
/// magnitudes as an unsigned 64-bit product and negates it when needed.
pub fn sub_568740_mul_i32_to_i64(a: i32, b: i32) -> i64 {
    let magnitude = u64::from(a.unsigned_abs()) * u64::from(b.unsigned_abs());
    if (a < 0) ^ (b < 0) {
        magnitude.wrapping_neg() as i64
    } else {
        magnitude as i64
    }
}

/// `sub_5687E0`: signed 64-by-32 division returning the low 32 bits of the
/// quotient with the sign of `dividend * divisor`.
pub fn sub_5687e0_div_i64_by_i32(dividend: i64, divisor: i32) -> i32 {
    let quotient = restoring_udiv32(dividend.unsigned_abs(), divisor.unsigned_abs());
    if (dividend < 0) ^ (divisor < 0) {
        quotient.wrapping_neg() as i32
    } else {
        quotient as i32
    }
}

// ---------------------------------------------------------------------------
// Matrix/vector transform
// ---------------------------------------------------------------------------

/// `sub_54BC40`: for every input point, compute `point * m + offset` with
/// the decompiled x87 double accumulation order, store into `output` at
/// `stride_points * i`, and advance the point input by three floats.
pub fn sub_54bc40_transform_points(
    input: &[[f32; 3]],
    matrix: &[f32; 9],
    offset: [f32; 3],
    output: &mut [[f32; 3]],
    stride_points: usize,
) {
    for (index, point) in input.iter().enumerate() {
        let Some(dst) = output.get_mut(index * stride_points) else {
            break;
        };
        let x = (f64::from(point[0]) * f64::from(matrix[0])
            + f64::from(point[1]) * f64::from(matrix[3])
            + f64::from(point[2]) * f64::from(matrix[6])) as f32;
        let y = (f64::from(point[0]) * f64::from(matrix[1])
            + f64::from(point[1]) * f64::from(matrix[4])
            + f64::from(point[2]) * f64::from(matrix[7])) as f32;
        let z = (f64::from(point[0]) * f64::from(matrix[2])
            + f64::from(point[1]) * f64::from(matrix[5])
            + f64::from(point[2]) * f64::from(matrix[8])) as f32;
        dst[0] = (x as f64 + f64::from(offset[0])) as f32;
        dst[1] = (y as f64 + f64::from(offset[1])) as f32;
        dst[2] = (z as f64 + f64::from(offset[2])) as f32;
    }
}

// ---------------------------------------------------------------------------
// Audio decoder rate setters (0x57A414 .. 0x57BFE0)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateBand57a {
    Below64K,
    At64K,
    Above64K,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RateConfigUpdate57a {
    pub reset: bool,
    pub band: RateBand57a,
    pub cleared_tail_offset: usize,
    pub first_slot: usize,
    pub second_slot: usize,
    pub first_callback: u32,
    pub second_callback: u32,
}

fn configure_rate_57a(
    old_rate: u32,
    new_rate: u32,
    cleared_tail_offset: usize,
    slots: (usize, usize),
    callbacks: [[u32; 2]; 3],
) -> RateConfigUpdate57a {
    let mut reset = false;
    if old_rate >= 0x1_0000 || new_rate >= 0x1_0000 {
        if new_rate != old_rate && (old_rate <= 0x1_0000 || new_rate <= 0x1_0000) {
            reset = true;
        }
    }
    let band_index = if new_rate < 0x1_0000 {
        0
    } else if new_rate == 0x1_0000 {
        1
    } else {
        2
    };
    let band = match band_index {
        0 => RateBand57a::Below64K,
        1 => RateBand57a::At64K,
        _ => RateBand57a::Above64K,
    };
    RateConfigUpdate57a {
        reset,
        band,
        cleared_tail_offset,
        first_slot: slots.0,
        second_slot: slots.1,
        first_callback: callbacks[band_index][0],
        second_callback: callbacks[band_index][1],
    }
}

/// `sub_57A414`: select the 0x57A200/0x57A30C, 0x57A1F8/0x57A300 or
/// 0x57A1B0/0x57A22C callback pair for rates <, == or > 0x10000.  A band
/// crossing (including crossing 0x10000 exactly) sets `reset`, which clears
/// bytes at +14..+16 and dwords at +0 and +4.
pub fn sub_57a414_configure_rate(old_rate: u32, new_rate: u32) -> RateConfigUpdate57a {
    configure_rate_57a(
        old_rate,
        new_rate,
        14,
        (24, 28),
        [
            [0x0057_A200, 0x0057_A30C],
            [0x0057_A1F8, 0x0057_A300],
            [0x0057_A1B0, 0x0057_A22C],
        ],
    )
}

/// `sub_57A808`: same band/reset rule with callbacks at 0x57A550/0x57A6B0,
/// 0x57A548/0x57A6A4 and 0x57A500/0x57A57C; reset clears +16..+18.
pub fn sub_57a808_configure_rate(old_rate: u32, new_rate: u32) -> RateConfigUpdate57a {
    configure_rate_57a(
        old_rate,
        new_rate,
        16,
        (24, 28),
        [
            [0x0057_A550, 0x0057_A6B0],
            [0x0057_A548, 0x0057_A6A4],
            [0x0057_A500, 0x0057_A57C],
        ],
    )
}

/// `sub_57AB7C`: callbacks 0x57A940/0x57AA64, 0x57A938/0x57AA58 and
/// 0x57A8F0/0x57A96C; reset clears +16..+18.
pub fn sub_57ab7c_configure_rate(old_rate: u32, new_rate: u32) -> RateConfigUpdate57a {
    configure_rate_57a(
        old_rate,
        new_rate,
        16,
        (24, 28),
        [
            [0x0057_A940, 0x0057_AA64],
            [0x0057_A938, 0x0057_AA58],
            [0x0057_A8F0, 0x0057_A96C],
        ],
    )
}

/// `sub_57BC1C`: callbacks 0x57B9A0/0x57BAE0, 0x57B998/0x57BAD4 and
/// 0x57B950/0x57B9CC; reset clears +28..+30.
pub fn sub_57bc1c_configure_rate(old_rate: u32, new_rate: u32) -> RateConfigUpdate57a {
    configure_rate_57a(
        old_rate,
        new_rate,
        28,
        (36, 40),
        [
            [0x0057_B9A0, 0x0057_BAE0],
            [0x0057_B998, 0x0057_BAD4],
            [0x0057_B950, 0x0057_B9CC],
        ],
    )
}

/// `sub_57BFE0`: callbacks 0x57BDD0/0x57BEDC, 0x57BDC8/0x57BED0 and
/// 0x57BD80/0x57BDFC; reset clears +20..+22.
pub fn sub_57bfe0_configure_rate(old_rate: u32, new_rate: u32) -> RateConfigUpdate57a {
    configure_rate_57a(
        old_rate,
        new_rate,
        20,
        (28, 32),
        [
            [0x0057_BDD0, 0x0057_BEDC],
            [0x0057_BDC8, 0x0057_BED0],
            [0x0057_BD80, 0x0057_BDFC],
        ],
    )
}

/// `sub_523900`: ten floats at `flt_86FA8C..flt_86FAB0` and the returned
/// value `flt_86FAA8`.  pairfinal has `dword_8287C8 == 1` and exactly the
/// first (4,6,0,0,0,0,0,10,6,6) row.  The return words are 0x41200000 for
/// 10.0 or 0x40B00000 for 5.5.
pub fn sub_523900_scale_constants(enhanced: bool) -> ([f32; 10], u32) {
    if enhanced {
        (
            [4.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0, 6.0, 6.0],
            0x4120_0000,
        )
    } else {
        (
            [4.0, 5.5, 10.0, 9.0, 12.0, 0.0, 3.0, 5.5, 9.5, 12.0],
            0x40B0_0000,
        )
    }
}

// ---------------------------------------------------------------------------
// Text/timing helpers
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineRead5031f0 {
    pub cursor: usize,
    pub text: Vec<u8>,
    pub incremented_counter: bool,
}

/// `sub_5031F0`: starting at `start`, skip NUL/CR/LF bytes, copy the next
/// line with ASCII spaces removed and letters lower-cased, then return the
/// cursor at the delimiter or limit.  The increment of `dword_828620` is
/// reported as `incremented_counter`; `a4` is the byte limit.
pub fn sub_5031f0_read_line(buffer: &[u8], start: usize, limit: usize) -> LineRead5031f0 {
    let limit = limit.min(buffer.len());
    let mut cursor = start;
    let mut text = Vec::new();
    let mut incremented_counter = false;
    if limit > 0 && limit - 1 >= start {
        let mut byte = buffer[cursor];
        loop {
            if byte != 0 && byte != 13 && byte != 10 {
                break;
            }
            if limit - 1 <= cursor {
                break;
            }
            cursor += 1;
            byte = buffer[cursor];
        }
        while byte != 13 && byte != 10 && limit - 1 > cursor {
            if byte != b' ' {
                text.push(byte.to_ascii_lowercase());
            }
            cursor += 1;
            byte = buffer[cursor];
        }
        incremented_counter = true;
    }
    LineRead5031f0 {
        cursor,
        text,
        incremented_counter,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FloatListParse503040 {
    pub values: Vec<f32>,
    pub parse_error: bool,
    pub completed: bool,
}

impl FloatListParse503040 {
    /// The retail return value: 0 only when `limit` floats were filled,
    /// otherwise 1 (short input or parse failure).
    pub fn return_code(&self) -> u32 {
        if self.completed {
            0
        } else {
            1
        }
    }
}

/// `sub_503040`: copy the input into the stack scratch buffer, tokenise it
/// with the pairfinal string at 0x59BE77/0x59BE80 (bytes `2C 20 09 0A 0D`),
/// and parse up to `limit` tokens with sscanf `%f`.  A count of 0 returns 0
/// immediately; filling all `limit` slots returns 0, otherwise 1.
pub fn sub_503040_parse_f32_list(input: &str, limit: usize) -> FloatListParse503040 {
    let mut values = Vec::new();
    let mut parse_error = false;
    if limit != 0 {
        for token in input
            .split(|c: char| matches!(c, ',' | ' ' | '\t' | '\n' | '\r'))
            .filter(|token| !token.is_empty())
        {
            if values.len() == limit {
                break;
            }
            match token.parse::<f32>() {
                Ok(value) => values.push(value),
                Err(_) => {
                    parse_error = true;
                    break;
                }
            }
        }
    }
    let completed = !parse_error && values.len() == limit;
    FloatListParse503040 {
        values,
        parse_error,
        completed,
    }
}

/// One 16-byte tap slot; `sub_519240` only writes the last two dwords.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TapSlot519240 {
    pub first: u32,
    pub second: u32,
}

pub const TAP_TABLE_HEADER_BYTES_519240: usize = 24;
pub const TAP_SLOT_BYTES_519240: usize = 16;
pub const TAP_SLOT_READY_519240: u32 = 32766;

/// `sub_519240`: allocate `16 * count + 24` bytes, store count and zero in
/// the header, then fill each 16-byte slot's words at +8/+12 with 32766/0.
pub fn sub_519240_init_tap_table(count: usize) -> Vec<TapSlot519240> {
    vec![
        TapSlot519240 {
            first: TAP_SLOT_READY_519240,
            second: 0,
        };
        count
    ]
}

/// `sub_52DAA0`: resolve tap `index` (one-based) against the stream table.
/// Valid indices return `base + 16 * index - 16`; invalid indices or an
/// unresolved stream return 0.
pub fn sub_52daa0_tap_handle(valid_stream: bool, count: u32, base: u32, index: u32) -> Option<u32> {
    if !valid_stream || index == 0 || index > count {
        None
    } else {
        Some(base.wrapping_add(index.wrapping_mul(16)).wrapping_sub(16))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StreamTimingFields {
    pub marker: u16,
    pub field23: u16,
    pub field24: u16,
    pub field25: u16,
}

/// `sub_55F360`: fill zero timing fields with rate/16, rate/4, rate/4 and set
/// marker 6.  The retail tail call at 0x00557390 is not modelled (partial).
pub fn sub_55f360_fill_timing_defaults(
    mut fields: StreamTimingFields,
    rate: u32,
) -> StreamTimingFields {
    if fields.field23 == 0 {
        fields.field23 = (rate / 16) as u16;
    }
    if fields.field24 == 0 {
        fields.field24 = (rate / 4) as u16;
    }
    if fields.field25 == 0 {
        fields.field25 = (rate / 4) as u16;
    }
    fields.marker = 6;
    fields
}

/// `sub_55F580`: fill zero timing fields with rate/16, rate/10, rate/10 and
/// set marker 3.  The retail tail call at 0x00557390 is not modelled (partial).
pub fn sub_55f580_fill_timing_defaults(
    mut fields: StreamTimingFields,
    rate: u32,
) -> StreamTimingFields {
    if fields.field23 == 0 {
        fields.field23 = (rate / 16) as u16;
    }
    if fields.field24 == 0 {
        fields.field24 = (rate / 10) as u16;
    }
    if fields.field25 == 0 {
        fields.field25 = (rate / 10) as u16;
    }
    fields.marker = 3;
    fields
}

/// `sub_5720D0`: fill zero timing fields with rate/30, rate/15, rate/15 and
/// set marker 0.  The retail tail call at 0x00557390 is not modelled (partial).
pub fn sub_5720d0_fill_timing_defaults(
    mut fields: StreamTimingFields,
    rate: u32,
) -> StreamTimingFields {
    if fields.field23 == 0 {
        fields.field23 = (rate / 30) as u16;
    }
    if fields.field24 == 0 {
        fields.field24 = (rate / 15) as u16;
    }
    if fields.field25 == 0 {
        fields.field25 = (rate / 15) as u16;
    }
    fields.marker = 0;
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_mixers_pin_pairfinal_gain_bits_and_all_selector_branches() {
        assert_eq!(RETAIL_AUDIO_MIX_GAIN.to_bits(), 0x3c01_0203);
        let full = sub_56815e_select_mono_mixer(127, 127);
        assert_eq!(full.kind, MonoMixKind::Unity);
        assert_eq!(full.gain_left.to_bits(), 0x3f7f_fffe);
        assert_eq!(full.gain_right.to_bits(), 0x3f7f_fffe);
        assert_eq!(full.kind.retail_entry(), 0x0056_827E);

        let cases = [
            (127, 127, MonoMixKind::Unity),
            (127, 64, MonoMixKind::LeftUnityRightGain),
            (64, 127, MonoMixKind::LeftGainRightUnity),
            (64, 64, MonoMixKind::BothGains),
            (64, 0, MonoMixKind::LeftGainOnly),
            (0, 64, MonoMixKind::RightGainOnly),
            (0, 0, MonoMixKind::Silent),
        ];
        for (left, right, kind) in cases {
            let spec = sub_56815e_select_mono_mixer(left, right);
            assert_eq!(spec.kind, kind);
            assert_eq!(
                spec.gain_left,
                (left as f64 * 0.007874_014_787_375_927) as f32
            );
            assert_eq!(
                spec.gain_right,
                (right as f64 * 0.007874_014_787_375_927) as f32
            );
        }
        assert_eq!(
            sub_56815e_select_mono_mixer(1, 1).gain_left.to_bits(),
            0x3c01_0203
        );
        assert_eq!(
            sub_56815e_select_mono_mixer(64, 64).gain_left.to_bits(),
            0x3f01_0203
        );
        assert_eq!(sub_56815e_select_mono_mixer(0, 1).gain_left.to_bits(), 0);

        let stereo_cases = [
            (127, 127, StereoMixKind::Unity),
            (127, 64, StereoMixKind::LeftUnityRightGain),
            (64, 127, StereoMixKind::LeftGainRightUnity),
            (64, 64, StereoMixKind::BothGains),
            (64, 0, StereoMixKind::LeftGainOnly),
            (0, 64, StereoMixKind::RightGainOnly),
            (0, 0, StereoMixKind::Silent),
        ];
        for (left, right, kind) in stereo_cases {
            let spec = sub_57b2de_select_stereo_mixer(left, right);
            assert_eq!(spec.kind, kind);
            assert_eq!(spec.kind.retail_entry(), kind.retail_entry());
            assert_eq!(
                spec.gain_left,
                (left as f64 * 0.007874_014_787_375_927) as f32
            );
            assert_eq!(
                spec.gain_right,
                (right as f64 * 0.007874_014_787_375_927) as f32
            );
        }
        assert_eq!(
            sub_57b2de_select_stereo_mixer(127, 0).gain_left.to_bits(),
            0x3f7f_fffe
        );
        assert_eq!(
            sub_57b2de_select_stereo_mixer(127, 127).kind.retail_entry(),
            0x0057_B400
        );
        assert_eq!(
            sub_56815e_select_mono_mixer(0, 0).kind.retail_entry(),
            0x0056_84F1
        );
        assert_eq!(
            sub_57b2de_select_stereo_mixer(0, 0).kind.retail_entry(),
            0x0057_B67B
        );
    }

    #[test]
    fn mono_mixers_match_decompiled_channel_gain_formulas() {
        let gains = [0.5f32, 0.25];
        let input = [1.0f32, 2.0, 3.0, 4.0];
        let initial = [10.0f32, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];

        let mut out = initial;
        sub_5681ee_mix_mono_gains(gains, 4, &input, &mut out);
        assert_eq!(out, [10.5, 20.25, 31.0, 40.5, 51.5, 60.75, 72.0, 81.0]);

        let mut out = initial;
        sub_56827e_mix_mono_unity(4, &input, &mut out);
        assert_eq!(out, [11.0, 21.0, 32.0, 42.0, 53.0, 63.0, 74.0, 84.0]);

        let mut out = initial;
        sub_5682ed_mix_mono_left_gain(gains, 4, &input, &mut out);
        assert_eq!(out, [10.5, 20.0, 31.0, 40.0, 51.5, 60.0, 72.0, 80.0]);

        let mut out = initial;
        sub_568369_mix_mono_right_gain(gains, 4, &input, &mut out);
        assert_eq!(out, [10.0, 20.25, 30.0, 40.5, 50.0, 60.75, 70.0, 81.0]);

        let mut out = initial;
        sub_5683e6_mix_mono_left_gain_right_unity(gains, 4, &input, &mut out);
        assert_eq!(out, [10.5, 21.0, 31.0, 42.0, 51.5, 63.0, 72.0, 84.0]);

        let mut out = initial;
        sub_56846b_mix_mono_left_unity_right_gain(gains, 4, &input, &mut out);
        assert_eq!(out, [11.0, 20.25, 32.0, 40.5, 53.0, 60.75, 74.0, 81.0]);

        // Odd frame count exercises the tail path of the decompiled unrolled
        // loops (the retail loop processes two frames per iteration).
        let mut out = initial;
        sub_5681ee_mix_mono_gains(gains, 3, &input, &mut out);
        assert_eq!(out, [10.5, 20.25, 31.0, 40.5, 51.5, 60.75, 70.0, 80.0]);
    }

    #[test]
    fn stereo_mixers_match_decompiled_channel_gain_formulas() {
        let gains = [0.5f32, 0.25];
        let input = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let initial = [10.0f32, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];

        let mut out = initial;
        sub_57b36e_mix_stereo_gains(gains, 4, &input, &mut out);
        assert_eq!(out, [10.5, 20.5, 31.5, 41.0, 52.5, 61.5, 73.5, 82.0]);

        let mut out = initial;
        sub_57b471_scale_stereo_left(gains, 4, &input, &mut out);
        assert_eq!(out, [10.5, 20.0, 31.5, 40.0, 52.5, 60.0, 73.5, 80.0]);

        let mut out = initial;
        sub_57b4ed_scale_stereo_right(gains, 4, &input, &mut out);
        assert_eq!(out, [10.0, 20.5, 30.0, 41.0, 50.0, 61.5, 70.0, 82.0]);

        let mut out = initial;
        sub_57b56c_mix_stereo_left_gain_right_unity(gains, 4, &input, &mut out);
        assert_eq!(out, [10.5, 22.0, 31.5, 44.0, 52.5, 66.0, 73.5, 88.0]);

        let mut out = initial;
        sub_57b5f3_mix_stereo_left_unity_right_gain(gains, 4, &input, &mut out);
        assert_eq!(out, [11.0, 20.5, 33.0, 41.0, 55.0, 61.5, 77.0, 82.0]);

        let mut out = initial;
        sub_57b5f3_mix_stereo_left_unity_right_gain(gains, 3, &input, &mut out);
        assert_eq!(out, [11.0, 20.5, 33.0, 41.0, 55.0, 61.5, 70.0, 80.0]);
    }

    #[test]
    fn csv_scan_counts_first_line_fields_and_total_lf_newlines() {
        let scan = sub_5136d0_scan_csv(b"a,b,c\r\n1,2\n3,4,5");
        assert_eq!(scan.first_line_fields, 3);
        assert_eq!(scan.line_count, 3);
        assert_eq!(scan.buffer_end_offset, Some(16));

        let scan = sub_5136d0_scan_csv(b",");
        assert_eq!(scan.first_line_fields, 2);
        assert_eq!(scan.line_count, 1);
        assert_eq!(scan.buffer_end_offset, Some(1));

        let scan = sub_5136d0_scan_csv(b"a,b\nc,d");
        assert_eq!(scan.first_line_fields, 2);
        assert_eq!(scan.line_count, 2);

        let scan = sub_5136d0_scan_csv(b"");
        assert_eq!(scan.first_line_fields, 0);
        assert_eq!(scan.line_count, 0);
        assert_eq!(scan.buffer_end_offset, None);
    }

    #[test]
    fn keycode_and_character_tables_pin_all_nonzero_branches() {
        let keys = [
            (1, 121),
            (4, 122),
            (8, 123),
            (0x0F, 126),
            (0x10, 120),
            (0x18, 127),
            (0x20, 125),
        ];
        for key in 0..=0x40u32 {
            let expected = keys
                .iter()
                .find_map(|&(code, value)| (code == key).then_some(value))
                .unwrap_or(0);
            assert_eq!(sub_56ad10_map_virtual_key(key), expected, "key {key:#x}");
        }
        assert_eq!(sub_56ad10_map_virtual_key(2), 0);
        assert_eq!(sub_56ad10_map_virtual_key(127), 0);

        let chars = [
            (0x40, 0),
            (0x41, 1),
            (0x42, 7),
            (0x43, 4),
            (0x6D, 6),
            (0x78, 3),
            (0x7A, 0),
            (0x7B, 1),
            (0x7D, 5),
            (0x7E, 2),
            (0x7F, 4),
        ];
        for ch in 0..=0xFFu32 {
            let expected = chars
                .iter()
                .find_map(|&(code, value)| (code == ch).then_some(value))
                .unwrap_or(-1);
            assert_eq!(sub_56be80_map_character(ch), expected, "char {ch:#x}");
        }

        let ones: Vec<u8> = (0..=255u8)
            .filter(|&byte| sub_552230_classify_byte(byte) == 1)
            .collect();
        assert_eq!(ones, vec![0x01, 0x44, 0x56, 0x60, 0x79]);
        assert_eq!(sub_552230_classify_byte(0x50), 4);
        assert_eq!(sub_552230_classify_byte(0x7A), 4);
    }

    #[test]
    fn nibble_pack_preserves_untouched_halves_and_returns_count() {
        let mut out = [0xFFu8, 0xFF];
        assert_eq!(sub_56b580_pack_nibbles(&[0xAB, 0xCD, 0xEF], &mut out, 3), 3);
        assert_eq!(out, [0xDB, 0xFF]);

        let mut out = [0xFFu8, 0xFF];
        assert_eq!(
            sub_56b580_pack_nibbles(&[0xAB, 0xCD, 0xEF, 0x12], &mut out, 4),
            4
        );
        assert_eq!(out, [0xDB, 0x2F]);

        let mut out = [0xA0u8];
        assert_eq!(sub_56b580_pack_nibbles(&[0x0B], &mut out, 1), 1);
        assert_eq!(out, [0xAB]);
        assert_eq!(sub_56b580_pack_nibbles(&[], &mut out, 0), 0);
    }

    #[test]
    fn palette_mask_expands_bits_from_bit7_to_bit0() {
        let mut out = [0xEEu8; 24];
        assert_eq!(
            sub_56db90_expand_palette_mask(0b1010_0001, 0x123456, &mut out),
            24
        );
        assert_eq!(&out[0..3], &[0x12, 0x34, 0x56]);
        assert_eq!(&out[3..6], &[0xEE; 3]);
        assert_eq!(&out[6..9], &[0x12, 0x34, 0x56]);
        assert_eq!(&out[9..21], &[0xEE; 12]);
        assert_eq!(&out[21..24], &[0x12, 0x34, 0x56]);

        let mut out = [0u8; 24];
        assert_eq!(sub_56db90_expand_palette_mask(0, 0xAABBCC, &mut out), 24);
        assert_eq!(out, [0u8; 24]);
    }

    #[test]
    fn image_header_accepts_only_the_decompiled_format_tags() {
        let accepted_tags = [0x10u8, 0x18, 0x30, 0x32, 0x34, 0x46, 0x4A];
        for first in 0..=255u8 {
            for second in [0xFBu8, 0x32, 0xFA, 0] {
                let header = [first, second, 0x12, 0x34, 0x56, 0xAB];
                let expected =
                    if matches!(second, 0xFB | 0x32) && accepted_tags.contains(&(first & 0xFE)) {
                        Some(0x123456)
                    } else {
                        None
                    };
                assert_eq!(
                    sub_56dd30_parse_image_header(&header),
                    expected,
                    "first {first:#x} second {second:#x}"
                );
            }
        }
        assert_eq!(
            sub_56dd30_parse_image_header(&[0x11, 0xFB, 0, 0, 1, 0]),
            Some(1)
        );
    }

    #[test]
    fn screen_mode_updates_reproduce_pairfinal_dimensions_and_switch_table() {
        // pairfinal: dword_7C4BEC=0, dword_82651C=0, [8574F4..FC]=[4,0,0].
        let update = sub_521830_apply_screen_mode(0, 0, [4, 0, 0]);
        assert_eq!(update.return_value, 0);
        assert_eq!(update.values, [4, 0, 0]);
        assert_eq!(
            sub_521830_apply_screen_mode(1, 0, [10, 20, 30]).values,
            [4, 20, 30]
        );
        assert_eq!(
            sub_521830_apply_screen_mode(2, 0, [10, 20, 30]).values,
            [8, 16, 30]
        );
        assert_eq!(
            sub_521830_apply_screen_mode(3, 0, [10, 20, 30]).values,
            [4, 4, 30]
        );
        assert_eq!(
            sub_521830_apply_screen_mode(4, 1, [10, 20, 30]).values,
            [8, 16, 2]
        );
        assert_eq!(
            sub_521830_apply_screen_mode(4, 2, [10, 20, 30]).values,
            [32, 32, 4]
        );
        assert_eq!(
            sub_521830_apply_screen_mode(4, 0, [10, 20, 30]).values,
            [16, 32, 16]
        );
        assert_eq!(
            sub_521830_apply_screen_mode(5, 1, [10, 20, 30]).values,
            [10, 20, 30]
        );

        // pairfinal: dword_729284=1 and dword_8ADBF4=1, so the override is
        // active and state 1 falls through without changing either output.
        assert_eq!(
            sub_538420_map_screen_state(1, true, (33, 44), &[]),
            (1, (33, 44))
        );
        assert_eq!(
            sub_538420_map_screen_state(0, true, (33, 44), &[]),
            (0, (7, 1))
        );
        for state in 8..=11 {
            assert_eq!(
                sub_538420_map_screen_state(state, true, (33, 44), &[]),
                (state, (16, 16))
            );
        }
        assert_eq!(
            sub_538420_map_screen_state(9, false, (0, 0), &[(0, 0); 9]),
            (9, (0, 0))
        );
        let lut = [
            (0, 1),
            (2, 3),
            (4, 5),
            (6, 7),
            (8, 9),
            (10, 11),
            (12, 13),
            (14, 15),
            (16, 17),
        ];
        assert_eq!(
            sub_538420_map_screen_state(3, false, (0, 0), &lut),
            (3, (6, 7))
        );
    }

    #[test]
    fn countdown_update_matches_pairfinal_zero_and_clamp_thresholds() {
        // pairfinal: counter=0, flags=0x8, now=0xFE2, last=0.
        assert_eq!(sub_51edc0_update_countdown(0, 0x8, 0xFE2), 0);
        assert_eq!(sub_51edc0_update_countdown(100, 0, 30), 70);
        assert_eq!(sub_51edc0_update_countdown(100, 0, 100), 0);
        assert_eq!(sub_51edc0_update_countdown(100, 0, 101), 0);
        assert_eq!(sub_51edc0_update_countdown(100, 0, 0), 74);
        assert_eq!(sub_51edc0_update_countdown(100, 0, -5), 74);
        assert_eq!(sub_51edc0_update_countdown(-10, 0, 5), -15);
        assert_eq!(sub_51edc0_update_countdown(-70, 0, 5), -74);
        assert_eq!(sub_51edc0_update_countdown(50, 1, 30), 0);
        assert_eq!(sub_51edc0_update_countdown(-10, 1, 30), -74);
        assert_eq!(sub_51edc0_update_countdown(-75, 0, 0), -74);
        assert_eq!(sub_51edc0_update_countdown(0, 1, 30), 0);
    }

    #[test]
    fn interval_lookup_follows_the_tagged_child_chain_on_both_sides() {
        // Node 0 is the 16979-tagged sentinel; its left chain is 10, 20, 30
        // and its right chain is 5, 15.  The sentinel key stops the inner
        // `target >= node.key` loop in the decompiled code.
        let nodes = [
            IntervalNode545470 {
                tag: INTERVAL_SENTINEL_TAG_545470,
                key: i32::MAX,
                left: Some(1),
                right: Some(4),
            },
            IntervalNode545470 {
                tag: 0,
                key: 10,
                left: Some(2),
                right: Some(0),
            },
            IntervalNode545470 {
                tag: 0,
                key: 20,
                left: Some(3),
                right: Some(0),
            },
            IntervalNode545470 {
                tag: 0,
                key: 30,
                left: Some(0),
                right: Some(0),
            },
            IntervalNode545470 {
                tag: 0,
                key: 5,
                left: Some(0),
                right: Some(5),
            },
            IntervalNode545470 {
                tag: 0,
                key: 15,
                left: Some(0),
                right: Some(0),
            },
        ];
        assert_eq!(sub_545470_lookup(&nodes, 0, 8, false), Some(3));
        assert_eq!(sub_545470_lookup(&nodes, 0, 20, false), Some(3));
        assert_eq!(sub_545470_lookup(&nodes, 0, 0, true), Some(5));
        assert_eq!(sub_545470_lookup(&nodes, 0, 8, true), Some(5));
        assert_eq!(sub_545470_lookup(&nodes, 0, 0, false), Some(3));

        let sentinel_only = [IntervalNode545470 {
            tag: INTERVAL_SENTINEL_TAG_545470,
            key: i32::MAX,
            left: Some(0),
            right: Some(0),
        }];
        assert_eq!(sub_545470_lookup(&sentinel_only, 0, 0, false), None);
        assert_eq!(sub_545470_lookup(&sentinel_only, 0, 0, true), None);
    }

    #[test]
    fn translation_updates_xyz_in_32_byte_records_and_returns_new_z_bits() {
        let mut center = [1.0f32, 2.0, 3.0];
        let mut records = [
            [10.0f32, 20.0, 30.0, 99.0, 1.0, 2.0, 3.0, 4.0],
            [0.0f32, 0.0, 0.0, -1.0, 5.0, 6.0, 7.0, 8.0],
        ];
        let new_center = [4.0f32, 6.0, 8.0];
        let bits = sub_5537d0_translate_points(&mut records, &mut center, new_center);
        assert_eq!(center, new_center);
        assert_eq!(&records[0][..4], &[13.0, 24.0, 35.0, 99.0]);
        assert_eq!(&records[0][4..], &[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(&records[1][..4], &[3.0, 4.0, 5.0, -1.0]);
        assert_eq!(&records[1][4..], &[5.0, 6.0, 7.0, 8.0]);
        assert_eq!(bits, 8.0f32.to_bits());
    }

    #[test]
    fn slot_table_reuses_ids_skips_pending_zero_slots_and_reports_full() {
        // pairfinal: dword_5C3AB4=0, dword_9E6D50=4067.
        let mut slots = [Slot54a6a0::default(); 16];
        assert_eq!(sub_54a6a0_store_slot(&mut slots, 0, 4067, 7, 42, 100), 42);
        assert_eq!(
            slots[0],
            Slot54a6a0 {
                id: 7,
                value: 42,
                expires_at: 4167,
                flag: 0,
            }
        );
        assert_eq!(sub_54a6a0_store_slot(&mut slots, 1, 4067, 7, 43, 200), 43);
        assert_eq!(slots[0].value, 43);
        assert_eq!(slots[0].expires_at, 4267);
        assert_eq!(sub_54a6a0_store_slot(&mut slots, 1, 10, 9, 55, 5), 55);
        assert_eq!(slots[1].id, 0);
        assert_eq!(slots[2].id, 9);
        assert_eq!(slots[2].expires_at, 15);

        let mut full = [Slot54a6a0::default(); 16];
        for slot in &mut full {
            slot.id = 1;
        }
        assert_eq!(sub_54a6a0_store_slot(&mut full, 0, 0, 2, 3, 4), 16);
        assert_eq!(full[0].id, 1);
    }

    #[test]
    fn format_prefix_parser_reproduces_bit_flags_and_consumed_prefix() {
        let parsed = sub_5616ac_parse_format_prefix(b"-#+ 0ABC");
        assert_eq!(parsed.flags, 13);
        assert!(parsed.zero_marker);
        assert_eq!(parsed.consumed, 5);

        let parsed = sub_5616ac_parse_format_prefix(b"- 5");
        assert_eq!(parsed.flags, 10);
        assert!(!parsed.zero_marker);
        assert_eq!(parsed.consumed, 2);

        let parsed = sub_5616ac_parse_format_prefix(b"+ - ");
        assert_eq!(parsed.flags, 12);
        assert!(!parsed.zero_marker);
        assert_eq!(parsed.consumed, 4);

        let parsed = sub_5616ac_parse_format_prefix(b"x0");
        assert_eq!(parsed.flags, 0);
        assert!(!parsed.zero_marker);
        assert_eq!(parsed.consumed, 0);

        let parsed = sub_5616ac_parse_format_prefix(b"  0z");
        assert_eq!(parsed.flags, 2);
        assert!(parsed.zero_marker);
        assert_eq!(parsed.consumed, 3);
    }

    #[test]
    fn volume_byte_uses_127_cubed_normalizer_attenuation_and_lookup() {
        let base = VoiceGainInputs566670 {
            field9_hi16: 64,
            byte44: 32,
            field7_hi16: 64,
            global_byte: 127,
            attenuation: None,
            lookup: None,
        };
        assert_eq!(sub_566670_volume_byte(base), 8);
        assert_eq!(
            sub_566670_volume_byte(VoiceGainInputs566670 {
                field9_hi16: 127,
                byte44: 127,
                field7_hi16: 127,
                ..base
            }),
            127
        );
        assert_eq!(2_048_383, 127 * 127 * 127);

        let table = [0i8, 127, 64];
        let lookup = [0u8; 50].into_iter().chain([222u8]).collect::<Vec<_>>();
        let attenuated = VoiceGainInputs566670 {
            field9_hi16: 127,
            byte44: 100,
            field7_hi16: 127,
            global_byte: 127,
            attenuation: Some((&table, 2)),
            lookup: Some(&lookup),
        };
        assert_eq!(sub_566670_volume_byte(attenuated), 222);
        assert_eq!(
            sub_566670_volume_byte(VoiceGainInputs566670 {
                lookup: None,
                ..attenuated
            }),
            50
        );
    }

    #[test]
    fn signed_fixed_width_helpers_match_wide_arithmetic() {
        for (dividend, divisor) in [
            (0u64, 1u32),
            (10_000_000_000, 3),
            (2u64 << 32, 3),
            (0xFFFF_FFFF, 1),
            (0x0000_0000_FFFF_FFFF, 0xFFFF_FFFF),
            (0x1234_5678_9ABC_DEF0, 0x2000_0000),
        ] {
            let expected = (dividend / u64::from(divisor)) as u32;
            assert_eq!(restoring_udiv32(dividend, divisor), expected);
        }
        // When the quotient does not fit in 32 bits the 32-step loop takes
        // the subtract branch every time and returns 0xFFFF_FFFF.
        assert_eq!(restoring_udiv32(u64::MAX, 1), u32::MAX);
        assert_eq!(restoring_udiv32(u64::MAX, 2), u32::MAX);
        assert_eq!(restoring_udiv32(1u64 << 32, 1), u32::MAX);
        assert_eq!(restoring_udiv32(1, 0), u32::MAX);

        for (a, b) in [
            (7i32, 6i32),
            (-7, 6),
            (7, -6),
            (-7, -6),
            (0, -9),
            (i32::MIN, 2),
        ] {
            assert_eq!(sub_568740_mul_i32_to_i64(a, b), i64::from(a) * i64::from(b));
        }
        assert_eq!(sub_568740_mul_i32_to_i64(-7, 6), -42);
        assert_eq!(sub_568740_mul_i32_to_i64(i32::MIN, 2), -4_294_967_296);

        for (dividend, divisor) in [
            (10_000i64, 3i32),
            (-10_000, 3),
            (10_000, -3),
            (-10_000, -3),
            (0, -3),
            (1_000_000_000, 1),
        ] {
            assert_eq!(
                sub_5687e0_div_i64_by_i32(dividend, divisor),
                (dividend / i64::from(divisor)) as i32
            );
        }
        assert_eq!(sub_5687e0_div_i64_by_i32(-10_000, 3), -3333);
        assert_eq!(sub_5687e0_div_i64_by_i32(10_000, -3), -3333);
    }

    #[test]
    fn matrix_point_transform_follows_row_vector_times_matrix_plus_offset() {
        let points = [[1.0f32, 2.0, 3.0], [4.0, 5.0, 6.0]];
        let matrix = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut out = [[0.0f32; 3]; 2];
        sub_54bc40_transform_points(&points, &matrix, [10.0, 20.0, 30.0], &mut out, 1);
        assert_eq!(out, [[11.0, 22.0, 33.0], [14.0, 25.0, 36.0]]);

        let matrix = [0.0f32, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0];
        let mut out = [[0.0f32; 3]; 2];
        sub_54bc40_transform_points(&points[..1], &matrix, [10.0, 20.0, 30.0], &mut out, 1);
        assert_eq!(out[0], [13.0, 21.0, 32.0]);

        let mut strided = [[99.0f32; 3]; 5];
        sub_54bc40_transform_points(&points, &matrix, [0.0, 0.0, 0.0], &mut strided, 2);
        assert_eq!(strided[0], [3.0, 1.0, 2.0]);
        assert_eq!(strided[1], [99.0; 3]);
        assert_eq!(strided[2], [6.0, 4.0, 5.0]);
        assert_eq!(strided[3], [99.0; 3]);
    }

    #[test]
    fn rate_setters_switch_callbacks_at_64k_and_reset_only_on_band_change() {
        type Configure = fn(u32, u32) -> RateConfigUpdate57a;
        let variants: [(Configure, usize, (usize, usize), [[u32; 2]; 3]); 5] = [
            (
                sub_57a414_configure_rate,
                14,
                (24, 28),
                [
                    [0x0057_A200, 0x0057_A30C],
                    [0x0057_A1F8, 0x0057_A300],
                    [0x0057_A1B0, 0x0057_A22C],
                ],
            ),
            (
                sub_57a808_configure_rate,
                16,
                (24, 28),
                [
                    [0x0057_A550, 0x0057_A6B0],
                    [0x0057_A548, 0x0057_A6A4],
                    [0x0057_A500, 0x0057_A57C],
                ],
            ),
            (
                sub_57ab7c_configure_rate,
                16,
                (24, 28),
                [
                    [0x0057_A940, 0x0057_AA64],
                    [0x0057_A938, 0x0057_AA58],
                    [0x0057_A8F0, 0x0057_A96C],
                ],
            ),
            (
                sub_57bc1c_configure_rate,
                28,
                (36, 40),
                [
                    [0x0057_B9A0, 0x0057_BAE0],
                    [0x0057_B998, 0x0057_BAD4],
                    [0x0057_B950, 0x0057_B9CC],
                ],
            ),
            (
                sub_57bfe0_configure_rate,
                20,
                (28, 32),
                [
                    [0x0057_BDD0, 0x0057_BEDC],
                    [0x0057_BDC8, 0x0057_BED0],
                    [0x0057_BD80, 0x0057_BDFC],
                ],
            ),
        ];
        for (configure, tail, slots, callbacks) in variants {
            let low = configure(0xFFFF, 0x10);
            assert!(!low.reset);
            assert_eq!(low.band, RateBand57a::Below64K);
            assert_eq!(
                (low.first_callback, low.second_callback),
                (callbacks[0][0], callbacks[0][1])
            );

            let at = configure(0x10, 0x1_0000);
            assert!(at.reset);
            assert_eq!(at.band, RateBand57a::At64K);
            assert_eq!(at.cleared_tail_offset, tail);
            assert_eq!((at.first_slot, at.second_slot), slots);
            assert_eq!(
                (at.first_callback, at.second_callback),
                (callbacks[1][0], callbacks[1][1])
            );

            let high = configure(0x1_0000, 0x1_0001);
            assert!(high.reset);
            assert_eq!(high.band, RateBand57a::Above64K);
            assert_eq!(
                (high.first_callback, high.second_callback),
                (callbacks[2][0], callbacks[2][1])
            );

            let same_band = configure(0x1_0001, 0x1_0002);
            assert!(!same_band.reset);
            assert_eq!(same_band.band, RateBand57a::Above64K);
            assert!(!configure(0x1_0000, 0x1_0000).reset);
            assert!(configure(0x1_0001, 0x1_0000).reset);
        }
    }

    #[test]
    fn scale_constants_match_pairfinal_float_row_bits() {
        let (values, returned) = sub_523900_scale_constants(true);
        assert_eq!(values, [4.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0, 6.0, 6.0]);
        assert_eq!(returned, 0x4120_0000);
        assert_eq!(f32::from_bits(returned), values[7]);
        // pairfinal dword_8287C8=1 stores these exact bits.
        assert_eq!(
            values.map(f32::to_bits),
            [
                0x4080_0000,
                0x40C0_0000,
                0,
                0,
                0,
                0,
                0,
                0x4120_0000,
                0x40C0_0000,
                0x40C0_0000
            ]
        );

        let (values, returned) = sub_523900_scale_constants(false);
        assert_eq!(
            values,
            [4.0, 5.5, 10.0, 9.0, 12.0, 0.0, 3.0, 5.5, 9.5, 12.0]
        );
        assert_eq!(returned, 0x40B0_0000);
        assert_eq!(f32::from_bits(returned), values[7]);
    }

    #[test]
    fn line_reader_skips_blank_bytes_strips_spaces_and_lowercases() {
        let buffer = b"\r\n  Hello World\r\nNext\0";
        let first = sub_5031f0_read_line(buffer, 0, buffer.len());
        assert_eq!(first.cursor, 15);
        assert_eq!(first.text, b"helloworld");
        assert!(first.incremented_counter);

        let second = sub_5031f0_read_line(buffer, first.cursor, buffer.len());
        assert_eq!(second.cursor, 21);
        assert_eq!(second.text, b"next");
        assert!(second.incremented_counter);

        let past_end = sub_5031f0_read_line(buffer, buffer.len(), buffer.len());
        assert_eq!(past_end.cursor, buffer.len());
        assert!(past_end.text.is_empty());
        assert!(!past_end.incremented_counter);
    }

    #[test]
    fn float_list_parser_uses_pairfinal_comma_space_tab_newline_cr_delimiters() {
        let parsed = sub_503040_parse_f32_list(" 1.5, -2,3.25 ", 3);
        assert_eq!(parsed.values, [1.5, -2.0, 3.25]);
        assert!(parsed.completed);
        assert!(!parsed.parse_error);
        assert_eq!(parsed.return_code(), 0);

        let parsed = sub_503040_parse_f32_list(" 1.5, -2,3.25 ", 2);
        assert_eq!(parsed.values, [1.5, -2.0]);
        assert!(parsed.completed);
        assert_eq!(parsed.return_code(), 0);

        let parsed = sub_503040_parse_f32_list("1.5", 2);
        assert_eq!(parsed.values, [1.5]);
        assert!(!parsed.completed);
        assert_eq!(parsed.return_code(), 1);

        let parsed = sub_503040_parse_f32_list("1.5,x", 2);
        assert_eq!(parsed.values, [1.5]);
        assert!(parsed.parse_error);
        assert_eq!(parsed.return_code(), 1);

        let parsed = sub_503040_parse_f32_list("", 0);
        assert!(parsed.values.is_empty());
        assert!(parsed.completed);
        assert_eq!(parsed.return_code(), 0);

        let parsed = sub_503040_parse_f32_list("1\t2\n3\r4,5", 5);
        assert_eq!(parsed.values, [1.0, 2.0, 3.0, 4.0, 5.0]);
    }

    #[test]
    fn tap_table_initialises_ready_slots_and_handle_uses_one_based_stride_16() {
        assert_eq!(TAP_TABLE_HEADER_BYTES_519240, 24);
        assert_eq!(TAP_SLOT_BYTES_519240, 16);
        assert_eq!(TAP_SLOT_READY_519240, 32766);
        assert_eq!(24 + 16 * 3, 72);
        let slots = sub_519240_init_tap_table(3);
        assert_eq!(slots.len(), 3);
        assert!(slots
            .iter()
            .all(|slot| slot.first == 32766 && slot.second == 0));

        assert_eq!(sub_52daa0_tap_handle(true, 3, 0x1000, 1), Some(0x1000));
        assert_eq!(sub_52daa0_tap_handle(true, 3, 0x1000, 2), Some(0x1010));
        assert_eq!(sub_52daa0_tap_handle(true, 3, 0x1000, 3), Some(0x1020));
        assert_eq!(sub_52daa0_tap_handle(true, 3, 0x1000, 0), None);
        assert_eq!(sub_52daa0_tap_handle(true, 3, 0x1000, 4), None);
        assert_eq!(sub_52daa0_tap_handle(false, 3, 0x1000, 1), None);
    }

    #[test]
    fn rate_default_helpers_use_pairfinal_128_and_preserve_nonzero_fields() {
        let empty = StreamTimingFields::default();
        assert_eq!(
            sub_55f360_fill_timing_defaults(empty, 128),
            StreamTimingFields {
                marker: 6,
                field23: 8,
                field24: 32,
                field25: 32,
            }
        );
        assert_eq!(
            sub_55f580_fill_timing_defaults(empty, 128),
            StreamTimingFields {
                marker: 3,
                field23: 8,
                field24: 12,
                field25: 12,
            }
        );
        assert_eq!(
            sub_5720d0_fill_timing_defaults(empty, 128),
            StreamTimingFields {
                marker: 0,
                field23: 4,
                field24: 8,
                field25: 8,
            }
        );
        let kept = StreamTimingFields {
            marker: 77,
            field23: 11,
            field24: 22,
            field25: 33,
        };
        assert_eq!(
            sub_55f360_fill_timing_defaults(kept, 128),
            StreamTimingFields { marker: 6, ..kept }
        );
        assert_eq!(
            sub_55f580_fill_timing_defaults(kept, 128),
            StreamTimingFields { marker: 3, ..kept }
        );
        assert_eq!(
            sub_5720d0_fill_timing_defaults(kept, 128),
            StreamTimingFields { marker: 0, ..kept }
        );
    }
}
