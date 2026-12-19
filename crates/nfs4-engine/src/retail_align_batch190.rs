//! Retail 4.50 alignment batch 190 (`0x00500000..0x00590000`).
//!
//! All functions here were still `untouched` in
//! `docs/data/function_inventory.json`, are non-library, non-thunk and have
//! Hex-Rays output under `re/decompiled/all/`.  Numeric constants tagged
//! "pairfinal" are read from the process-memory dump
//! `build/rdc/pairfinal.full.bin` (the range map in
//! `build/rdc/pairfinal.full.bin.ranges.json` maps virtual addresses to file
//! offsets); the virtual address of every global is kept next to its value.
//! Pure formulas and callback-driven logic carry their own value assertions.
//! No rendering metric is used anywhere.

// ---------------------------------------------------------------------------
// 0x0055C8A0 — three-word source record -> four-byte colour records
// ---------------------------------------------------------------------------

/// Per-byte transform emitted into each colour lane: `(v >> 4) | (v << 2)`
/// truncated to eight bits (decompiled `(v5 >> 4) | (4 * v5)` stored through
/// a `_BYTE *`).
#[inline]
pub const fn sub_55c8a0_lane(v: u32) -> u8 {
    ((v >> 4) | (v << 2)) as u8
}

/// `sub_55C8A0` loop body: writes `count` four-byte records starting at
/// `dst[4 * dst_index]` from `count` three-word records in `src`.
///
/// Each output record is, from low address to high address, the transformed
/// `src[2]`, `src[1]`, `src[0]`, then `0xFF`.  The decompiled function ends
/// with `return sub_55C610(&dword_9ED650, a1, count)`; that trailing call is
/// not modelled, so this row stays partial.  Returns the byte index one past
/// the last written byte (the value `i` at loop exit).
pub fn sub_55c8a0(dst: &mut [u8], dst_index: usize, src: &[u32], count: usize) -> usize {
    let mut i = dst_index * 4;
    for k in 0..count {
        let base = 3 * k;
        dst[i] = sub_55c8a0_lane(src[base + 2]);
        dst[i + 1] = sub_55c8a0_lane(src[base + 1]);
        dst[i + 2] = sub_55c8a0_lane(src[base]);
        dst[i + 3] = 0xFF;
        i += 4;
    }
    i
}

// ---------------------------------------------------------------------------
// 0x00573B40 — snapshot of 34 function pointers into a 35-dword record
// ---------------------------------------------------------------------------

/// pairfinal `dword_5C3D20` records have a stride of 35 dwords (`result =
/// 35 * a1`); the last dword of each record is left untouched.
pub const SUB_573B40_STRIDE: usize = 35;

/// The 34 source dwords read by `sub_573B40`, in write order.  Compare with
/// pairfinal `dword_5C3D18`, `dword_9E801C`, `dword_9E8020`, ... (addresses in
/// the test), e.g. the first entry is `0x71220000` and the last two are
/// `0x712913B0`, `0x71291430`.
pub const SUB_573B40_SOURCES: [u32; 34] = [
    0x71220000, 0x71291130, 0x712916D0, 0x71291670, 0x71291840, 0x712918F0, 0x712919D0, 0x71291A60,
    0x71291BB0, 0x71291B50, 0x71291CB0, 0x712211D0, 0x712914C0, 0x71291740, 0x71221380, 0x71291190,
    0x71221360, 0x71291960, 0x712916E0, 0x71291C40, 0x712917A0, 0x71291D20, 0x71221260, 0x71221280,
    0x712212E0, 0x71221320, 0x71221340, 0x71221300, 0x712211E0, 0x71221200, 0x71221240, 0x71291340,
    0x712913B0, 0x71291430,
];

/// `sub_573B40`: copies the 34 source dwords into the record at
/// `35 * (slot >= 8 ? 0 : slot)`, then returns that record's base index.
pub fn sub_573b40(table: &mut [u32], slot: u32, sources: &[u32; 34]) -> usize {
    let index = if slot >= 8 { 0usize } else { slot as usize };
    let base = index * SUB_573B40_STRIDE;
    table[base..base + 34].copy_from_slice(sources);
    base
}

// ---------------------------------------------------------------------------
// 0x00567F40 — four-stage feedback filter over four interleaved ring buffers
// ---------------------------------------------------------------------------

/// pairfinal ring lengths for the four channels, derived from
/// `dword_A1E2D0/A1E304` (channel 0), `A1E2D4/A1E308` (1),
/// `A1E2D8/A1E30C` (2) and `A1E2DC/A1E310` (3):
/// `(end - base) / 4` = `[2206, 1542, 1086, 756]`.
pub const SUB_567F40_DUMP_RING_LEN: [usize; 4] = [2206, 1542, 1086, 756];
/// pairfinal output positions `dword_A133B0..BC` minus each ring base in
/// floats: `[1493, 917, 239, 575]`.
pub const SUB_567F40_DUMP_OUT_POS: [usize; 4] = [1493, 917, 239, 575];
/// pairfinal input positions `dword_A1E2C0..CC` minus each ring base in
/// floats: `[1494, 918, 240, 576]` (always one float ahead of the output).
pub const SUB_567F40_DUMP_IN_POS: [usize; 4] = [1494, 918, 240, 576];
/// pairfinal `flt_5C7BA0..AC`: `0.5, 0.5, 0.6, 0.6` (`0x3f000000`,
/// `0x3f000000`, `0x3f19999a`, `0x3f19999a`).
pub const SUB_567F40_GAIN: [f32; 4] = [0.5, 0.5, 0.6, 0.6];
/// pairfinal `flt_5C7B84/94` and `flt_5C7B8C/9C`: `0.75, 0.25` for both
/// feedback terms; `flt_5C7B74` and `flt_5C7B7C` are zero at the snapshot.
pub const SUB_567F40_FB: [(f32, f32); 2] = [(0.75, 0.25), (0.75, 0.25)];

/// Mutable state of the retail filter chain (globals `dword_A133B0..BC`,
/// `dword_A1E2C0..CC`, `flt_A1E2F0..FC`, `flt_5C7B74`, `flt_5C7B7C`).
pub struct Sub567f40State {
    /// Four sample rings addressed by the base/end globals above.
    pub rings: [Vec<f32>; 4],
    /// Current output cursor (`dword_A133B0..BC`), as an index into `rings`.
    pub out_pos: [usize; 4],
    /// Current input cursor (`dword_A1E2C0..CC`).
    pub in_pos: [usize; 4],
    /// Per-channel one-step states `flt_A1E2F0..FC`.
    pub state: [f32; 4],
    /// Two cross-feedback states `flt_5C7B74`, `flt_5C7B7C`.
    pub feedback: [f32; 2],
}

impl Sub567f40State {
    /// Allocates four zeroed rings of the given lengths and zero cursors.
    pub fn new(lens: [usize; 4]) -> Self {
        Self {
            rings: [
                vec![0.0; lens[0]],
                vec![0.0; lens[1]],
                vec![0.0; lens[2]],
                vec![0.0; lens[3]],
            ],
            out_pos: [0; 4],
            in_pos: [0; 4],
            state: [0.0; 4],
            feedback: [0.0, 0.0],
        }
    }

    /// Rebuilds the cursor state captured in pairfinal.
    pub fn from_pairfinal_dump() -> Self {
        let mut state = Self::new(SUB_567F40_DUMP_RING_LEN);
        state.out_pos = SUB_567F40_DUMP_OUT_POS;
        state.in_pos = SUB_567F40_DUMP_IN_POS;
        state
    }

    /// Runs the filter over `samples` in place (`sub_567F40` writes its result
    /// to `*(a2 - 1)`, i.e. the caller's array element).
    pub fn run(&mut self, samples: &mut [f32]) {
        for sample in samples.iter_mut() {
            // Channel 0.
            let in_pos = sub_567f40_next(self.in_pos[0], self.rings[0].len());
            self.in_pos[0] = in_pos;
            let in_before = self.rings[0][in_pos];
            let out0 = *sample + self.state[0];
            let out_pos = sub_567f40_next(self.out_pos[0], self.rings[0].len());
            self.out_pos[0] = out_pos;
            self.rings[0][out_pos] = out0;
            self.state[0] = in_before * SUB_567F40_GAIN[0];
            let residual0 = self.rings[0][in_pos] - out0 * SUB_567F40_GAIN[0];

            // Channel 1.
            let in_pos = sub_567f40_next(self.in_pos[1], self.rings[1].len());
            self.in_pos[1] = in_pos;
            let in_before = self.rings[1][in_pos];
            let out1 = residual0 + self.state[1];
            let out_pos = sub_567f40_next(self.out_pos[1], self.rings[1].len());
            self.out_pos[1] = out_pos;
            self.rings[1][out_pos] = out1;
            self.state[1] = in_before * SUB_567F40_GAIN[1];
            let residual1 = self.rings[1][in_pos] - out1 * SUB_567F40_GAIN[1];
            let mixed1 = self.feedback[0] * SUB_567F40_FB[0].0 + residual1 * SUB_567F40_FB[0].1;
            self.feedback[0] = mixed1;

            // Channel 2.
            let in_pos = sub_567f40_next(self.in_pos[2], self.rings[2].len());
            self.in_pos[2] = in_pos;
            let in_before = self.rings[2][in_pos];
            let out2 = mixed1 + self.state[2];
            let out_pos = sub_567f40_next(self.out_pos[2], self.rings[2].len());
            self.out_pos[2] = out_pos;
            self.rings[2][out_pos] = out2;
            self.state[2] = in_before * SUB_567F40_GAIN[2];
            let residual2 = self.rings[2][in_pos] - out2 * SUB_567F40_GAIN[2];

            // Channel 3.
            let in_pos = sub_567f40_next(self.in_pos[3], self.rings[3].len());
            self.in_pos[3] = in_pos;
            let in_before = self.rings[3][in_pos];
            let out3 = residual2 + self.state[3];
            let out_pos = sub_567f40_next(self.out_pos[3], self.rings[3].len());
            self.out_pos[3] = out_pos;
            self.rings[3][out_pos] = out3;
            self.state[3] = in_before * SUB_567F40_GAIN[3];
            let residual3 = self.rings[3][in_pos] - out3 * SUB_567F40_GAIN[3];
            let mixed3 = self.feedback[1] * SUB_567F40_FB[1].0 + residual3 * SUB_567F40_FB[1].1;
            self.feedback[1] = mixed3;
            *sample = mixed3;
        }
    }
}

