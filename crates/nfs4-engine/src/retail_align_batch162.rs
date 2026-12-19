//! Batch 162: small retail helpers in `0x4A0000..0x500000`.
//!
//! Each item names the decompiled function it mirrors. Assertions pin constants
//! from the Hex-Rays output in `re/decompiled/all/`, or values read from the
//! pairfinal memory snapshot (`build/rdc/pairfinal.full.bin`). The snapshot
//! addresses are cited in the tests.

/// `sub_4A7A60`: HUD panel layout. `has_profile` is `a1[61] != 0`; callers
/// run `sub_4A6B20` first when it is true, whose visible effect on `indent` is
/// passed in as the post-call value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudLayout162 {
    pub x: i16,
    pub y: i16,
    pub row_step: i16,
    pub indent: i16,
}

pub fn sub_4a7a60(
    has_profile: bool,
    base_x: i16,
    base_y: i16,
    extra: i16,
    indent: i16,
) -> HudLayout162 {
    if has_profile {
        HudLayout162 {
            x: base_x - indent,
            y: base_y + 17,
            row_step: extra.wrapping_mul(16).wrapping_add(5),
            indent,
        }
    } else {
        HudLayout162 {
            x: base_x - 10,
            y: base_y,
            row_step: 27,
            indent: 30,
        }
    }
}

/// `sub_4A5700`: after the candidate array at `unk_72B984` is sorted, convert
/// the sorted pointer order back to the original 0..count indices in the
/// 16-entry word table at `word_5B87B8 + 16*a1`. Entries not present stay -1.
pub fn sub_4a5700(count: usize, sorted_original: &[usize]) -> [i16; 16] {
    let mut mapping = [-1i16; 16];
    let len = count.min(16).min(sorted_original.len());
    for (slot, &original) in sorted_original.iter().take(len).enumerate() {
        if original < 16 {
            mapping[slot] = original as i16;
        }
    }
    mapping
}

/// `sub_4A5850`: pick the `index`-th candidate in a 16-entry index table.
/// `count` is `dword_741404[a1]`; ids must be in `0..=count`. With a filter,
/// candidates are counted in table order; without one, only `index` is tested.
pub fn sub_4a5850<F: Fn(usize) -> bool>(
    ids: &[i16; 16],
    count: u32,
    index: i32,
    filter: Option<F>,
) -> Option<usize> {
    if !(0..16).contains(&index) {
        return None;
    }
    let index = index as usize;
    match filter {
        Some(predicate) => {
            let mut seen = 0usize;
            for &id in ids {
                if id >= 0 {
                    let candidate = id as usize;
                    if (candidate as u32) <= count && predicate(candidate) {
                        if seen == index {
                            return Some(candidate);
                        }
                        seen += 1;
                    }
                }
            }
            None
        }
        None => {
            let id = ids[index];
            if id >= 0 {
                let candidate = id as usize;
                if (candidate as u32) <= count {
                    return Some(candidate);
                }
            }
            None
        }
    }
}

/// `sub_4AA4C0`: performance-class bands (6,5,4,3,4,5) followed by three
/// integer ramps. All divisions truncate toward zero as in the decompiled C.
pub fn sub_4aa4c0(value: i32) -> i32 {
    if value < 134 {
        6
    } else if value < 142 {
        5
    } else if value < 156 {
        4
    } else if value < 195 {
        3
    } else if value < 215 {
        4
    } else if value < 229 {
        5
    } else if value < 298 {
        (8 * value - 1832) / 68 + 5
    } else if value >= 359 {
        30 * (value - 360) / 119 + 24
    } else {
        11 * (value - 298) / 61 + 13
    }
}

/// Argument-encoded colours used by the three `sub_537820` calls in
/// `sub_4BCC10` (`-16231995` and `-16115110` as u32).
pub const FADE_DIM_162: u32 = 0xff08_51c5;
pub const FADE_BRIGHT_162: u32 = 0xff0a_1a5a;

/// `sub_4BCC10`: when `(a2 - 30) / 2 > 0`, emit the three four-value colour
/// rows; otherwise the draw helper is skipped. The final `a1` call and the
/// `a3` return value are not part of this pure colour selection.
pub fn sub_4bcc10(a2: i32) -> Option<[[u32; 4]; 3]> {
    if (a2 - 30) / 2 > 0 {
        Some([
            [FADE_DIM_162; 4],
            [FADE_DIM_162, FADE_DIM_162, FADE_BRIGHT_162, FADE_BRIGHT_162],
            [FADE_BRIGHT_162, FADE_BRIGHT_162, FADE_DIM_162, FADE_DIM_162],
        ])
    } else {
        None
    }
}

/// `sub_4BFB30`: with `dword_8287D0` enabled, store `result` in
/// `dword_741CB0` and return the `sub_469170(14, 5 * v2)` command argument.
/// A zero input keeps `v2 = 0`; otherwise `v2` clamps `100 - result` to 1..100.
pub fn sub_4bfb30(enabled: bool, result: i32, stored: &mut i32) -> Option<i32> {
    if !enabled {
        return None;
    }
    *stored = result;
    let v2 = if result == 0 {
        0
    } else {
        let inverse = 100 - result;
        if inverse > 0 {
            inverse.min(100)
        } else {
            1
        }
    };
    Some(5 * v2)
}

/// Geometry produced by `sub_4DBB70` before the `sub_4D12C0` call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadGeometry162 {
    pub min_y: f32,
    pub min_x: f32,
    pub max_y: f32,
    pub max_x: f32,
    pub uv: [f32; 4],
}

/// `sub_4DBB70`: expand a rotated rectangle around (`a3`, `a4`) by half of
/// (`a5`, `a6`) using `flt_599C63 == 0.5`; the UV rectangle is fixed.
pub fn sub_4dbb70(a3: f32, a4: f32, a5: f32, a6: f32) -> QuadGeometry162 {
    let factor = 0.5f32;
    let min_y = a4 - a6 * factor;
    let min_x = a3 - a5 * factor;
    let max_y = a6 * factor + a4;
    let max_x = factor * a5 + a3;
    QuadGeometry162 {
        min_y,
        min_x,
        max_y,
        max_x,
        uv: [0.015625, 0.015625, 0.984375, 0.984375],
    }
}

/// `sub_4E0450`: select one of three binding-table pointers. `primary` is
/// `dword_7C4724`, `secondary` is `dword_7C4770`, `middle` is `&unk_7C47BC`.
pub fn sub_4e0450(a1: i32, a3: u32, primary: usize, secondary: usize, middle: usize) -> usize {
    if a1 == 1 {
        if a3 == 0 {
            return secondary;
        }
        if a3 <= 1 {
            return middle;
        }
        return secondary;
    }
    primary
}

/// Input bytes consumed by `sub_4E9E50` (0x821575..0x821598).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigSource162 {
    pub flags: u8,
    pub values: [u8; 4],
    pub level: u8,
    pub key: u8,
    pub mode: u8,
    pub dword: u32,
    pub catalog: u8,
    pub dwords: [u32; 5],
}