#[inline]
fn sub_567f40_next(pos: usize, len: usize) -> usize {
    if pos + 1 >= len {
        0
    } else {
        pos + 1
    }
}

// ---------------------------------------------------------------------------
// 0x00552CD0 — clamp 32 floats against a 2-D box, interpolating partners
// ---------------------------------------------------------------------------

/// `sub_552CD0`: `bounds` holds the four floats at `a1 + 208` (min x),
/// `+212` (max x), `+216` (min y), `+220` (max y) and `points` is the 32-float
/// array at `a2`.  The routine clips each corner coordinate and interpolates
/// the three partner entries that depend on it using plain `f32` arithmetic
/// (the decompiled comparisons promote both sides to `double` only for the
/// compare, which is mirrored here with `f64::from`).
pub fn sub_552cd0(bounds: &[f32; 4], points: &mut [f32; 32]) {
    let (min_x, max_x, min_y, max_y) = (
        f64::from(bounds[0]),
        f64::from(bounds[1]),
        f64::from(bounds[2]),
        f64::from(bounds[3]),
    );
    let min_x = min_x as f32;
    let max_x = max_x as f32;
    let min_y = min_y as f32;
    let max_y = max_y as f32;

    // Corner 0: (x0, y0), partner y0 is a2[6] from a2[14].
    if f64::from(points[0]) < f64::from(min_x) {
        points[6] =
            points[14] - (points[8] - min_x) / (points[8] - points[0]) * (points[14] - points[6]);
        points[0] = min_x;
    } else if f64::from(points[0]) > f64::from(max_x) {
        points[0] = max_x;
    }
    if f64::from(points[1]) < f64::from(min_y) {
        points[7] =
            points[31] - (points[25] - min_y) / (points[25] - points[1]) * (points[31] - points[7]);
        points[1] = min_y;
    } else if f64::from(points[1]) > f64::from(max_y) {
        points[1] = max_y;
    }
    if f64::from(points[8]) > f64::from(max_x) {
        points[14] =
            (max_x - points[0]) / (points[8] - points[0]) * (points[14] - points[6]) + points[6];
        points[8] = max_x;
    } else if f64::from(points[8]) < f64::from(min_x) {
        points[8] = min_x;
    }
    if f64::from(points[9]) < f64::from(min_y) {
        points[15] = points[23]
            - (points[17] - min_y) / (points[17] - points[9]) * (points[23] - points[15]);
        points[9] = min_y;
    } else if f64::from(points[9]) > f64::from(max_y) {
        points[9] = max_y;
    }
    if f64::from(points[16]) > f64::from(max_x) {
        points[22] = (max_x - points[24]) / (points[16] - points[24]) * (points[22] - points[30])
            + points[30];
        points[16] = max_x;
    } else if f64::from(points[16]) < f64::from(min_x) {
        points[16] = min_x;
    }
    if f64::from(points[17]) > f64::from(max_y) {
        points[23] =
            (max_y - points[9]) / (points[17] - points[9]) * (points[23] - points[15]) + points[15];
        points[17] = max_y;
    } else if f64::from(points[17]) < f64::from(min_y) {
        points[17] = min_y;
    }
    if f64::from(points[24]) < f64::from(min_x) {
        points[30] = points[22]
            - (points[16] - min_x) / (points[16] - points[24]) * (points[22] - points[30]);
        points[24] = min_x;
    } else if f64::from(points[24]) > f64::from(max_x) {
        points[24] = max_x;
    }
    if f64::from(points[25]) > f64::from(max_y) {
        points[31] =
            (max_y - points[1]) / (points[25] - points[1]) * (points[31] - points[7]) + points[7];
        points[25] = max_y;
    } else if f64::from(points[25]) < f64::from(min_y) {
        points[25] = min_y;
    }
}

// ---------------------------------------------------------------------------
// 0x0056AD80 / 0x0056AE10 / 0x0056AEF0 — block pool for key sequences
// ---------------------------------------------------------------------------

/// pairfinal pool size `dword_5C6CF4 = 0x3800` dwords; the snapshot base
/// `dword_5C6CF8 = 0x052E00A0` and end `dword_A11330 = 0x052EE0A0` satisfy
/// `end - base = 4 * 0x3800`.
pub const SUB_56AD80_DUMP_TOTAL_WORDS: usize = 0x3800;
/// pairfinal `dword_5C6CF8` (base of the 0x3800-dword pool).
pub const SUB_56AD80_DUMP_BASE: u32 = 0x052E_00A0;
/// pairfinal `dword_A11330` (end of the pool).
pub const SUB_56AD80_DUMP_END: u32 = 0x052E_E0A0;

/// `sub_56AD80`: if the pool is still empty, creates it and writes the first
/// block header (`size = total - 2`, `flag = 0`, payload zeroed).  Returns the
/// base index (the retail function returns the base pointer).
pub fn sub_56ad80(words: &mut Vec<u32>, total: usize) -> usize {
    if words.is_empty() {
        words.resize(total, 0);
        words[0] = (total as u32).wrapping_sub(2);
        words[1] = 0;
    }
    0
}

/// `sub_56AE10`: look up a cached sequence or split the first fitting free
/// block.  Keys are `a1, a1 + (a2 >> a4), ...`; a cached sequence is
/// recognised by `a1` at payload[0] and `a1 + (a2 >> a4)` at payload[1] and
/// increments the block's reference count.  Returns the payload index.
#[allow(clippy::too_many_arguments)]
pub fn sub_56ae10(
    words: &mut [u32],
    end: usize,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: u32,
) -> Option<usize> {
    let mut pos = 0usize;
    let mut free = None;
    while pos < end {
        let size = words[pos] as usize;
        if size >= a3 as usize {
            if words[pos + 1] != 0 {
                if words[pos + 2] as i32 == a1
                    && a1.wrapping_add(a2.wrapping_shr(a4)) == words[pos + 3] as i32
                {
                    words[pos + 1] = words[pos + 1].wrapping_add(1);
                    return Some(pos + 2);
                }
            } else if free.is_none() {
                free = Some(pos);
            }
        }
        pos += size + 2;
    }
    let free = free?;
    let old_size = words[free] as i32;
    let new_size = if old_size >= a3 + 8 {
        words[free + a3 as usize + 3] = 0;
        words[free + a3 as usize + 2] = (old_size - a3 - 2) as u32;
        a3
    } else {
        old_size
    };
    words[free] = new_size as u32;
    words[free + 1] = 1;
    let payload = free + 2;
    let mut key = a1;
    for i in 0..new_size as usize {
        words[payload + i] = key.wrapping_shr(a4) as u32;
        key = key.wrapping_add(a2);
    }
    Some(payload)
}

/// `sub_56AEF0`: release one reference on the block whose payload starts at
/// `payload`; when the count reaches zero, coalesce the next and previous
/// free blocks.  Returns the value the retail function returns (the block
/// header, or the merged size on the previous-block merge path).
pub fn sub_56aef0(words: &mut [u32], end: usize, payload: usize) -> usize {
    let block = payload - 2;
    let count = words[block + 1] - 1;
    words[block + 1] = count;
    if count != 0 {
        return block;
    }
    let mut pos = 0usize;
    let mut prev = None;
    while pos < block {
        prev = Some(pos);
        pos += words[pos] as usize + 2;
    }
    let next = block + words[block] as usize + 2;
    if next < end && words[next + 1] == 0 {
        let next_size = words[next] as usize;
        words[block] = words[block].wrapping_add(next_size as u32 + 2);
    }
    if let Some(prev) = prev {
        if words[prev + 1] == 0 {
            let merged = words[block] + 2;
            words[prev] = words[prev].wrapping_add(merged);
            return merged as usize;
        }
    }
    block
}

// ---------------------------------------------------------------------------
// 0x0054B630 — store one channel slot and notify 32 handles
// ---------------------------------------------------------------------------

/// `sub_54B630`: writes `a2` to `slots[4 * a1]`, calls the probe
/// (`sub_568570`); when it succeeds notifies handles `1..=32` through
/// `sub_568580(i, a1)` and returns 0, otherwise returns the probe result.
pub fn sub_54b630(
    slots: &mut [u32],
    a1: usize,
    a2: u32,
    probe: impl FnOnce() -> i32,
    mut notify: impl FnMut(usize, usize),
) -> i32 {
    slots[4 * a1] = a2;
    let result = probe();
    if result >= 0 {
        for i in 0..32usize {
            notify(i + 1, a1);
        }
        0
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// 0x0055E3A0 — install the modem callback
// ---------------------------------------------------------------------------

/// pairfinal `dword_5C6214 = 0x0055E340`.
pub const SUB_55E3A0_CALLBACK: u32 = 0x0055_E340;

/// `sub_55E3A0`: store the fixed callback `sub_55E340` into `dword_5C6214`.
pub fn sub_55e3a0(slot: &mut u32) {
    *slot = SUB_55E3A0_CALLBACK;
}

// ---------------------------------------------------------------------------
// 0x0055A9F0 — install five line-API callbacks
// ---------------------------------------------------------------------------

/// pairfinal values of `dword_5C685C`, `5C6864`, `5C6868`, `5C686C`,
/// `5C6860` in that order: `[0x00573D50, 0x00574090, 0x00574100, 0x00574140,
/// 0x00573DE0]`.
pub const SUB_55A9F0_DUMP: [u32; 5] = [0x573D50, 0x574090, 0x574100, 0x574140, 0x573DE0];

/// `sub_55A9F0`: writes the five callback addresses and returns 1.
pub fn sub_55a9f0(slots: &mut [u32; 5]) -> i32 {
    slots[0] = SUB_55A9F0_DUMP[0];
    slots[1] = SUB_55A9F0_DUMP[1];
    slots[2] = SUB_55A9F0_DUMP[2];
    slots[3] = SUB_55A9F0_DUMP[3];
    slots[4] = SUB_55A9F0_DUMP[4];
    1
}

// ---------------------------------------------------------------------------
// 0x0055E220 — scan a modem/AT string for the '|' separator
// ---------------------------------------------------------------------------

/// `sub_55E220`: walks the NUL-terminated string; if a `'|'` (124) is seen
/// returns 0, otherwise invokes the no-separator path (`sub_566D30`) through
/// the supplied closure and returns its value.
pub fn sub_55e220(scan: &[u8], no_separator: impl FnOnce() -> i32) -> i32 {
    let mut found = false;
    for &byte in scan {
        if byte == b'|' {
            found = true;
            break;
        }
        if byte == 0 {
            break;
        }
    }
    if found {
        0
    } else {
        no_separator()
    }
}

// ---------------------------------------------------------------------------
// 0x0055E8F0 / 0x0055F400 — indexed access to the modem name table
// ---------------------------------------------------------------------------

/// pairfinal `dword_5C5ECC = 0xFFFFFFFF` and the snapshot has
/// `dword_9EEB80 = 0`, `dword_9EEB64 = 0` (empty table after the populated
/// path is not resident).
pub const SUB_55E8F0_DUMP_SELECTED: u32 = 0xFFFF_FFFF;
/// pairfinal `dword_9EEB64` (entry count).
pub const SUB_55E8F0_DUMP_COUNT: u32 = 0;

/// `sub_55E8F0`: lazily fills the table through `populate` (`sub_55E930`) and
/// either selects `table[a1][0]` (return `Some`) or returns 0.  `count` is the
/// retail `dword_9EEB64`.
pub fn sub_55e8f0(
    table: &mut Option<Vec<[u32; 2]>>,
    count: &mut u32,
    index: i32,
    populate: impl FnOnce() -> Vec<[u32; 2]>,
) -> Option<u32> {
    if table.is_none() {
        let entries = populate();
        *count = entries.len() as u32;
        *table = Some(entries);
    }
    if index < 0 || index as u32 >= *count {
        return None;
    }
    table.as_ref().map(|entries| entries[index as usize][0])
}

/// `sub_55F400`: same lazy table access but returns `table[a1][1]`.
pub fn sub_55f400(
    table: &mut Option<Vec<[u32; 2]>>,
    count: &mut u32,
    index: i32,
    populate: impl FnOnce() -> Vec<[u32; 2]>,
) -> Option<u32> {
    if table.is_none() {
        let entries = populate();
        *count = entries.len() as u32;
        *table = Some(entries);
    }
    if index < 0 || index as u32 >= *count {
        return None;
    }
    table.as_ref().map(|entries| entries[index as usize][1])
}

// ---------------------------------------------------------------------------
// 0x00510DF0 — three-way gate around sub_43C490(0) and dword_7C3D80
// ---------------------------------------------------------------------------

/// `sub_510DF0`: returns 0 when the selector is 1 or `dword_828FDC` is set,
/// returns 0 when the probe (`sub_43C490(0)`) returns 0, else returns
/// `dword_7C3D80 != 0`.  pairfinal snapshot has `7C4BEC=0`, `828FDC=0`,
/// `7C3D80=1`.
pub fn sub_510df0(selector: i32, gate: i32, probe: impl FnOnce() -> i32, result_flag: i32) -> i32 {
    if selector == 1 || gate != 0 {
        return 0;
    }
    if probe() == 0 {
        return 0;
    }
    i32::from(result_flag != 0)
}

// ---------------------------------------------------------------------------
// 0x00576E30 — linked-list lookup with a reference-count short circuit
// ---------------------------------------------------------------------------

/// The two dwords of the object passed to `sub_576E30`: `[0]` is masked with
/// `0x7F` and `[1]` is the signed reference count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub576e30Link {
    /// `*(a1 + 4)`.
    pub key: u32,
    /// `*(a1 + 8)`.
    pub remaining: i32,
}

/// `sub_576E30`: returns true for a null link, decrements the count and
/// returns true when the old count was positive, otherwise asks `notify`
/// (`sub_576DA0(a2, key & 0x7F)`).  Short-circuiting is preserved: `notify`
/// is only called on the decrement-to-<=0 path.
pub fn sub_576e30(
    link: Option<&mut Sub576e30Link>,
    a2: i32,
    notify: impl FnOnce(i32, u32) -> bool,
) -> bool {
    let Some(link) = link else {
        return true;
    };
    let old = link.remaining;
    link.remaining = old.wrapping_sub(1);
    if old > 0 {
        return true;
    }
    notify(a2, link.key & 0x7F)
}

// ---------------------------------------------------------------------------
// 0x0056FC50 / 0x0056FC80 — table-entry comparison predicates
// ---------------------------------------------------------------------------

/// The fields of the object at `a2` read by `sub_56FC50` / `sub_56FC80`:
/// `[0]` dword at +0, `[8]` dword at +8 and the byte at +12.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub56fcEntry {
    /// `*(u32 *)(a2 + 0)`.
    pub flags: u32,
    /// `*(u32 *)(a2 + 8)`.
    pub handle: u32,
    /// `*(u8 *)(a2 + 12)`.
    pub generation: u8,
}

/// `sub_56FC50`: returns 1 when the entry's byte at +12 differs from
/// `expected` (`**(_BYTE **)(a1 + 28)`), or when `verify(handle, handle)`
/// returns non-zero; otherwise 0.
pub fn sub_56fc50(
    expected: u8,
    entry: &Sub56fcEntry,
    mut verify: impl FnMut(u32, u32) -> i32,
) -> i32 {
    if entry.generation != expected {
        return 1;
    }
    if verify(entry.handle, entry.handle) != 0 {
        1
    } else {
        0
    }
}

/// `sub_56FC80`: when `flags == 0` only the generation byte is compared;
/// otherwise the generation must match and `verify(handle, flags)` must be
/// non-zero.
pub fn sub_56fc80(
    expected: u8,
    entry: &Sub56fcEntry,
    mut verify: impl FnMut(u32, u32) -> i32,
) -> bool {
    if entry.flags == 0 {
        return entry.generation == expected;
    }
    entry.generation == expected && verify(entry.handle, entry.flags) != 0
}

// ---------------------------------------------------------------------------
// 0x0056CBA0 / 0x0056CD40 — 16-entry palette ramp generation
// ---------------------------------------------------------------------------

/// `sub_56CBA0`: the 16 ramp entries are `sub_56CA50(seed, i, 15 - i, shade)`
/// for `i = 0..16`; when the high byte of `shade` is zero the shade falls
/// back to `seed & 0x00FFFFFF`.
pub fn sub_56cba0(
    out: &mut [u32; 16],
    seed: u32,
    mut shade: u32,
    mut ramp: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    if shade & 0xFF00_0000 == 0 {
        shade = seed & 0x00FF_FFFF;
    }
    let mut v3 = 15u32;
    let mut result = 0;
    for (i, slot) in out.iter_mut().enumerate() {
        result = ramp(seed, i as u32, v3, shade);
        *slot = result;
        v3 = v3.wrapping_sub(1);
    }
    result
}