/// Destination dwords written by `sub_4E9E50`; names are the retail addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigGlobals162 {
    pub dword_7c4bf4: u32,
    pub dword_7c4ce4: u32,
    pub dword_7c4d38: u32,
    pub dword_7c4cec: u32,
    pub dword_7c4ce8: i32,
    pub dword_7c4d04: i32,
    pub dword_7c4d00: u32,
    pub dword_7c4d0c: u32,
    pub dword_7c4cf4: u32,
    pub dword_7c4cfc: u32,
    pub dword_7c4cf8: u32,
    pub dword_7c4cf0: u32,
    pub dword_7c4bf0: u32,
    pub dword_7c4c9c: u32,
    pub dword_7c4cb4: u32,
    pub dword_7c4cb8: u32,
    pub dword_7c4cbc: u32,
    pub dword_7c4cc0: u32,
    pub dword_7c4cc4: u32,
}

/// `sub_4E9E50`: unpack the option block into config globals. `resolution` is
/// `(i16)sub_52C680()`. When `level >= 5`, `lookup(key) + 5` replaces the level
/// in `dword_7C4D04` and becomes the return value; otherwise the return value
/// is `catalog`.
pub fn sub_4e9e50<F: FnOnce(u8) -> u32>(
    src: &ConfigSource162,
    resolution: i16,
    lookup: F,
) -> (ConfigGlobals162, i32) {
    let flags = src.flags;
    let dword_7c4cf4 = u32::from((flags.wrapping_shl(6) as u8) >> 7);
    let dword_7c4cfc = u32::from((flags.wrapping_mul(32) as u8) >> 7);
    let dword_7c4cf8 = u32::from((flags.wrapping_mul(16) as u8) >> 7);
    let dword_7c4cf0 = u32::from((flags.wrapping_mul(8) as u8) >> 7);
    let (dword_7c4d04, return_value) = if src.level >= 5 {
        let mapped = lookup(src.key) as i32 + 5;
        (mapped, mapped)
    } else {
        (i32::from(src.level), i32::from(src.catalog))
    };
    let globals = ConfigGlobals162 {
        dword_7c4bf4: u32::from(src.values[0]),
        dword_7c4ce4: u32::from(src.values[1]),
        dword_7c4d38: u32::from(src.values[2]),
        dword_7c4cec: u32::from(src.values[3]),
        dword_7c4ce8: i32::from(resolution),
        dword_7c4d04,
        dword_7c4d00: u32::from(src.mode),
        dword_7c4d0c: u32::from(flags & 1),
        dword_7c4cf4,
        dword_7c4cfc,
        dword_7c4cf8,
        dword_7c4cf0,
        dword_7c4bf0: src.dword,
        dword_7c4c9c: u32::from(src.catalog),
        dword_7c4cb4: src.dwords[0],
        dword_7c4cb8: src.dwords[1],
        dword_7c4cbc: src.dwords[2],
        dword_7c4cc0: src.dwords[3],
        dword_7c4cc4: src.dwords[4],
    };
    (globals, return_value)
}

/// `sub_4EC790`: status/return code from the `sub_49DEE0` result byte. The
/// caller-side gate is `dword_5BCFC4` (`active`); `signed_value` is the
/// computed `dword_821C48`.
pub fn sub_4ec790(active: bool, flags_byte: u8, signed_value: i32) -> i32 {
    if !active {
        return 0;
    }
    if flags_byte & 0x0f == 0 {
        if signed_value == 0 {
            return 0;
        }
        return if signed_value <= 0 { 20480 } else { 18432 };
    }
    if flags_byte & 1 != 0 {
        13
    } else {
        0
    }
}

/// `sub_4EC810`: status code from the result byte at `byte_821C44` after the
/// `sub_49DEE0` call.
pub fn sub_4ec810(flags_byte: u8) -> i32 {
    if flags_byte & 0x0f == 0 {
        return 0;
    }
    if flags_byte & 1 != 0 {
        13
    } else {
        27
    }
}

/// `sub_4EDAE0`: linear name lookup over 64-byte records. `names` is the
/// record name view; `None` or an absent name gives -1.
pub fn sub_4edae0(names: &[&str], target: Option<&str>) -> i32 {
    let Some(target) = target else {
        return -1;
    };
    for (index, name) in names.iter().enumerate() {
        if *name == target {
            return index as i32;
        }
    }
    -1
}

/// Chunk returned by `sub_4ED750`: unchanged three-dword header plus float
/// values multiplied by the requested scale.
#[derive(Debug, Clone, PartialEq)]
pub struct ScaledChunk162 {
    pub header: [u32; 3],
    pub values: Vec<f32>,
}

/// `sub_4ED750`: reject a chunk whose first header dword is nonzero; otherwise
/// copy the header and scale the `header[2]` trailing floats by `scale`.
pub fn sub_4ed750(header: [u32; 3], values: &[f32], scale: f32) -> Option<ScaledChunk162> {
    if header[0] != 0 {
        return None;
    }
    let count = header[2] as usize;
    let mut scaled = Vec::with_capacity(count);
    for value in values.iter().take(count) {
        scaled.push(*value * scale);
    }
    Some(ScaledChunk162 {
        header,
        values: scaled,
    })
}

/// One node of the intrusive list reset by `sub_4E4F10`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListNode162 {
    pub next: Option<u32>,
}

/// List head/tail/count state reset by `sub_4E4F10`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FreeList162 {
    pub head: Option<u32>,
    pub tail: Option<u32>,
    pub count: u32,
    pub ready: u32,
}

/// `sub_4E4F10`: walk the intrusive chain from `head`, free every node, then
/// clear head/tail/count and set the ready flag. Returns the number of freed
/// nodes (the original returns void).
pub fn sub_4e4f10(list: &mut FreeList162, nodes: &[ListNode162]) -> u32 {
    let mut freed = 0u32;
    let mut cursor = list.head;
    while let Some(index) = cursor {
        freed += 1;
        cursor = nodes.get(index as usize).and_then(|node| node.next);
    }
    list.head = None;
    list.tail = None;
    list.count = 0;
    list.ready = 1;
    freed
}

/// `sub_4F04A0`: copy three floats per point and, unless bit 2 of the per-point
/// dword flag is set, transform by a 3x3 matrix in the decompiled index order
/// (x uses 0/3/6, y uses 1/4/7, z uses 2/5/8). The later `sub_454100` clip call
/// is outside this pure helper.
pub fn sub_4f04a0(points: &[[f32; 3]], matrix: &[f32; 9], flags: &[u32]) -> Vec<[f32; 3]> {
    let mut out = Vec::with_capacity(points.len());
    for (index, point) in points.iter().enumerate() {
        let mut p = *point;
        let flag = flags.get(index).copied().unwrap_or(0);
        if flag & 4 == 0 {
            let x = p[0] * matrix[0] + p[1] * matrix[3] + p[2] * matrix[6];
            let y = p[0] * matrix[1] + p[1] * matrix[4] + p[2] * matrix[7];
            let z = p[0] * matrix[2] + p[1] * matrix[5] + p[2] * matrix[8];
            p = [x, y, z];
        }
        out.push(p);
    }
    out
}

/// `sub_4F09D0`: the per-point core after `sub_54BB10`: scale x/y towards the
/// 0.5 centre by `1 / sqrt((|z| + 1) * 2.0) * 0.707106`.
#[allow(clippy::approx_constant)] // dump dbl_59A36C is exactly 0.707106, not 1/sqrt(2).
pub fn sub_4f09d0(points: &[[f32; 3]]) -> Vec<(f32, f32)> {
    points
        .iter()
        .map(|point| {
            let radius = ((f64::from(point[2].abs()) + 1.0) * 2.0).sqrt();
            let scale = (1.0 / radius * 0.707106) as f32;
            let x = (f64::from(point[0]) * f64::from(scale) + 0.5) as f32;
            let y = (0.5 + f64::from(point[1]) * f64::from(scale)) as f32;
            (x, y)
        })
        .collect()
}

/// Globals set by `sub_4F15A0`; `words` models the nine i16 values starting at
/// `dword_82656A` (index 0 untouched, index 1 shifted to zero, 2..8 set to -1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitState162 {
    pub dword_826518: u32,
    pub dword_82651c: u32,
    pub dword_7c4d40: u32,
    pub dword_7c4bec: u32,
    pub dword_823e00: u32,
    pub byte_826544: u8,
    pub words: [i16; 9],
    pub dword_8244d4: u32,
}

/// `sub_4F15A0`: the state assignment block; following calls to `sub_4F2E40`,
/// `sub_4FB9C0` and `sub_516AD0` are recorded only by `dword_8244d4 = 1`.
pub fn sub_4f15a0(word0: i16) -> InitState162 {
    let mut words = [0i16; 9];
    words[0] = word0;
    words[1] = 0;
    for word in &mut words[2..] {
        *word = -1;
    }
    InitState162 {
        dword_826518: 3,
        dword_82651c: 2,
        dword_7c4d40: 1,
        dword_7c4bec: 4,
        dword_823e00: 0,
        byte_826544: 1,
        words,
        dword_8244d4: 1,
    }
}

/// `sub_4F1720`: membership check before and after the `sub_4F2790` refresh.
pub fn sub_4f1720(id: i32, first: &[i32], refreshed: &[i32]) -> bool {
    first.contains(&id) || refreshed.contains(&id)
}

/// `sub_4F2540`: if the object and its +20 field exist, either zero +40 in
/// mode 2 or run the mode-specific callees, then set `word_8264C2`. Returns
/// whether `word_8264C2` is set; the two non-mode-2 callees are not modelled.
pub fn sub_4f2540(
    object_present: bool,
    field20_nonzero: bool,
    mode_is_2: bool,
    field40: &mut i32,
) -> bool {
    if !object_present || !field20_nonzero {
        return false;
    }
    if mode_is_2 {
        *field40 = 0;
    }
    true
}

/// `sub_4F2D50`: after seven positive `sub_5572A0` probes, place the 20-byte
/// candidate in the first all-zero slot of `byte_824448` (7 slots).
pub fn sub_4f2d50(slots: &mut [[u8; 20]; 7], probes_passed: bool, candidate: &[u8; 20]) -> bool {
    if !probes_passed {
        return false;
    }
    for slot in slots.iter_mut() {
        if slot.iter().all(|&byte| byte == 0) {
            *slot = *candidate;
            return true;
        }
    }
    false
}

/// `sub_4F52C0`: strict minimum of the five floats produced by `sub_4F51A0`.
pub fn sub_4f52c0(values: [f32; 5]) -> f32 {
    let mut minimum = values[0];
    for &value in &values[1..] {
        if value < minimum {
            minimum = value;
        }
    }
    minimum
}

/// `sub_4F5320`: boolean predicate over five floats against `dbl_59A4BD`
/// (0.1 in the pairfinal snapshot). The branch order follows the decompilation.
pub fn sub_4f5320(values: [f32; 5], threshold: f64) -> bool {
    let [v2, v3, v4, v5, v6] = values.map(f64::from);
    if v2 < threshold && v3 < threshold && v4 < threshold && v5 < threshold {
        true
    } else if v6 >= threshold {
        false
    } else if v3 < threshold && v2 < threshold {
        true
    } else if v4 < threshold && v3 < threshold {
        true
    } else if v5 < threshold && v4 < threshold {
        true
    } else {
        v2 < threshold && v5 < threshold
    }
}

/// `sub_4F7340`: UI confirmation gate. Returns whether `sub_4E74B0` must run;
/// the caller-visible side effects on `word_82650E` and `dword_82581C` are
/// written through the mutable arguments.
pub fn sub_4f7340(
    mode_word: u32,
    race_kind: i32,
    key_pressed: bool,
    word_82650e: &mut u16,
    dword_82581c: &mut u32,
) -> bool {
    if mode_word != 2 && race_kind > 1 && *word_82650e != 0 {
        *dword_82581c = 1;
        return true;
    }
    if key_pressed {
        if mode_word != 2 && race_kind > 1 {
            *word_82650e = 1;
        }
        *dword_82581c = 1;
        return true;
    }
    false
}

/// `sub_4FB840`: install the three callbacks into dwords 6, 7 and 9 and clear
/// dword 8. `table[0..4]` corresponds to object dwords 6..9.
pub fn sub_4fb840(table: &mut [Option<u32>; 4]) {
    table[0] = Some(0x004f_b960);
    table[1] = Some(0x004f_b8e0);
    table[2] = None;
    table[3] = Some(0x004f_b880);
}

/// Action selected by `sub_4FC620`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendAction162 {
    SendPacket,
    Ignore,
    SetWord(u16),
}

/// `sub_4FC620`: online path forwards the 8-byte request; offline path sets
/// `word_826510 = (1000 * (now - packet_tick)) >> 7`, clamped to at least 1
/// when the elapsed value is nonnegative.
pub fn sub_4fc620(online: bool, a1: i32, now: u32, packet_tick: u32) -> SendAction162 {
    if online {
        return if a1 != 0 {
            SendAction162::SendPacket
        } else {
            SendAction162::Ignore
        };
    }
    if now < packet_tick {
        return SendAction162::SetWord(0);
    }
    let elapsed = now - packet_tick;
    let scaled = (1000u32.wrapping_mul(elapsed) >> 7) as i16 as u16;
    SendAction162::SetWord(if scaled == 0 { 1 } else { scaled })
}

/// `sub_4A4EF0`: copy a NUL-terminated byte string in two-byte chunks exactly
/// like the decompiled loop. Returns `None` when the terminator is missing.
pub fn sub_4a4ef0(src: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    loop {
        let first = *src.get(pos)?;
        out.push(first);
        if first == 0 {
            return Some(out);
        }
        let second = *src.get(pos + 1)?;
        out.push(second);
        if second == 0 {
            return Some(out);
        }
        pos += 2;
    }
}