/// `sub_56CD40`: first 8 entries use `sub_56CA50(shade4, 8..1, 0..7, shade3)`,
/// the next 8 use `sub_56CA50(shade3, 7..0, 0..7, shade2)`; when the high
/// byte of `shade4` is zero it falls back to `shade3 & 0x00FFFFFF`.
pub fn sub_56cd40(
    out: &mut [u32; 16],
    shade2: u32,
    shade3: u32,
    mut shade4: u32,
    mut ramp: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    if shade4 & 0xFF00_0000 == 0 {
        shade4 = shade3 & 0x00FF_FFFF;
    }
    let mut v5 = 8u32;
    let mut result = 0;
    for i in 0..8usize {
        result = ramp(shade4, v5, i as u32, shade3);
        out[i] = result;
        v5 = v5.wrapping_sub(1);
    }
    let mut v8 = 7u32;
    for i in 0..8usize {
        result = ramp(shade3, v8, i as u32, shade2);
        out[8 + i] = result;
        v8 = v8.wrapping_sub(1);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0056C790 / 0x0056C7B0 / 0x0056C7B0 helpers / 0x005732D0
// ---------------------------------------------------------------------------

/// `sub_56C790`: forwards `(a1, a2, 1, 0)` to `sub_56C3A0`.
pub fn sub_56c790(a1: u32, a2: u32, dispatch: impl FnOnce(u32, u32, i32, i32) -> u32) -> u32 {
    dispatch(a1, a2, 1, 0)
}

/// `sub_56C7B0`: maps `a2` through `sub_56AD10` first, then forwards the
/// mapped value to `sub_56C3A0` with flags `(1, 0)`.
pub fn sub_56c7b0(
    a1: u32,
    a2: u32,
    map: impl FnOnce(u32) -> u32,
    dispatch: impl FnOnce(u32, u32, i32, i32) -> u32,
) -> u32 {
    let mapped = map(a2);
    dispatch(a1, mapped, 1, 0)
}

/// `sub_5732D0`: returns true when the probe (`sub_560530(a1, 0, a2)`) is 0.
pub fn sub_5732d0(a1: u32, a2: u32, probe: impl FnOnce(u32, u8, u32) -> i32) -> bool {
    probe(a1, 0, a2) == 0
}

// ---------------------------------------------------------------------------
// 0x005245D0 — scan standings rows for a larger key
// ---------------------------------------------------------------------------

/// `sub_5245D0`: walks `dword_7C4D48` rows (key at `dword_87E438[32*i]`);
/// skips row `excluded` (`dword_7C4D24`) and returns `hit()` when
/// `current < key`, else the row count.  pairfinal has count 1, excluded 0,
/// current 558 and row 0 key 0, so the snapshot returns 1 without a hit.
pub fn sub_5245d0(
    keys: &[i32],
    current: i32,
    excluded: usize,
    mut hit: impl FnMut() -> i32,
) -> i32 {
    for (i, &key) in keys.iter().enumerate() {
        if i != excluded && current < key {
            return hit();
        }
    }
    keys.len() as i32
}

// ---------------------------------------------------------------------------
// 0x0052A550 — indexed record lookup forwarded to sub_52A5A0
// ---------------------------------------------------------------------------

/// `sub_52A550`: calls `sub_52A5A0(a2, dword_8981F8[58 * a1], a1)`.
pub fn sub_52a550(
    a1: usize,
    a2: u32,
    table: &[u32],
    mut call: impl FnMut(u32, u32, usize) -> i32,
) -> i32 {
    call(table[58 * a1], a2, a1)
}

// ---------------------------------------------------------------------------
// 0x00517450 / 0x0053B030 / 0x00515880 — tiny predicate wrappers
// ---------------------------------------------------------------------------

/// `sub_517450`: `sub_4E5530(&dword_8535E0) == 0`.  pairfinal `dword_8535E0`
/// is 0, so the real snapshot predicate is true.
pub fn sub_517450(probe: impl FnOnce() -> i32) -> bool {
    probe() == 0
}

/// `sub_53B030`: `sub_4E5530(&unk_8AF090) == 0`.
pub fn sub_53b030(probe: impl FnOnce() -> i32) -> bool {
    probe() == 0
}

/// `sub_515880`: `sub_4E5560(&dword_852758) == 0` (pairfinal `dword_852758`
/// is 0).
pub fn sub_515880(probe: impl FnOnce() -> i32) -> bool {
    probe() == 0
}

// ---------------------------------------------------------------------------
// 0x00510CD0 — pick one of two callbacks and overwrite the record with a
// constant qword
// ---------------------------------------------------------------------------

/// `sub_510CD0`: if `dword_8287C8` (pairfinal 1) is non-zero calls
/// `sub_46C970(a1, record[0], record[1])`, else `sub_523520(a3)`; always
/// overwrites `record` with `qword_829058` (pairfinal 0) and returns the
/// callback result.
#[allow(clippy::too_many_arguments)]
pub fn sub_510cd0(
    mode: bool,
    a1: u32,
    a3: i32,
    record: &mut [u32; 2],
    qword: u64,
    mut first: impl FnMut(u32, u32, u32) -> i32,
    mut second: impl FnMut(i32) -> i32,
) -> i32 {
    let result = if mode {
        first(a1, record[0], record[1])
    } else {
        second(a3)
    };
    record[0] = qword as u32;
    record[1] = (qword >> 32) as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x005521C0 — signed deadline comparison
// ---------------------------------------------------------------------------

/// `sub_5521C0`: returns `(probe() - offset) >= 0` using 32-bit wrapping
/// arithmetic (pairfinal `dword_5C4458 = 0`).
pub fn sub_5521c0(probe: impl FnOnce() -> i32, offset: i32) -> bool {
    probe().wrapping_sub(offset) >= 0
}

// ---------------------------------------------------------------------------
// 0x0055EFB0 — hang up an open line device
// ---------------------------------------------------------------------------

/// `sub_55EFB0`: when `dword_9EEB74` is non-zero calls
/// `sub_58A50E(handle, 0, 0)` and installs the "Hangup line drop" message
/// pointer; returns the call result.  The no-handle path has no defined
/// return value in the decompilation, so it is represented as `None`.  The
/// message-pointer store is an external string constant and is not modelled.
pub fn sub_55efb0(handle: u32, terminate: impl FnOnce(u32, u32, u32) -> i32) -> Option<i32> {
    if handle == 0 {
        None
    } else {
        Some(terminate(handle, 0, 0))
    }
}

// ---------------------------------------------------------------------------
// 0x00510D90 / 0x00510DC0 — tail calls to sub_51A360
// ---------------------------------------------------------------------------

/// `sub_510D90`: direct tail call to `sub_51A360`.
pub fn sub_510d90(probe: impl FnOnce() -> i32) -> i32 {
    probe()
}

/// `sub_510DC0`: direct tail call to `sub_51A360`.
pub fn sub_510dc0(probe: impl FnOnce() -> i32) -> i32 {
    probe()
}

// ---------------------------------------------------------------------------
// 0x0056B7C0 / 0x0056BE20 / 0x0056BAD0 / 0x00576570 — scaled copies built on
// sub_548660
// ---------------------------------------------------------------------------

/// `sub_56B7C0`: copies `2 * a4` bytes from `src` to `dst` through the
/// `sub_548660` memmove convention and returns its result.  `opaque` is the
/// third argument (`a3`) passed through to the non-overlapping CRT path.
pub fn sub_56b7c0(
    buf: &mut [u8],
    dst: usize,
    src: usize,
    opaque: usize,
    a4: usize,
    crt: impl FnOnce(usize) -> usize,
) -> usize {
    sub_548660_like(buf, dst, src, opaque, 2 * a4, crt)
}

/// `sub_56BE20`: same convention with a `4 * a4` byte length.
pub fn sub_56be20(
    buf: &mut [u8],
    dst: usize,
    src: usize,
    opaque: usize,
    a4: usize,
    crt: impl FnOnce(usize) -> usize,
) -> usize {
    sub_548660_like(buf, dst, src, opaque, 4 * a4, crt)
}

/// `sub_56BAD0`: `sub_548660(a1, a2, a1, 3 * a3)` — `3 * a3` bytes from
/// `src` to `dst`, with `dst` also used as the opaque third argument.
pub fn sub_56bad0(
    buf: &mut [u8],
    dst: usize,
    src: usize,
    a3: usize,
    crt: impl FnOnce(usize) -> usize,
) -> usize {
    sub_548660_like(buf, dst, src, dst, 3 * a3, crt)
}

/// Models the observable behaviour of `sub_548660`: when the source range
/// overlaps the destination from above, copies backwards and returns
/// `dst + len`; otherwise delegates the return value to the CRT memcpy path
/// (the bytes are copied in both paths).
fn sub_548660_like(
    buf: &mut [u8],
    dst: usize,
    src: usize,
    opaque: usize,
    len: usize,
    crt: impl FnOnce(usize) -> usize,
) -> usize {
    buf.copy_within(src..src + len, dst);
    if src <= dst || src >= dst + len {
        crt(opaque)
    } else {
        dst + len
    }
}

/// pairfinal `dword_5C7BC0 = 0x13121110` etc. are the arguments used by the
/// callers of the scaled copies; the helper itself takes them as parameters.
pub const SUB_56CAD0_DUMP_SEED: u32 = 0x1312_1110;

/// `sub_576570`: writes the two-byte header `0xFE, a2 & 0xFF` and copies
/// `a2` bytes from `&block[4]` to `dst`, returning the `sub_548660` result.
pub fn sub_576570(
    block: &mut [u8],
    dst: &mut [u8],
    a2: usize,
    crt: impl FnOnce(usize) -> usize,
) -> usize {
    block[0] = 0xFE;
    block[1] = a2 as u8;
    // The retail call is sub_548660(dst, block + 4, a2, a2); the two buffers
    // are disjoint here, so the non-overlap CRT path is taken.
    dst[..a2].copy_from_slice(&block[4..4 + a2]);
    crt(a2)
}

// ---------------------------------------------------------------------------
// 0x005699A0 / 0x005699A8 — indirect call helpers
// ---------------------------------------------------------------------------

/// `sub_5699A0`: invokes the function pointer at `*a1`.
pub fn sub_5699a0(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_5699A8`: invokes the function pointer stored at `a2 + 4` (the
/// pointer target is supplied as the closure).
pub fn sub_5699a8(call: impl FnOnce() -> i32) -> i32 {
    call()
}

// ---------------------------------------------------------------------------
// 0x00566D30 — subtract 64 from a non-zero result
// ---------------------------------------------------------------------------

/// `sub_566D30`: `result = sub_566C50(a1, a2); if result != 0 { result -= 64 }`.
pub fn sub_566d30(probe: impl FnOnce() -> i32) -> i32 {
    let result = probe();
    if result != 0 {
        result - 64
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// 0x005727D8 — conditional free
// ---------------------------------------------------------------------------

/// `sub_5727D8`: passes a non-zero value to `nfree_` and returns its result
/// (the retail return is the `nfree_` return value); zero is returned as-is
/// without calling the deallocator.
pub fn sub_5727d8(value: u32, free: impl FnOnce(u32) -> u32) -> u32 {
    if value != 0 {
        free(value)
    } else {
        value
    }
}

// ---------------------------------------------------------------------------
// 0x005805A0 — call the optional service callback only for service 2
// ---------------------------------------------------------------------------

/// pairfinal `off_5C5974 = 0x0055AF80` (non-null).
pub const SUB_5805A0_DUMP_CALLBACK: u32 = 0x0055_AF80;

/// `sub_5805A0`: when `a1 == 2` and the optional callback exists, calls it.
/// Returns whether the callback was invoked.
pub fn sub_5805a0(a1: i32, callback_present: bool, mut callback: impl FnMut()) -> bool {
    if a1 == 2 && callback_present {
        callback();
        true
    } else {
        false
    }
}

// ---------------------------------------------------------------------------
// 0x0054AFF0 — sweep 3200 slots starting at 100
// ---------------------------------------------------------------------------

/// `sub_54AFF0`: calls `sub_54B010(this, i + 100)` for `i = 0..3200` and
/// returns the result of the last call.
pub fn sub_54aff0(mut call: impl FnMut(usize) -> i32) -> i32 {
    let mut result = 0;
    for i in 0..3200usize {
        result = call(i + 100);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00525FD0 / 0x00526550 — register an audio channel
// ---------------------------------------------------------------------------

/// Fields written by `sub_525FD0` / `sub_526550`: `dword_87F334` (result of
/// `sub_42E290`), `dword_87F338` (enabled flag) and `dword_87F33C`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub525fd0State {
    /// `dword_87F334`.
    pub result: i32,
    /// `dword_87F338`.
    pub enabled: i32,
    /// `dword_87F33C`.
    pub channel: i32,
}

/// `sub_525FD0`: calls `sub_42E290(table, a1, 127, 64)` with the low byte of
/// `dword_87F34C`, stores the result in `dword_87F334`, sets `dword_87F338=1`
/// and `dword_87F33C=a1`, and returns `a1`.
pub fn sub_525fd0(
    state: &mut Sub525fd0State,
    a1: i32,
    table_byte: u8,
    configure: impl FnOnce(u8, i32, i32, i32) -> i32,
) -> i32 {
    let result = configure(table_byte, a1, 127, 64);
    state.result = result;
    state.enabled = 1;
    state.channel = a1;
    a1
}

/// `sub_526550`: index `a1 + 16 * a2`; table byte is `dword_5CF0A4` (pairfinal
/// 1) when `a1 <= 4` else `dword_5CF0B0` (pairfinal 2).  Stores the
/// `sub_42E290` result in `dword_87F334` and returns it.
pub fn sub_526550(
    state: &mut Sub525fd0State,
    a1: i32,
    a2: i32,
    table_low: u8,
    table_high: u8,
    configure: impl FnOnce(u8, i32, i32, i32) -> i32,
) -> i32 {
    let index = a1 + 16 * a2;
    let table_byte = if a1 <= 4 { table_low } else { table_high };
    let result = configure(table_byte, index, 127, 64);
    state.result = result;
    result
}

// ---------------------------------------------------------------------------
// 0x0052C380 — probe the first audio driver row
// ---------------------------------------------------------------------------

/// `sub_52C380`: `sub_4A5A30(0, 0, 0, 0, 16, 1) != 0`.
pub fn sub_52c380(probe: impl FnOnce() -> bool) -> bool {
    probe()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_55c8a0_packs_three_words_into_four_byte_records() {
        let src = [0x12u32, 0x34, 0x56, 0xAB, 0xCD, 0xEF];
        let mut dst = [0u8; 16];
        let end = sub_55c8a0(&mut dst, 1, &src, 2);
        assert_eq!(end, 12);
        assert_eq!(&dst[0..4], &[0, 0, 0, 0]);
        assert_eq!(&dst[4..8], &[0x5D, 0xD3, 0x49, 0xFF]);
        assert_eq!(&dst[8..12], &[0xBE, 0x3C, 0xAE, 0xFF]);
        assert_eq!(&dst[12..16], &[0, 0, 0, 0]);
        assert_eq!(sub_55c8a0_lane(0xAB), 0xAE);
    }

    #[test]
    fn sub_573b40_copies_dump_snapshot_sources_with_35_dword_stride() {
        // pairfinal sources, read from dword_5C3D18 / dword_9E801C ... .
        let sources = SUB_573B40_SOURCES;
        assert_eq!(sources[0], 0x7122_0000);
        assert_eq!(sources[1], 0x7129_1130);
        assert_eq!(sources[2], 0x7129_16D0);
        assert_eq!(sources[33], 0x7129_1430);
        let mut table = [0u32; 280];
        assert_eq!(sub_573b40(&mut table, 3, &sources), 105);
        assert_eq!(&table[105..105 + 34], &sources[..]);
        assert_eq!(table[105 + 34], 0);
        assert_eq!(sub_573b40(&mut table, 8, &sources), 0);
        assert_eq!(&table[0..34], &sources[..]);
        // pairfinal dword_5C3D20 is all zero in the snapshot (the function
        // had not run yet); only the constant layout is asserted here.
    }

    #[test]
    fn sub_567f40_matches_pairfinal_ring_layout_and_first_step() {
        let mut state = Sub567f40State::from_pairfinal_dump();
        assert_eq!(state.rings[0].len(), 2206);
        assert_eq!(state.rings[1].len(), 1542);
        assert_eq!(state.rings[2].len(), 1086);
        assert_eq!(state.rings[3].len(), 756);
        assert_eq!(state.out_pos, [1493, 917, 239, 575]);
        assert_eq!(state.in_pos, [1494, 918, 240, 576]);
        let mut samples = [1.0f32];
        state.run(&mut samples);
        assert_eq!(state.out_pos, [1494, 918, 240, 576]);
        assert_eq!(state.in_pos, [1495, 919, 241, 577]);
        assert_eq!(state.rings[0][1494], 1.0);
        assert_eq!(state.rings[1][918], -0.5);
        assert!((state.rings[2][240] - 0.0625).abs() < 1e-7);
        assert!((state.rings[3][576] + 0.0375).abs() < 1e-7);
        assert!((samples[0] - 0.005625).abs() < 1e-7);
        assert!((state.feedback[0] - 0.0625).abs() < 1e-7);
        assert!((state.feedback[1] - 0.005625).abs() < 1e-7);

        // Second sample with the same input: the feedback state participates.
        let mut samples = [1.0f32];
        state.run(&mut samples);
        assert!((samples[0] - 0.0140625).abs() < 1e-7);
        assert_eq!(state.out_pos, [1495, 919, 241, 577]);
    }

    #[test]
    fn sub_567f40_wraps_cursors_at_ring_end() {
        let mut state = Sub567f40State::new([2, 2, 2, 2]);
        state.out_pos = [1, 1, 1, 1];
        state.in_pos = [0, 0, 0, 0];
        let mut samples = [0.0f32];
        state.run(&mut samples);
        assert_eq!(state.out_pos, [0, 0, 0, 0]);
        assert_eq!(state.in_pos, [1, 1, 1, 1]);
    }

    fn sub_552cd0_inside() -> [f32; 32] {
        [5.0f32; 32]
    }

    #[test]
    fn sub_552cd0_leaves_interior_points_untouched() {
        let bounds = [0.0f32, 10.0, 0.0, 10.0];
        let mut points = sub_552cd0_inside();
        let before = points;
        sub_552cd0(&bounds, &mut points);
        assert_eq!(points, before);
    }

    #[test]
    fn sub_552cd0_clips_and_interpolates_all_eight_blocks() {
        let bounds = [0.0f32, 10.0, 0.0, 10.0];

        // Block 0: x0 below min -> partner a2[6] from a2[14], then x-end block
        // uses the new x0.
        let mut p = sub_552cd0_inside();
        p[0] = -5.0;
        p[8] = 20.0;
        p[14] = 15.0;
        p[6] = 5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[0], 0.0);
        assert_eq!(p[6], 7.0);
        assert_eq!(p[8], 10.0);
        assert_eq!(p[14], 11.0);

        // Block 0 upper clamp only.
        let mut p = sub_552cd0_inside();
        p[0] = 15.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[0], 10.0);
        assert_eq!(p[6], 5.0);

        // Block 2: x8 below min -> plain clamp; x8 above max -> interpolate a14.
        let mut p = sub_552cd0_inside();
        p[8] = -5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[8], 0.0);
        assert_eq!(p[14], 5.0);
        let mut p = sub_552cd0_inside();
        p[0] = 0.0;
        p[8] = 20.0;
        p[14] = 15.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[8], 10.0);
        assert_eq!(p[14], 10.0);

        // Block 1: y0 below min -> partner a2[7] from a2[31].
        let mut p = sub_552cd0_inside();
        p[1] = -5.0;
        p[25] = 20.0;
        p[31] = 15.0;
        p[7] = 5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[1], 0.0);
        assert_eq!(p[7], 7.0);
        assert_eq!(p[25], 10.0);
        assert_eq!(p[31], 11.0);
        // Block 1 upper clamp only.
        let mut p = sub_552cd0_inside();
        p[1] = 15.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[1], 10.0);

        // Block 3: y9 below min -> interpolate a2[15] from a2[23]; above max -> clamp.
        let mut p = sub_552cd0_inside();
        p[9] = -5.0;
        p[17] = 20.0;
        p[23] = 15.0;
        p[15] = 5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[9], 0.0);
        assert_eq!(p[15], 7.0);
        assert_eq!(p[17], 10.0);
        assert_eq!(p[23], 11.0);
        let mut p = sub_552cd0_inside();
        p[9] = 15.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[9], 10.0);
        assert_eq!(p[15], 5.0);

        // Block 4: x16 above max -> partner a2[22] from a2[24]/a2[30].
        let mut p = sub_552cd0_inside();
        p[16] = 20.0;
        p[24] = 5.0;
        p[22] = 15.0;
        p[30] = 5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[16], 10.0);
        assert!((p[22] - (25.0 / 3.0)).abs() < 1e-5);
        // Block 4 lower clamp only.
        let mut p = sub_552cd0_inside();
        p[16] = -5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[16], 0.0);

        // Block 5: y17 above max -> interpolate a2[23]; below min -> clamp.
        let mut p = sub_552cd0_inside();
        p[17] = 20.0;
        p[9] = 5.0;
        p[23] = 15.0;
        p[15] = 5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[17], 10.0);
        assert!((p[23] - (25.0 / 3.0)).abs() < 1e-5);
        let mut p = sub_552cd0_inside();
        p[17] = -5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[17], 0.0);
        assert_eq!(p[23], 5.0);

        // Block 6: x24 below min -> interpolate a2[30]; above max -> clamp.
        let mut p = sub_552cd0_inside();
        p[24] = -5.0;
        p[16] = 5.0;
        p[22] = 15.0;
        p[30] = 5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[24], 0.0);
        assert_eq!(p[30], 10.0);
        let mut p = sub_552cd0_inside();
        p[24] = 15.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[24], 10.0);

        // Block 7: y25 above max -> interpolate a2[31]; below min -> clamp.
        let mut p = sub_552cd0_inside();
        p[25] = 20.0;
        p[1] = 5.0;
        p[31] = 15.0;
        p[7] = 5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[25], 10.0);
        assert!((p[31] - (25.0 / 3.0)).abs() < 1e-5);
        let mut p = sub_552cd0_inside();
        p[25] = -5.0;
        sub_552cd0(&bounds, &mut p);
        assert_eq!(p[25], 0.0);
    }

    #[test]
    fn sub_56ad80_initial_pool_header_matches_pairfinal_layout() {
        assert_eq!(SUB_56AD80_DUMP_END - SUB_56AD80_DUMP_BASE, 4 * 0x3800);
        let mut words = Vec::new();
        assert_eq!(sub_56ad80(&mut words, SUB_56AD80_DUMP_TOTAL_WORDS), 0);
        assert_eq!(words.len(), 0x3800);
        assert_eq!(words[0], 0x3800 - 2);
        assert_eq!(words[1], 0);
        assert_eq!(&words[2..10], &[0, 0, 0, 0, 0, 0, 0, 0]);
        // Already initialised: the function returns the base without
        // overwriting the live header.
        words[0] = 0x1E0;
        words[1] = 2;
        assert_eq!(sub_56ad80(&mut words, 0x8000), 0);
        assert_eq!(words[0], 0x1E0);
        assert_eq!(words[1], 2);
    }

    #[test]
    fn sub_56ae10_recreates_pairfinal_first_block_payload() {
        let mut words = Vec::new();
        sub_56ad80(&mut words, SUB_56AD80_DUMP_TOTAL_WORDS);
        let end = 0x3800;
        assert_eq!(sub_56ae10(&mut words, end, 0, 0x500, 0x1E0, 0), Some(2));
        assert_eq!(words[0], 0x1E0);
        assert_eq!(words[1], 1);
        let first_payload = [0u32, 0x500, 0xA00, 0xF00, 0x1400, 0x1900, 0x1E00, 0x2300];
        assert_eq!(&words[2..10], &first_payload);
        assert_eq!(words[481], 0x95B00);
        assert_eq!(words[482], 0x361C);
        assert_eq!(words[483], 0);
        // Second allocation of the same key increments the reference count,
        // giving the header pairfinal shows at 0x052E00A0: 0x1e0 / 2.
        assert_eq!(sub_56ae10(&mut words, end, 0, 0x500, 0x1E0, 0), Some(2));
        assert_eq!(words[0], 0x1E0);
        assert_eq!(words[1], 2);
        // A different key cannot reuse the occupied block, so it splits the
        // 0x361C-dword tail (header at 482).
        assert_eq!(sub_56ae10(&mut words, end, 0x1000, 0x10, 1, 0), Some(484));
        assert_eq!(words[482], 1);
        assert_eq!(words[483], 1);
        assert_eq!(words[484], 0x1000);
    }

    #[test]
    fn sub_56aef0_coalesces_and_restores_initial_pool() {
        let mut words = Vec::new();
        sub_56ad80(&mut words, SUB_56AD80_DUMP_TOTAL_WORDS);
        let end = 0x3800;
        assert_eq!(sub_56ae10(&mut words, end, 0, 0x500, 0x1E0, 0), Some(2));
        assert_eq!(sub_56ae10(&mut words, end, 0, 0x500, 0x1E0, 0), Some(2));
        assert_eq!(sub_56aef0(&mut words, end, 2), 0);
        assert_eq!(words[1], 1);
        assert_eq!(words[0], 0x1E0);
        assert_eq!(sub_56aef0(&mut words, end, 2), 0);
        assert_eq!(words[1], 0);
        assert_eq!(words[0], 0x37FE);
        // prev-free merge path: split again, free the tail, free the head.
        assert_eq!(sub_56ae10(&mut words, end, 0, 0x500, 0x1E0, 0), Some(2));
        let tail = sub_56ae10(&mut words, end, 0x1000, 0x10, 1, 0).unwrap();
        assert_eq!(sub_56aef0(&mut words, end, tail), 482);
        assert_eq!(words[1], 1);
    }

    #[test]
    fn sub_54b630_sets_slot_and_notifies_thirty_two_handles() {
        let mut slots = [0u32; 8];
        let mut notified = Vec::new();
        let result = sub_54b630(
            &mut slots,
            1,
            0x1234_5678,
            || 0,
            |i, channel| notified.push((i, channel)),
        );
        assert_eq!(result, 0);
        assert_eq!(slots[4], 0x1234_5678);
        assert_eq!(notified.len(), 32);
        assert_eq!(notified.first(), Some(&(1, 1)));
        assert_eq!(notified.last(), Some(&(32, 1)));
        let mut notified = Vec::new();
        let result = sub_54b630(
            &mut slots,
            0,
            7,
            || -13,
            |i, channel| notified.push((i, channel)),
        );
        assert_eq!(result, -13);
        assert!(notified.is_empty());
        assert_eq!(slots[0], 7);
    }

    #[test]
    fn callback_installers_match_pairfinal_addresses() {
        let mut slot = 0u32;
        sub_55e3a0(&mut slot);
        assert_eq!(slot, 0x0055_E340);
        let mut slots = [0u32; 5];
        assert_eq!(sub_55a9f0(&mut slots), 1);
        assert_eq!(
            slots,
            [
                0x0057_3D50,
                0x0057_4090,
                0x0057_4100,
                0x0057_4140,
                0x0057_3DE0
            ]
        );
        assert_eq!(SUB_55A9F0_DUMP, slots);
    }

    #[test]
    fn sub_55e220_scans_for_pipe_and_calls_fallback_only_without_separator() {
        use std::cell::Cell;
        let called = Cell::new(false);
        let value = sub_55e220(b"ATDT123|extra", || {
            called.set(true);
            77
        });
        assert_eq!(value, 0);
        assert!(!called.get());
        let called = Cell::new(false);
        let value = sub_55e220(b"ATDT123", || {
            called.set(true);
            42
        });
        assert_eq!(value, 42);
        assert!(called.get());
        let value = sub_55e220(b"", || -7);
        assert_eq!(value, -7);
        assert_eq!(sub_55e220(&[b'A', 0, b'|'], || 9), 9);
    }

    #[test]
    fn sub_55e8f0_and_sub_55f400_model_the_lazy_modem_table() {
        assert_eq!(SUB_55E8F0_DUMP_COUNT, 0);
        assert_eq!(SUB_55E8F0_DUMP_SELECTED, 0xFFFF_FFFF);

        // pairfinal snapshot: dword_9EEB80 == 0 and dword_9EEB64 == 0.
        let mut table = None;
        let mut count = 0u32;
        assert_eq!(sub_55e8f0(&mut table, &mut count, 0, Vec::new), None);
        assert_eq!(count, 0);
        assert!(table.is_some());

        let entries = vec![[10u32, 11], [20, 21], [30, 31]];
        let mut table = None;
        let mut count = 0u32;
        assert_eq!(
            sub_55e8f0(&mut table, &mut count, 1, || entries.clone()),
            Some(20)
        );
        assert_eq!(count, 3);
        assert_eq!(
            sub_55e8f0(&mut table, &mut count, 3, || panic!("cached")),
            None
        );
        assert_eq!(
            sub_55e8f0(&mut table, &mut count, -1, || panic!("cached")),
            None
        );
        assert_eq!(
            sub_55f400(&mut table, &mut count, 2, || panic!("cached")),
            Some(31)
        );
        assert_eq!(
            sub_55f400(&mut table, &mut count, 0, || panic!("cached")),
            Some(11)
        );
        assert_eq!(
            sub_55f400(&mut table, &mut count, 3, || panic!("cached")),
            None
        );
    }

    #[test]
    fn sub_510df0_gates_match_pairfinal_values() {
        assert_eq!(sub_510df0(0, 0, || 1, 1), 1); // pairfinal: 7C4BEC=0, 828FDC=0, 7C3D80=1
        assert_eq!(sub_510df0(1, 0, || 1, 1), 0);
        assert_eq!(sub_510df0(0, 1, || 1, 1), 0);
        assert_eq!(sub_510df0(0, 0, || 0, 1), 0);
        assert_eq!(sub_510df0(0, 0, || 1, 0), 0);
    }

    #[test]
    fn sub_576e30_short_circuits_and_key_is_masked() {
        use std::cell::Cell;
        let called = Cell::new(false);
        assert!(sub_576e30(None, 9, |_a2, _key| {
            called.set(true);
            false
        }));
        assert!(!called.get());

        let mut link = Sub576e30Link {
            key: 0x1AB,
            remaining: 2,
        };
        assert!(sub_576e30(Some(&mut link), 9, |_a2, _key| panic!()));
        assert_eq!(link.remaining, 1);
        assert!(sub_576e30(Some(&mut link), 9, |_a2, _key| panic!()));
        assert_eq!(link.remaining, 0);
        let seen = Cell::new((0i32, 0u32));
        assert!(!sub_576e30(Some(&mut link), 9, |a2, key| {
            seen.set((a2, key));
            false
        }));
        assert_eq!(seen.get(), (9, 0x2B));
        assert_eq!(link.remaining, -1);
    }

    #[test]
    fn sub_56fc50_and_sub_56fc80_compare_generation_then_flags() {
        use std::cell::Cell;
        let called = Cell::new(false);
        let mut entry = Sub56fcEntry {
            flags: 0,
            handle: 0x55,
            generation: 1,
        };
        assert_eq!(
            sub_56fc50(2, &entry, |_, _| {
                called.set(true);
                0
            }),
            1
        );
        assert!(!called.get());
        assert_eq!(
            sub_56fc50(1, &entry, |a, b| {
                assert_eq!((a, b), (0x55, 0x55));
                3
            }),
            1
        );
        assert_eq!(sub_56fc50(1, &entry, |_, _| 0), 0);

        entry.generation = 1;
        assert!(sub_56fc80(1, &entry, |_, _| panic!()));
        entry.generation = 2;
        assert!(!sub_56fc80(1, &entry, |_, _| panic!()));
        entry.generation = 1;
        entry.flags = 0xABC;
        assert!(sub_56fc80(1, &entry, |a, b| {
            assert_eq!((a, b), (0x55, 0xABC));
            7
        }));
        assert!(!sub_56fc80(1, &entry, |_, _| 0));
        assert!(!sub_56fc80(2, &entry, |_, _| panic!()));
    }

    #[test]
    fn sub_56cba0_and_sub_56cd40_generate_the_expected_ramp_arguments() {
        let mut out = [0u32; 16];
        let mut calls = Vec::new();
        let last = sub_56cba0(&mut out, 0x1122_3344, 0x00AB_CDEF, |seed, a, b, c| {
            calls.push((seed, a, b, c));
            a * 100 + b + c
        });
        assert_eq!(calls.len(), 16);
        assert_eq!(calls[0], (0x1122_3344, 0, 15, 0x0022_3344));
        assert_eq!(calls[15], (0x1122_3344, 15, 0, calls[0].3));
        assert_eq!(last, 15 * 100 + 0 + calls[0].3);
        assert_eq!(out[0], 15 + calls[0].3);
        assert_eq!(out[15], 15 * 100 + calls[0].3);

        // High byte present: no fallback.
        let mut calls = Vec::new();
        sub_56cba0(&mut out, 7, 0xFF00_0001, |seed, a, b, c| {
            calls.push((seed, a, b, c));
            a + b + c
        });
        assert_eq!(calls[0], (7, 0, 15, 0xFF00_0001));
        assert_eq!(calls[15], (7, 15, 0, 0xFF00_0001));

        let mut calls = Vec::new();
        let last = sub_56cd40(&mut out, 0x11, 0x22, 0x00AA_BBCC, |seed, a, b, c| {
            calls.push((seed, a, b, c));
            a * 10 + b + c
        });
        assert_eq!(calls.len(), 16);
        assert_eq!(calls[0], (0x22 & 0x00FF_FFFF, 8, 0, 0x22));
        assert_eq!(calls[7], (0x22 & 0x00FF_FFFF, 1, 7, 0x22));
        assert_eq!(calls[8], (0x22, 7, 0, 0x11));
        assert_eq!(calls[15], (0x22, 0, 7, 0x11));
        assert_eq!(last, 0 + 7 + 0x11);

        let mut calls = Vec::new();
        sub_56cd40(&mut out, 0x11, 0x22, 0xAA00_0000, |seed, a, b, c| {
            calls.push((seed, a, b, c));
            0
        });
        assert_eq!(calls[0], (0xAA00_0000, 8, 0, 0x22));
        assert_eq!(calls[8], (0x22, 7, 0, 0x11));
    }

    #[test]
    fn sub_56c790_sub_56c7b0_and_sub_5732d0_forward_arguments() {
        let got = sub_56c790(11, 22, |a, b, c, d| {
            assert_eq!((a, b, c, d), (11, 22, 1, 0));
            33
        });
        assert_eq!(got, 33);
        let got = sub_56c7b0(
            44,
            0x18,
            |a2| a2 - 16,
            |a, b, c, d| {
                assert_eq!((a, b, c, d), (44, 8, 1, 0));
                55
            },
        );
        assert_eq!(got, 55);
        assert!(sub_5732d0(0x1234, 0x56, |a, b, c| {
            assert_eq!((a, b, c), (0x1234, 0, 0x56));
            0
        }));
        assert!(!sub_5732d0(0x1234, 0x56, |_, _, _| -2));
    }

    #[test]
    fn sub_5245d0_scan_matches_pairfinal_snapshot_and_hit_path() {
        // pairfinal: dword_7C4D48=1, dword_7C4D24=0, dword_853B30=558,
        // dword_87E438[0]=0 -> row 0 is excluded and the call returns 1.
        let keys = [0i32];
        let mut hit_called = false;
        let result = sub_5245d0(&keys, 558, 0, || {
            hit_called = true;
            999
        });
        assert_eq!(result, 1);
        assert!(!hit_called);

        let keys = [0i32, 600, 700];
        let result = sub_5245d0(&keys, 558, 0, || 42);
        assert_eq!(result, 42);
        assert_eq!(sub_5245d0(&keys, 700, 1, || panic!()), 3);
        assert_eq!(sub_5245d0(&keys, 557, 9, || -1), -1);
    }

    #[test]
    fn sub_52a550_indexes_the_58_dword_stride_table() {
        let mut table = [0u32; 116 + 1];
        table[0] = 0x1111;
        table[58] = 0x2222;
        table[116] = 0x3333;
        let mut seen = Vec::new();
        let value = sub_52a550(2, 0x77, &table, |table_value, a2, a1| {
            seen.push((table_value, a2, a1));
            table_value as i32 + a1 as i32
        });
        assert_eq!(value, 0x3333 + 2);
        assert_eq!(seen, vec![(0x3333, 0x77, 2)]);
        // pairfinal dword_8981F8[0]=1 and dword_8981F8[116]=3.
        assert_eq!(sub_52a550(0, 9, &table, |v, _, _| v as i32), 0x1111);
    }

    #[test]
    fn predicate_wrappers_compare_against_zero() {
        assert!(sub_517450(|| 0));
        assert!(!sub_517450(|| 1));
        assert!(sub_53b030(|| 0));
        assert!(!sub_53b030(|| -1));
        assert!(sub_515880(|| 0));
        assert!(!sub_515880(|| 7));
        assert!(sub_52c380(|| true));
        assert!(!sub_52c380(|| false));
    }

    #[test]
    fn sub_510cd0_dispatches_then_writes_pairfinal_qword() {
        let mut record = [0xAAu32, 0xBB];
        let result = sub_510cd0(
            true,
            0x1234,
            0,
            &mut record,
            0,
            |a1, a, b| {
                assert_eq!((a1, a, b), (0x1234, 0xAA, 0xBB));
                17
            },
            |_| panic!("not the active branch"),
        );
        assert_eq!(result, 17);
        assert_eq!(record, [0, 0]);

        let mut record = [0xAAu32, 0xBB];
        let result = sub_510cd0(
            false,
            0,
            0x99,
            &mut record,
            0x1122_3344_5566_7788,
            |_, _, _| panic!("not the active branch"),
            |a3| {
                assert_eq!(a3, 0x99);
                23
            },
        );
        assert_eq!(result, 23);
        assert_eq!(record, [0x5566_7788, 0x1122_3344]);
    }

    #[test]
    fn sub_5521c0_compares_signed_deadlines_with_wrapping_subtraction() {
        assert!(sub_5521c0(|| 0, 0)); // pairfinal dword_5C4458=0
        assert!(sub_5521c0(|| 1, 0));
        assert!(!sub_5521c0(|| -1, 0));
        assert!(sub_5521c0(|| 10, 10));
        assert!(!sub_5521c0(|| 9, 10));
    }

    #[test]
    fn sub_55efb0_hangup_path_and_no_handle_snapshot() {
        // pairfinal dword_9EEB74 == 0 -> the function has no defined result.
        assert_eq!(sub_55efb0(0, |_, _, _| panic!()), None);
        assert_eq!(
            sub_55efb0(7, |h, a, b| {
                assert_eq!((h, a, b), (7, 0, 0));
                0
            }),
            Some(0)
        );
        assert_eq!(sub_55efb0(7, |_, _, _| -3), Some(-3));
    }

    #[test]
    fn tail_call_wrappers_return_the_probe_result() {
        assert_eq!(sub_510d90(|| 0x1234), 0x1234);
        assert_eq!(sub_510dc0(|| -7), -7);
        assert_eq!(sub_5699a0(|| 5), 5);
        assert_eq!(sub_5699a8(|| 6), 6);
    }

    #[test]
    fn sub_56b7c0_sub_56be20_sub_56bad0_scale_lengths_and_copy_bytes() {
        let mut buf = vec![0u8; 32];
        let ret = sub_56b7c0(&mut buf, 0, 0, 0, 0, |_| 0);
        assert_eq!(ret, 0);

        let mut buf: Vec<u8> = (0u8..32).collect();
        let ret = sub_56b7c0(&mut buf, 24, 0, 0xABCD, 3, |opaque| {
            assert_eq!(opaque, 0xABCD);
            0xFFFFFFFF
        });
        assert_eq!(ret, 0xFFFFFFFF);
        assert_eq!(&buf[24..30], &[0, 1, 2, 3, 4, 5]);
        assert_eq!(&buf[30..32], &[30, 31]);

        let mut buf: Vec<u8> = (0u8..32).collect();
        let ret = sub_56be20(&mut buf, 24, 4, 0x55, 2, |opaque| {
            assert_eq!(opaque, 0x55);
            7
        });
        assert_eq!(ret, 7);
        assert_eq!(&buf[24..32], &[4, 5, 6, 7, 8, 9, 10, 11]);

        let mut buf: Vec<u8> = (0u8..32).collect();
        let ret = sub_56bad0(&mut buf, 20, 2, 3, |opaque| {
            assert_eq!(opaque, 20);
            9
        });
        assert_eq!(ret, 9);
        assert_eq!(&buf[20..29], &[2, 3, 4, 5, 6, 7, 8, 9, 10]);

        // Overlap path: source inside destination range (dst < src < dst+len)
        // copies backwards and returns dst+len.
        let mut buf: Vec<u8> = (0u8..8).collect();
        let ret = sub_56b7c0(&mut buf, 0, 2, 0, 2, |_| {
            panic!("overlap uses backward copy")
        });
        assert_eq!(ret, 4);
        assert_eq!(&buf[0..4], &[2, 3, 4, 5]);
        const _: () = assert!(SUB_56CAD0_DUMP_SEED == 0x1312_1110);
    }

    #[test]
    fn sub_576570_writes_header_and_copies_payload() {
        let mut block = [0u8; 16];
        block[4] = 0xAA;
        block[5] = 0xBB;
        block[6] = 0xCC;
        let mut dst = [0u8; 8];
        let ret = sub_576570(&mut block, &mut dst, 3, |opaque| {
            assert_eq!(opaque, 3);
            0x7777
        });
        assert_eq!(block[0], 0xFE);
        assert_eq!(block[1], 3);
        assert_eq!(&dst[..3], &[0xAA, 0xBB, 0xCC]);
        assert_eq!(&dst[3..], &[0, 0, 0, 0, 0]);
        assert_eq!(ret, 0x7777);
    }

    #[test]
    fn sub_566d30_subtracts_sixty_four_only_for_non_zero() {
        assert_eq!(sub_566d30(|| 0), 0);
        assert_eq!(sub_566d30(|| 64), 0);
        assert_eq!(sub_566d30(|| 100), 36);
        assert_eq!(sub_566d30(|| -5), -69);
    }

    #[test]
    fn sub_5727d8_frees_only_non_zero_values() {
        let got = sub_5727d8(0, |_| panic!("zero must not call the deallocator"));
        assert_eq!(got, 0);
        assert_eq!(
            sub_5727d8(0x1234, |p| {
                assert_eq!(p, 0x1234);
                1
            }),
            1
        );
    }

    #[test]
    fn sub_5805a0_calls_callback_only_for_service_two_when_present() {
        assert_eq!(SUB_5805A0_DUMP_CALLBACK, 0x0055_AF80);
        let mut calls = 0;
        assert!(sub_5805a0(2, true, || calls += 1));
        assert_eq!(calls, 1);
        assert!(!sub_5805a0(1, true, || calls += 1));
        assert!(!sub_5805a0(2, false, || calls += 1));
        assert_eq!(calls, 1);
    }

    #[test]
    fn sub_54aff0_sweeps_3200_slots_with_offsets_100_to_3299() {
        let mut args = Vec::new();
        let result = sub_54aff0(|arg| {
            args.push(arg);
            arg as i32
        });
        assert_eq!(args.len(), 3200);
        assert_eq!(args[0], 100);
        assert_eq!(args[1], 101);
        assert_eq!(args[3199], 3299);
        assert_eq!(result, 3299);
    }

    #[test]
    fn sub_525fd0_and_sub_526550_store_configure_results() {
        let mut state = Sub525fd0State::default();
        let ret = sub_525fd0(&mut state, 9, 0x7F, |table, index, a3, a4| {
            assert_eq!((table, index, a3, a4), (0x7F, 9, 127, 64));
            0x1234
        });
        assert_eq!(ret, 9);
        assert_eq!(
            state,
            Sub525fd0State {
                result: 0x1234,
                enabled: 1,
                channel: 9
            }
        );

        let mut state = Sub525fd0State::default();
        let ret = sub_526550(&mut state, 4, 1, 1, 2, |table, index, a3, a4| {
            assert_eq!((table, index, a3, a4), (1, 20, 127, 64));
            0x55
        });
        assert_eq!(ret, 0x55);
        assert_eq!(state.result, 0x55);
        // pairfinal dword_5CF0A4=1 / dword_5CF0B0=2: a1=5 selects 2.
        let mut state = Sub525fd0State::default();
        let ret = sub_526550(&mut state, 5, 2, 1, 2, |table, index, _, _| {
            assert_eq!((table, index), (2, 37));
            -3
        });
        assert_eq!(ret, -3);
        assert_eq!(state.result, -3);
        assert_eq!(state.enabled, 0);
    }
}