/// Per-racer flag byte at +504 used by the two `sub_4A4850`/`sub_4A4900`
/// collectors. `excluded` models the non-zero result of `sub_4A33E0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacerFlag162 {
    pub flags: u8,
    pub excluded: bool,
}

fn collect_racer_flags(racers: &[RacerFlag162], mask: u8) -> Vec<usize> {
    racers
        .iter()
        .enumerate()
        .filter(|(_, racer)| racer.flags & mask != 0 && !racer.excluded)
        .map(|(index, _)| index)
        .collect()
}

/// `sub_4A4850`: collect racers whose byte at +504 has bit 0 set and whose
/// `sub_4A33E0` test is false. Each selected object is copied as 0xAD4 bytes.
pub fn sub_4a4850(racers: &[RacerFlag162]) -> Vec<usize> {
    collect_racer_flags(racers, 0x01)
}

/// `sub_4A4900`: same collector for bit 0x20 of the byte at +504.
pub fn sub_4a4900(racers: &[RacerFlag162]) -> Vec<usize> {
    collect_racer_flags(racers, 0x20)
}

/// `sub_4A5090`: speed display scale for values above 1.0. The mode is
/// `dword_7C3DC0`; `flag` is `dword_7C3C10 != 0`. `None` denotes the `---`
/// branch. The returned value is `value * flt_597D83` or `value * flt_597D87`.
pub fn sub_4a5090(value: f32, mode: u32, flag: bool) -> Option<f32> {
    if value <= 1.0 {
        return None;
    }
    if mode == 2 || mode == 3 || (mode == 4 && flag) {
        Some(value * 3.599_999_9)
    } else {
        Some(value * 2.236_99)
    }
}

/// Racer flag words touched by `sub_4B6820`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacerSlotState162 {
    pub flags: u8,
    pub field200: u16,
    pub field204: u16,
    pub field92_nonzero: bool,
    pub words: [i16; 4],
}

/// `sub_4B6820`: set byte +8 bit 3, then either invoke `sub_4B4E30` to fill
/// the four i16 words at +38..+44 (whose result is modelled by `fill`) or
/// zero them. If word +204 is non-zero the newly set flag bit is cleared.
pub fn sub_4b6820<F: FnOnce() -> [i16; 4]>(
    state: &mut RacerSlotState162,
    dword_7c4d04: u32,
    fill: F,
) {
    state.flags |= 8;
    if (state.field200 != 8 || dword_7c4d04 != 0) && state.field92_nonzero {
        state.words = fill();
        if state.field204 != 0 {
            state.flags &= !8;
        }
    } else {
        state.words = [0; 4];
    }
}

/// Record pointer fields at 0x7C4B3C/0x7C4B40/0x7C4B90/0x7C4B94 plus the
/// 0x7C4D04 count used by `sub_4C6CC0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordLinks162 {
    pub header: u32,
    pub value_a: i32,
    pub id_a: u32,
    pub value_b: i32,
    pub id_b: u32,
    pub high: i32,
    pub value_c: i32,
}

/// `sub_4C6CC0`: with the 6308 config header, resolve `a1[975]` and `a1[996]`
/// through `sub_472920` into `a1[974]` and `a1[995]`; when `a1[1088] >= 5`,
/// resolve `a1[1088] - 5` into `a1[1089]`.
pub fn sub_4c6cc0<F: Fn(u32) -> Option<i32>>(state: &mut RecordLinks162, lookup: F) -> bool {
    if state.header != 6308 {
        return false;
    }
    let Some(value) = lookup(state.id_a) else {
        return false;
    };
    state.value_a = value;
    let Some(value) = lookup(state.id_b) else {
        return false;
    };
    state.value_b = value;
    if state.high >= 5 {
        let Some(value) = lookup((state.high - 5) as u32) else {
            return false;
        };
        state.value_c = value;
    }
    true
}

/// Inverse-looking id fields used by `sub_4C6D80`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordIds162 {
    pub header: u32,
    pub id_a: u32,
    pub value_a: i32,
    pub id_b: u32,
    pub value_b: i32,
    pub high: i32,
    pub id_c: u32,
}

/// `sub_4C6D80`: with the 6308 config header, resolve `a1[974]` and `a1[995]`
/// through `sub_473450` into `a1[975]` and `a1[996]`; when `a1[1088] >= 5`,
/// resolve `a1[1089]` and add 5.
pub fn sub_4c6d80<F: Fn(i32) -> Option<u32>>(state: &mut RecordIds162, lookup: F) -> bool {
    if state.header != 6308 {
        return false;
    }
    let Some(id) = lookup(state.value_a) else {
        return false;
    };
    state.id_a = id;
    let Some(id) = lookup(state.value_b) else {
        return false;
    };
    state.id_b = id;
    if state.high >= 5 {
        let Some(id) = lookup(state.id_c as i32) else {
            return false;
        };
        state.id_c = id + 5;
    }
    true
}

/// One `(value, id)` pair from the 28-dword entries walked by `sub_4C6E30`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigEntry162 {
    pub value: i32,
    pub id: i32,
}

/// `sub_4C6E30`: with the 6308 config header, resolve every non-negative
/// `entry.value` through `sub_473450`; when it fails, keep the existing id only
/// if it is in the accepted 50..=599 bands.
pub fn sub_4c6e30<F: Fn(i32) -> i32>(
    header: u32,
    entries: &mut [ConfigEntry162],
    lookup: F,
) -> bool {
    if header != 6308 {
        return false;
    }
    for entry in entries {
        if entry.value >= 0 {
            let mapped = lookup(entry.value);
            if mapped >= 0 {
                entry.id = mapped;
            } else if !(50..=599).contains(&entry.id) {
                return false;
            }
        }
    }
    true
}

/// Result of `sub_4E05D0`: the explicitly written dwords of the 19-dword
/// packet and the binding table selected by `sub_4E0450`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindingPacket162 {
    pub slots: [Option<u32>; 19],
    pub table: usize,
}

/// `sub_4E05D0`: fill the controller-indexed binding dwords (indices 0..8,
/// 10..12; index 9 is left to the preceding `sub_4E04D0` call) and return the
/// table selected by `sub_4E0450(v7, v6 != 0)`.
pub fn sub_4e05d0(
    v6: u32,
    v7: i32,
    primary: usize,
    secondary: usize,
    middle: usize,
) -> BindingPacket162 {
    let mut slots = [None; 19];
    let controller_high = 0x1000_0000u32.wrapping_mul(v6);
    slots[0] = Some(0x0080_ff01u32.wrapping_add(controller_high));
    slots[1] = Some(0x007f_0001u32.wrapping_add(controller_high));
    let base = v6.wrapping_shl(28);
    slots[2] = Some(base.wrapping_add(2));
    slots[3] = Some(base.wrapping_add(258));
    slots[4] = Some(base.wrapping_add(514));
    slots[5] = Some(base.wrapping_add(1794));
    slots[6] = Some(base.wrapping_add(1538));
    slots[7] = Some(base.wrapping_add(770));
    slots[8] = Some(base.wrapping_add(1026));
    slots[10] = Some(base.wrapping_add(2306));
    slots[11] = Some(base.wrapping_add(2050));
    slots[12] = Some(base.wrapping_add(1282));
    let a3 = if v6 != 0 { 1 } else { 0 };
    BindingPacket162 {
        slots,
        table: sub_4e0450(v7, a3, primary, secondary, middle),
    }
}

/// Serialised float chunk produced by `sub_4ED7F0`.
#[derive(Debug, Clone, PartialEq)]
pub struct SerializedChunk162 {
    pub size: u32,
    pub header: [u32; 3],
    pub values: Vec<f32>,
}

/// `sub_4ED7F0`: serialise `count` floats from the block at
/// `a1 + a1[15] + 8248` into `[0, tag, count]` plus values; the size dword is
/// `4 * count + 12`.
pub fn sub_4ed7f0(tag: u32, count: u32, source: &[f32]) -> SerializedChunk162 {
    let size = 4u32.wrapping_mul(count).wrapping_add(12);
    SerializedChunk162 {
        size,
        header: [0, tag, count],
        values: source.iter().take(count as usize).copied().collect(),
    }
}

/// Network state written by `sub_4FB790`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetworkReset162 {
    pub high_word_826568: u16,
    pub word_82650c: u16,
    pub word_82650e: u16,
    pub dword_826518: u32,
    pub word_826512: u16,
    pub callback_calls: u32,
}

/// `sub_4FB790`: reset the protocol state, invoke `sub_4FB840` eight times and
/// conditionally clear `word_826512` when `a1` is non-zero. Buffer clears are
/// outside this scalar model.
pub fn sub_4fb790(a1_nonzero: bool, word_826512: u16) -> NetworkReset162 {
    NetworkReset162 {
        high_word_826568: 1,
        word_82650c: 1,
        word_82650e: 0,
        dword_826518: 0,
        word_826512: if a1_nonzero { 0 } else { word_826512 },
        callback_calls: 8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, tolerance: f32) {
        assert!(
            (a - b).abs() <= tolerance,
            "expected {b} within {tolerance}, got {a}"
        );
    }

    #[test]
    fn hud_layout_uses_decompiled_constants() {
        assert_eq!(
            sub_4a7a60(true, 100, 50, 5, 30),
            HudLayout162 {
                x: 70,
                y: 67,
                row_step: 85,
                indent: 30
            }
        );
        assert_eq!(
            sub_4a7a60(false, 100, 50, 5, 30),
            HudLayout162 {
                x: 90,
                y: 50,
                row_step: 27,
                indent: 30
            }
        );
    }

    #[test]
    fn sorted_tables_use_decompiled_arithmetic() {
        // pairfinal dword_741404[0] = 0 and word_5B87B8[0] = -1.
        assert_eq!(sub_4a5700(0, &[]), [-1i16; 16]);
        let remapped = sub_4a5700(3, &[2, 0, 1]);
        assert_eq!(&remapped[..4], &[2, 0, 1, -1]);

        let dump_ids = [-1i16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(sub_4a5850::<fn(usize) -> bool>(&dump_ids, 0, 0, None), None);
        let ids = [
            2i16, -1, 0, 5, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        ];
        let even = |candidate: usize| candidate % 2 == 0;
        assert_eq!(sub_4a5850(&ids, 5, 0, Some(even)), Some(2));
        assert_eq!(sub_4a5850(&ids, 5, 1, Some(even)), Some(0));
        assert_eq!(sub_4a5850(&ids, 5, 2, Some(even)), None);
        assert_eq!(sub_4a5850::<fn(usize) -> bool>(&ids, 5, 3, None), Some(5));
    }

    #[test]
    fn car_performance_class_bands_match_decompiled_thresholds() {
        // pairfinal racer_info[0].car_catalog_id = 16.
        assert_eq!(sub_4aa4c0(16), 6);
        for (input, expected) in [
            (133, 6),
            (134, 5),
            (141, 5),
            (142, 4),
            (155, 4),
            (156, 3),
            (194, 3),
            (195, 4),
            (214, 4),
            (215, 5),
            (228, 5),
            (229, 5),
            (297, 13),
            (298, 13),
            (358, 23),
            (359, 24),
            (360, 24),
            (400, 34),
            (477, 53),
            (478, 53),
            (500, 59),
            (600, 84),
        ] {
            assert_eq!(sub_4aa4c0(input), expected, "input {input}");
        }
    }

    #[test]
    fn quad_geometry_and_flag_bypass_match_pairfinal() {
        // pairfinal flt_599C63 = 0.5.
        let quad = sub_4dbb70(100.0, 50.0, 20.0, 10.0);
        close(quad.min_x, 90.0, 1e-6);
        close(quad.min_y, 45.0, 1e-6);
        close(quad.max_x, 110.0, 1e-6);
        close(quad.max_y, 55.0, 1e-6);
        assert_eq!(quad.uv, [0.015625, 0.015625, 0.984375, 0.984375]);

        let matrix = [2.0f32, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0];
        let transformed = sub_4f04a0(&[[1.0, 2.0, 3.0]], &matrix, &[0]);
        assert_eq!(transformed[0], [2.0, 6.0, 12.0]);
        // pairfinal racer0.flags = 5 has bit 2 set, so the point is copied raw.
        let copied = sub_4f04a0(&[[1.0, 2.0, 3.0]], &matrix, &[5]);
        assert_eq!(copied[0], [1.0, 2.0, 3.0]);
    }

    #[test]
    fn fade_colours_and_smoothstep_command_match_decompiled_values() {
        assert_eq!(sub_4bcc10(31), None);
        assert_eq!(sub_4bcc10(29), None);
        assert_eq!(
            sub_4bcc10(32),
            Some([
                [0xff08_51c5; 4],
                [0xff08_51c5, 0xff08_51c5, 0xff0a_1a5a, 0xff0a_1a5a],
                [0xff0a_1a5a, 0xff0a_1a5a, 0xff08_51c5, 0xff08_51c5],
            ])
        );

        // pairfinal dword_8287D0 = 1 and dword_741CB0 = 49.
        let mut stored = 49i32;
        assert_eq!(sub_4bfb30(true, 49, &mut stored), Some(255));
        assert_eq!(stored, 49);
        assert_eq!(sub_4bfb30(true, 150, &mut stored), Some(5));
        assert_eq!(stored, 150);
        assert_eq!(sub_4bfb30(true, 200, &mut stored), Some(5));
        assert_eq!(sub_4bfb30(true, -1, &mut stored), Some(500));
        assert_eq!(sub_4bfb30(true, 0, &mut stored), Some(0));
        let untouched = stored;
        assert_eq!(sub_4bfb30(false, 42, &mut stored), None);
        assert_eq!(stored, untouched);
    }

    #[test]
    fn binding_table_selection_uses_pairfinal_pointers() {
        // pairfinal dword_7C4770 = dword_7C4724 = 8453889 (0x80FF01),
        // and &unk_7C47BC = 0x7C47BC.
        let primary = 8_453_889usize;
        let secondary = 8_453_889usize;
        let middle = 0x7c_47bcusize;
        assert_eq!(sub_4e0450(1, 0, primary, secondary, middle), secondary);
        assert_eq!(sub_4e0450(1, 1, primary, secondary, middle), middle);
        assert_eq!(sub_4e0450(1, 2, primary, secondary, middle), secondary);
        assert_eq!(sub_4e0450(0, 0, primary, secondary, middle), primary);
    }

    #[test]
    fn config_extraction_matches_pairfinal_zero_source_and_flag_bits() {
        // pairfinal bytes at 0x821575..0x821598 are all zero; dword_7C4CE8 = 0.
        let zero = ConfigSource162 {
            flags: 0,
            values: [0; 4],
            level: 0,
            key: 0,
            mode: 0,
            dword: 0,
            catalog: 0,
            dwords: [0; 5],
        };
        let (globals, returned) = sub_4e9e50(&zero, 0, |_| 0);
        assert_eq!(returned, 0);
        assert_eq!(globals.dword_7c4bf4, 0);
        assert_eq!(globals.dword_7c4d38, 0);
        assert_eq!(globals.dword_7c4d04, 0);
        assert_eq!(globals.dword_7c4cf4, 0);
        assert_eq!(globals.dword_7c4cfc, 0);
        assert_eq!(globals.dword_7c4cf8, 0);
        assert_eq!(globals.dword_7c4cf0, 0);

        let source = ConfigSource162 {
            flags: 0xaa,
            values: [11, 22, 33, 44],
            level: 1,
            key: 7,
            mode: 9,
            dword: 0xdead_beef,
            catalog: 5,
            dwords: [1, 2, 3, 4, 5],
        };
        let (globals, returned) = sub_4e9e50(&source, -3, |_| panic!("no lookup below 5"));
        assert_eq!(returned, 5);
        assert_eq!(globals.dword_7c4bf4, 11);
        assert_eq!(globals.dword_7c4ce4, 22);
        assert_eq!(globals.dword_7c4d38, 33);
        assert_eq!(globals.dword_7c4cec, 44);
        assert_eq!(globals.dword_7c4ce8, -3);
        assert_eq!(globals.dword_7c4d04, 1);
        assert_eq!(globals.dword_7c4d00, 9);
        assert_eq!(globals.dword_7c4d0c, 0);
        assert_eq!(globals.dword_7c4cf4, 1);
        assert_eq!(globals.dword_7c4cfc, 0);
        assert_eq!(globals.dword_7c4cf8, 1);
        assert_eq!(globals.dword_7c4cf0, 0);
        assert_eq!(globals.dword_7c4bf0, 0xdead_beef);
        assert_eq!(globals.dword_7c4c9c, 5);
        assert_eq!(globals.dword_7c4cb4, 1);
        assert_eq!(globals.dword_7c4cb8, 2);
        assert_eq!(globals.dword_7c4cbc, 3);
        assert_eq!(globals.dword_7c4cc0, 4);
        assert_eq!(globals.dword_7c4cc4, 5);

        let mut high_source = source;
        high_source.level = 5;
        let mut used_key = 0u8;
        let (high, returned) = sub_4e9e50(&high_source, 12, |key| {
            used_key = key;
            37
        });
        assert_eq!(used_key, 7);
        assert_eq!(high.dword_7c4d04, 42);
        assert_eq!(returned, 42);
        assert_eq!(high.dword_7c4ce8, 12);
    }

    #[test]
    fn status_codes_match_pairfinal() {
        // pairfinal dword_5BCFC4 = 1, byte_821B39 = 0, dword_821C48 = 0.
        assert_eq!(sub_4ec790(true, 0, 0), 0);
        assert_eq!(sub_4ec790(true, 0, -1), 20480);
        assert_eq!(sub_4ec790(true, 0, 1), 18432);
        assert_eq!(sub_4ec790(false, 0, -1), 0);
        assert_eq!(sub_4ec790(true, 1, 0), 13);
        assert_eq!(sub_4ec790(true, 2, 0), 0);
        assert_eq!(sub_4ec790(true, 3, 0), 13);

        // pairfinal byte_821C44 = 0.
        assert_eq!(sub_4ec810(0), 0);
        assert_eq!(sub_4ec810(1), 13);
        assert_eq!(sub_4ec810(2), 27);
        assert_eq!(sub_4ec810(0x10), 0);
        assert_eq!(sub_4ec810(0x11), 13);
        assert_eq!(sub_4ec810(0x12), 27);
    }

    #[test]
    fn name_lookup_scaled_chunk_and_free_list_use_pairfinal_data() {
        // pairfinal dword_661A60 = 8 and racer_info[0].name = "River".
        let names = ["River", "Rival", "B", "C", "D", "E", "F", "G"];
        assert_eq!(sub_4edae0(&names, Some("River")), 0);
        assert_eq!(sub_4edae0(&names, Some("G")), 7);
        assert_eq!(sub_4edae0(&names, Some("absent")), -1);
        assert_eq!(sub_4edae0(&names, None), -1);

        // pairfinal flt_59A374 = 0.5.
        let chunk = sub_4ed750([0, 7, 3], &[1.0, -2.0, 3.5], 0.5).unwrap();
        assert_eq!(chunk.header, [0, 7, 3]);
        assert_eq!(chunk.values, [0.5, -1.0, 1.75]);
        assert_eq!(sub_4ed750([1, 7, 3], &[1.0], 0.5), None);

        let nodes = [
            ListNode162 { next: Some(1) },
            ListNode162 { next: Some(2) },
            ListNode162 { next: None },
        ];
        let mut list = FreeList162 {
            head: Some(0),
            tail: Some(2),
            count: 3,
            ready: 0,
        };
        assert_eq!(sub_4e4f10(&mut list, &nodes), 3);
        assert_eq!(
            list,
            FreeList162 {
                head: None,
                tail: None,
                count: 0,
                ready: 1
            }
        );
    }

    #[test]
    fn point_scale_min_five_and_threshold_predicate_match_pairfinal() {
        // pairfinal flt_59A364 = 2.0, dbl_59A36C = 0.707106, flt_59A374 = 0.5.
        let scaled = sub_4f09d0(&[[0.0, 0.0, 0.0], [1.0, 2.0, 3.0]]);
        close(scaled[0].0, 0.5, 1e-6);
        close(scaled[0].1, 0.5, 1e-6);
        close(scaled[1].0, 0.7499997, 2e-5);
        close(scaled[1].1, 0.9999994, 2e-5);

        // pairfinal racer_info[0] body extents, racer0.speed_mps, brake_amount.
        let values = [0.99999994f32, 0.62909418, 2.2349999, 0.15806195, 0.0];
        assert_eq!(sub_4f52c0(values), 0.0);
        assert_eq!(sub_4f52c0([3.5, 1.25, 7.0, -2.5, 4.0]), -2.5);

        // pairfinal dbl_59A4BD = 0.1.
        let threshold = 0.1f64;
        assert!(sub_4f5320([0.05, 0.02, 0.03, 0.04, 0.5], threshold));
        assert!(!sub_4f5320([0.05, 0.02, 0.2, 0.04, 0.1], threshold));
        assert!(sub_4f5320([0.15806195, 0.0, 0.0, 0.0, 0.0], threshold));
        assert!(sub_4f5320([0.05, 0.2, 0.2, 0.05, 0.05], threshold));
        assert!(!sub_4f5320([0.05, 0.2, 0.2, 0.2, 0.05], threshold));
        assert!(!sub_4f5320([0.2, 0.2, 0.2, 0.2, 0.05], threshold));
    }

    #[test]
    fn init_state_membership_and_reset_match_decompile() {
        let init = sub_4f15a0(123);
        assert_eq!(init.dword_826518, 3);
        assert_eq!(init.dword_82651c, 2);
        assert_eq!(init.dword_7c4d40, 1);
        assert_eq!(init.dword_7c4bec, 4);
        assert_eq!(init.dword_823e00, 0);
        assert_eq!(init.byte_826544, 1);
        assert_eq!(init.words, [123, 0, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(init.dword_8244d4, 1);

        // pairfinal dword_823DFC = 0: empty first list, refresh supplies the id.
        assert!(sub_4f1720(7, &[], &[7]));
        assert!(sub_4f1720(7, &[7], &[]));
        assert!(!sub_4f1720(7, &[], &[8]));

        // pairfinal dword_82651C = 0 (not mode 2) and word_8264C2 = 0.
        let mut field40 = 49i32;
        assert!(sub_4f2540(true, true, false, &mut field40));
        assert_eq!(field40, 49);
        assert!(sub_4f2540(true, true, true, &mut field40));
        assert_eq!(field40, 0);
        field40 = 49;
        assert!(!sub_4f2540(false, true, true, &mut field40));
        assert!(!sub_4f2540(true, false, true, &mut field40));
        assert_eq!(field40, 49);

        // pairfinal byte_824448..+140 is 7 all-zero 20-byte slots.
        let mut slots = [[0u8; 20]; 7];
        let first = [0xabu8; 20];
        let second = [0xcdu8; 20];
        assert!(sub_4f2d50(&mut slots, true, &first));
        assert_eq!(slots[0], first);
        assert_eq!(slots[1], [0u8; 20]);
        assert!(sub_4f2d50(&mut slots, true, &second));
        assert_eq!(slots[1], second);
        let third = [0xefu8; 20];
        assert!(!sub_4f2d50(&mut slots, false, &third));
        assert!(slots.iter().all(|slot| *slot != third));

        let mut table = [Some(1u32), Some(2), Some(3), Some(4)];
        sub_4fb840(&mut table);
        assert_eq!(
            table,
            [
                Some(0x004f_b960),
                Some(0x004f_b8e0),
                None,
                Some(0x004f_b880)
            ]
        );
    }

    #[test]
    fn ui_confirm_and_time_sync_match_pairfinal_state() {
        // pairfinal dword_7C4BE4 = 0, dword_7C4BEC = 0, word_82650E = 0,
        // dword_82581C = 0 and keyboard scan bytes are zero.
        let mut word = 0u16;
        let mut dword = 0u32;
        assert!(!sub_4f7340(0, 0, false, &mut word, &mut dword));
        assert_eq!((word, dword), (0, 0));
        word = 1;
        assert!(sub_4f7340(0, 2, false, &mut word, &mut dword));
        assert_eq!((word, dword), (1, 1));
        word = 0;
        dword = 0;
        assert!(sub_4f7340(0, 2, true, &mut word, &mut dword));
        assert_eq!((word, dword), (1, 1));
        word = 0;
        dword = 0;
        assert!(sub_4f7340(2, 2, true, &mut word, &mut dword));
        assert_eq!((word, dword), (0, 1));

        // pairfinal word_82650C = 1 (online) and dword_9E6D54 = 4066.
        assert_eq!(sub_4fc620(true, 1, 4066, 0), SendAction162::SendPacket);
        assert_eq!(sub_4fc620(true, 0, 4066, 0), SendAction162::Ignore);
        assert_eq!(
            sub_4fc620(false, 0, 4066, 3938),
            SendAction162::SetWord(1000)
        );
        assert_eq!(sub_4fc620(false, 0, 4066, 4066), SendAction162::SetWord(1));
        assert_eq!(sub_4fc620(false, 0, 4066, 5000), SendAction162::SetWord(0));
    }

    #[test]
    fn name_and_racer_flag_collectors_match_pairfinal() {
        // pairfinal racer+504 holds 5,11,11,11,11,11,11,11; the dumped C
        // string at 0x7C4D64 is 52 69 76 65 72 00 ("River").
        let names = [
            "River", "Ace", "Bogey", "Scream", "Bully", "Gotcha", "Sleepy", "Wild 1",
        ];
        assert_eq!(names[0], "River");
        assert_eq!(names[1], "Ace");
        let dumped_name = [0x52u8, 0x69, 0x76, 0x65, 0x72, 0x00]; // "River\0"
        assert_eq!(sub_4a4ef0(&dumped_name), Some(dumped_name.to_vec()));
        assert_eq!(sub_4a4ef0(b"A\0"), Some(b"A\0".to_vec()));
        assert_eq!(sub_4a4ef0(b"River"), None);

        let flags = [5u8, 11, 11, 11, 11, 11, 11, 11];
        let racers: Vec<RacerFlag162> = flags
            .iter()
            .map(|&flag| RacerFlag162 {
                flags: flag,
                excluded: false,
            })
            .collect();
        assert_eq!(sub_4a4850(&racers), vec![0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(sub_4a4900(&racers), Vec::<usize>::new());
        let mut excluded = racers.clone();
        excluded[3].excluded = true;
        assert_eq!(sub_4a4850(&excluded), vec![0, 1, 2, 4, 5, 6, 7]);
    }

    #[test]
    fn speed_scale_and_slot_flags_match_pairfinal_values() {
        // pairfinal dword_7C3DC0 = 4, dword_7C3C10 = 0,
        // flt_597D83 = 3.5999999 and flt_597D87 = 2.23699.
        assert_eq!(sub_4a5090(0.15806195, 4, false), None);
        close(sub_4a5090(30.0, 4, false).unwrap(), 30.0 * 2.23699, 1e-4);
        close(
            sub_4a5090(30.0, 2, false).unwrap(),
            30.0 * 3.599_999_9,
            1e-4,
        );
        close(sub_4a5090(30.0, 4, true).unwrap(), 108.0, 1e-4);

        // pairfinal dword_7C4D04 = 2.
        let mut state = RacerSlotState162 {
            flags: 0,
            field200: 8,
            field204: 1,
            field92_nonzero: true,
            words: [9; 4],
        };
        sub_4b6820(&mut state, 2, || [1, 2, 3, 4]);
        assert_eq!(state.flags, 0);
        assert_eq!(state.words, [1, 2, 3, 4]);

        let mut no_work = RacerSlotState162 {
            flags: 0,
            field200: 8,
            field204: 0,
            field92_nonzero: false,
            words: [9; 4],
        };
        sub_4b6820(&mut no_work, 2, || panic!("fill must not run"));
        assert_eq!(no_work.flags, 8);
        assert_eq!(no_work.words, [0; 4]);

        let mut zero_gate = RacerSlotState162 {
            flags: 0,
            field200: 8,
            field204: 0,
            field92_nonzero: true,
            words: [9; 4],
        };
        sub_4b6820(&mut zero_gate, 0, || panic!("fill must not run"));
        assert_eq!(zero_gate.flags, 8);
        assert_eq!(zero_gate.words, [0; 4]);
    }

    #[test]
    fn config_record_resolution_and_binding_packet_match_pairfinal() {
        // pairfinal config struct at 0x7C3C04: header=6308, [974]=16, [975]=10,
        // [995]=6, [996]=0, [1088]=2.
        let mut links = RecordLinks162 {
            header: 6308,
            value_a: 0,
            id_a: 10,
            value_b: 0,
            id_b: 0,
            high: 2,
            value_c: 7,
        };
        assert!(sub_4c6cc0(&mut links, |id| match id {
            10 => Some(16),
            0 => Some(6),
            _ => None,
        }));
        assert_eq!((links.value_a, links.value_b, links.value_c), (16, 6, 7));
        let mut bad = links;
        bad.header = 0;
        assert!(!sub_4c6cc0(&mut bad, |_| Some(1)));

        let mut ids = RecordIds162 {
            header: 6308,
            id_a: 0,
            value_a: 16,
            id_b: 9,
            value_b: 6,
            high: 2,
            id_c: 0,
        };
        assert!(sub_4c6d80(&mut ids, |value| match value {
            16 => Some(10),
            6 => Some(0),
            _ => None,
        }));
        assert_eq!((ids.id_a, ids.id_b, ids.id_c), (10, 0, 0));
        let mut bad_ids = ids;
        bad_ids.header = 0;
        assert!(!sub_4c6d80(&mut bad_ids, |_| Some(1)));

        // pairfinal eight 28-dword entries at 0x7C3C04..:
        // (16,10),(1,7),(31,6),(16,10),(14,15),(6,0),(16,10),(31,6).
        let mut entries = [
            ConfigEntry162 { value: 16, id: 0 },
            ConfigEntry162 { value: 1, id: 0 },
            ConfigEntry162 { value: 31, id: 0 },
            ConfigEntry162 { value: 16, id: 0 },
            ConfigEntry162 { value: 14, id: 0 },
            ConfigEntry162 { value: 6, id: 0 },
            ConfigEntry162 { value: 16, id: 0 },
            ConfigEntry162 { value: 31, id: 0 },
        ];
        assert!(sub_4c6e30(6308, &mut entries, |value| match value {
            16 => 10,
            1 => 7,
            31 => 6,
            14 => 15,
            6 => 0,
            _ => -1,
        }));
        assert_eq!(
            entries.map(|entry| (entry.value, entry.id)),
            [
                (16, 10),
                (1, 7),
                (31, 6),
                (16, 10),
                (14, 15),
                (6, 0),
                (16, 10),
                (31, 6)
            ]
        );
        let mut kept = [ConfigEntry162 { value: 6, id: 500 }];
        assert!(sub_4c6e30(6308, &mut kept, |_| -1));
        assert_eq!(kept[0].id, 500);
        let mut rejected = [ConfigEntry162 { value: 6, id: 10 }];
        assert!(!sub_4c6e30(6308, &mut rejected, |_| -1));
        assert_eq!(rejected[0].id, 10);
        assert!(!sub_4c6e30(0, &mut rejected, |_| 5));

        // pairfinal dword_7C4770 = dword_7C4724 = 8453889 and 0x7C47BC.
        let primary = 8_453_889usize;
        let secondary = 8_453_889usize;
        let middle = 0x7c_47bcusize;
        let packet0 = sub_4e05d0(0, 1, primary, secondary, middle);
        assert_eq!(packet0.table, secondary);
        assert_eq!(packet0.slots[0], Some(0x0080_ff01));
        assert_eq!(packet0.slots[1], Some(0x007f_0001));
        assert_eq!(packet0.slots[2], Some(2));
        assert_eq!(packet0.slots[3], Some(258));
        assert_eq!(packet0.slots[4], Some(514));
        assert_eq!(packet0.slots[5], Some(1794));
        assert_eq!(packet0.slots[6], Some(1538));
        assert_eq!(packet0.slots[7], Some(770));
        assert_eq!(packet0.slots[8], Some(1026));
        assert_eq!(packet0.slots[9], None);
        assert_eq!(packet0.slots[10], Some(2306));
        assert_eq!(packet0.slots[11], Some(2050));
        assert_eq!(packet0.slots[12], Some(1282));

        let packet1 = sub_4e05d0(1, 1, primary, secondary, middle);
        assert_eq!(packet1.table, middle);
        assert_eq!(packet1.slots[0], Some(0x1080_ff01));
        assert_eq!(packet1.slots[2], Some(0x1000_0002));
        assert_eq!(packet1.slots[12], Some(0x1000_0502));
        let packet2 = sub_4e05d0(2, 0, primary, secondary, middle);
        assert_eq!(packet2.table, primary);
        assert_eq!(packet2.slots[2], Some(0x2000_0002));
    }

    #[test]
    fn serialization_and_network_reset_match_pairfinal() {
        let chunk = sub_4ed7f0(0x1234_5678, 3, &[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(chunk.size, 24);
        assert_eq!(chunk.header, [0, 0x1234_5678, 3]);
        assert_eq!(chunk.values, vec![1.0, 2.0, 3.0]);

        // pairfinal word_82650C=1, word_82650E=0, dword_826518=0,
        // dword_826566=0x10000 (high word 1) and word_826512=0.
        let reset = sub_4fb790(false, 9);
        assert_eq!(reset.high_word_826568, 1);
        assert_eq!(reset.word_82650c, 1);
        assert_eq!(reset.word_82650e, 0);
        assert_eq!(reset.dword_826518, 0);
        assert_eq!(reset.word_826512, 9);
        assert_eq!(reset.callback_calls, 8);
        assert_eq!(sub_4fb790(true, 9).word_826512, 0);
    }
}
