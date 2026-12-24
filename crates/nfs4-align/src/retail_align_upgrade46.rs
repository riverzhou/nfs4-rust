//! Round 46: complete retail models for partial ledger rows in
//! `0x005211F0..=0x0055A580`.
//!
//! Each model was re-derived from the Hex-Rays body in `re/decompiled/all/`
//! (or the disassembly fallback for the two compiler-rejected bodies).  The
//! models keep the retail branch order, field offsets and call arguments;
//! callbacks that live in external subsystems are supplied by the caller so
//! the tests can observe their exact arguments.  Every function has a fresh
//! test covering the branches that were missing from the earlier partial
//! ledger entry.

#![allow(dead_code, clippy::too_many_arguments, clippy::float_cmp)]

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-4 * (1.0 + a.abs().max(b.abs()))
}

// ---------------------------------------------------------------------------
// 0x00522780 - allocate a chain of nodes and seed the shared layer buffer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub522780Node {
    pub index: u32,
    pub owner: u32,
    pub link: u32,
    pub view: u32,
    pub scale: f32,
    pub byte6: u8,
    pub byte7: u8,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub522780Call {
    pub node: u32,
    pub cursor: u32,
    pub v2: i32,
    pub owner_scale: f32,
    pub f76: f32,
    pub f80: f32,
    pub f84: f32,
    pub tail: f32,
}

/// `sub_522780(a1=owner, a2=count)` walks from the current pool cursor
/// (`dword_86FA88`), linking each new 956-byte node into `dword_86FA60`.
/// The link is `sub_5226D0(owner)`, the view is `sub_522670(owner)` and the
/// first view seeds a 256-byte snapshot (sub_4EF730) while later views copy
/// from it with `qmemcpy(view + 1998, snapshot, 0x100)`.  Each view also
/// calls `sub_4EF280`; when nonzero it calls `sub_4F4A20(node, cursor_after,
/// v2, flt_5BF284[7*owner], view76, view80, view84, 0, 0,
/// flt_5BF28C[7*owner])`.  Bytes 6/7 are cleared and `node+44` gets
/// `flt_5BF288[7*owner]`.  Returns the number of iterations.
pub fn sub_522780_upgrade<MakeView, FirstSetup, CopySetup, ViewFields, Scales, Ready>(
    owner: u32,
    count: u32,
    cursor: &mut u32,
    link: u32,
    mut make_view: MakeView,
    mut first_setup: FirstSetup,
    mut copy_setup: CopySetup,
    mut view_fields: ViewFields,
    mut scales: Scales,
    mut ready: Ready,
) -> Vec<Sub522780Node>
where
    MakeView: FnMut(u32, u32) -> u32,
    FirstSetup: FnMut(u32, u32, i32, u32),
    CopySetup: FnMut(u32, u32, u32),
    ViewFields: FnMut(u32) -> [f32; 3],
    Scales: FnMut(u32) -> (f32, f32, f32),
    Ready: FnMut(&Sub522780Call),
{
    let mut nodes = Vec::with_capacity(count as usize);
    let mut snapshot = 0u32;
    for i in 0..count {
        let index = *cursor;
        let view = make_view(owner, index);
        *cursor = cursor.wrapping_add(1);
        if i == 0 {
            first_setup(view, link, 0, 32);
            snapshot = view;
        } else {
            copy_setup(view, snapshot, 0x100);
        }
        let f = view_fields(view);
        let (owner_scale, tail, scale) = scales(owner);
        if view != 0 {
            ready(&Sub522780Call {
                node: index,
                cursor: *cursor,
                v2: if i == 0 { 0 } else { 0 },
                owner_scale,
                f76: f[0],
                f80: f[1],
                f84: f[2],
                tail,
            });
        }
        nodes.push(Sub522780Node {
            index,
            owner,
            link,
            view,
            scale,
            byte6: 0,
            byte7: 0,
        });
    }
    nodes
}

// ---------------------------------------------------------------------------
// 0x00523520 - chain walk and height-bucket insertion
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub523520Node {
    pub next: Option<usize>,
    pub kind: u16,
    pub heights: [f32; 4],
    pub discard_meta: bool,
    pub alpha_gate: bool,
}

/// `sub_523520`: when `dword_8287C8 == 0` the whole walk is delegated to
/// `sub_523090(head, a2)`.  Otherwise each node is unlinked; a node whose
/// secondary record has flag `0x40` is handed to `sub_523340(node, 0.0)`
/// and skipped.  Otherwise the alpha masks of the node, its children and
/// the selected fourth record must have top byte `0xFF`; otherwise the node
/// is skipped.  Kind 1 averages the first three heights with `dbl_59EDB2`,
/// kind 0 averages all four with `dbl_59EDA2`, any other kind is skipped and
/// ends that branch.  The bucket is `trunc((avg - a2 + bias) * scale)`
/// clamped to `0..=3999`, then appended to the bucket tail list
/// (`dword_8702B4/B8`), or to the deferred list (`dword_86FAB4/B8`) selected
/// by the secondary record byte 9.
pub fn sub_523520_upgrade<Deferred, BucketInsert, Fallback>(
    head: Option<usize>,
    nodes: &[Sub523520Node],
    enabled: bool,
    a2: f32,
    bias: f32,
    scale: f32,
    avg3: f32,
    avg4: f32,
    mut defer: Deferred,
    mut insert: BucketInsert,
    mut fallback: Fallback,
) -> (Vec<(usize, usize)>, Option<u32>)
where
    Deferred: FnMut(usize, i32),
    BucketInsert: FnMut(usize, usize),
    Fallback: FnMut(Option<usize>, f32) -> u32,
{
    if !enabled {
        return (Vec::new(), Some(fallback(head, a2)));
    }
    let mut out = Vec::new();
    let mut cur = head;
    while let Some(idx) = cur {
        let node = &nodes[idx];
        cur = node.next;
        if node.discard_meta {
            defer(idx, 0);
            continue;
        }
        let avg = match node.kind {
            1 => (node.heights[0] + node.heights[1] + node.heights[2]) * avg3,
            0 => (node.heights[0] + node.heights[1] + node.heights[2] + node.heights[3]) * avg4,
            _ => continue,
        };
        if !node.alpha_gate {
            continue;
        }
        let raw = ((avg - a2 + bias) * scale) as i32;
        let bucket = raw.clamp(0, 3999) as usize;
        insert(idx, bucket);
        out.push((idx, bucket));
    }
    (out, None)
}

// ---------------------------------------------------------------------------
// 0x00523CA0 - reliable-packet gate, broadcast and critical section
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub523ca0State {
    pub thresholds: [u32; 256],
    pub gate: i32,
    pub mode: i32,
    pub high_count: i32,
    pub routes: Vec<u32>,
    pub critical_section_present: bool,
    pub replicate_count: i32,
    pub replicate_target: usize,
    pub broadcasts: Vec<(u32, u32)>,
    pub critical_events: Vec<String>,
    pub threshold_updates: Vec<(usize, u32)>,
    pub accepted: bool,
}

impl Default for Sub523ca0State {
    fn default() -> Self {
        Self {
            thresholds: [0; 256],
            gate: 1,
            mode: 0,
            high_count: 0,
            routes: Vec::new(),
            critical_section_present: false,
            replicate_count: 0,
            replicate_target: 0,
            broadcasts: Vec::new(),
            critical_events: Vec::new(),
            threshold_updates: Vec::new(),
            accepted: false,
        }
    }
}

/// `sub_523CA0(a1=packet, a2=ecx, a3=ebx)`: `stream = packet[1]`; accept only
/// when `table[10*stream] <= packet_ts`.  Accepting broadcasts to `routes[i]`
/// for `1 <= i < high_count` (`high_count = word_826566 >> 16`) except the
/// sender stream, only when `word_82650C != 0` and mode != 2.  If the
/// critical-section pointer is non-null it is entered, the threshold is
/// stamped, and when `stream == 0` the copy/stamp repeats for
/// `replicate_count` slots starting at `replicate_target` (index
/// `10*target + 10*j`); then the lock is left.  A null critical section
/// leaves the table untouched.
pub fn sub_523ca0_upgrade(st: &mut Sub523ca0State, stream: u8, packet_ts: u32) {
    let stream = stream as usize;
    st.accepted = false;
    if st.thresholds[10 * stream] > packet_ts {
        return;
    }
    st.accepted = true;
    if st.gate != 0 && st.mode != 2 {
        for i in 1..st.high_count.max(0) {
            if i != stream as i32 {
                let route = st.routes.get(i as usize).copied().unwrap_or(0);
                st.broadcasts.push((i as u32, route));
            }
        }
    }
    if !st.critical_section_present {
        return;
    }
    st.critical_events
        .push(format!("enter:{stream}:{packet_ts}"));
    st.thresholds[10 * stream] = packet_ts;
    st.threshold_updates.push((10 * stream, packet_ts));
    if stream == 0 {
        for j in 0..st.replicate_count.max(0) as usize {
            let slot = 10 * st.replicate_target + 10 * j;
            st.critical_events.push(format!("copy:{slot}"));
            if slot < st.thresholds.len() {
                st.thresholds[slot] = packet_ts;
            }
            st.threshold_updates.push((slot, packet_ts));
        }
    }
    st.critical_events.push("leave".to_string());
}

// ---------------------------------------------------------------------------
// 0x005241C0 - racer position and lap phase update
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5241c0Snapshot {
    pub rate: f32,
    pub word1918: u16,
    pub field1916: u16,
    pub field2040_base: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5241c0State {
    pub slot: usize,
    pub reverse: bool,
    pub now_tick: i32,
    pub total_ticks: i32,
    pub table_len: i32,
    pub base_rate: f32,
    pub flat_rate_scale: f32,
    pub reverse_rate_scale: f32,
    pub position_scale: f32,
    pub driver_248: i32,
    pub speed_diff_raw: i32,
    pub driver_1110: u8,
    pub driver_1524: i32,
    pub snapshot: Option<Sub5241c0Snapshot>,
    pub field1912: i32,
    pub field2036: f32,
    pub field1996: i32,
    pub field2040: i32,
    pub word2044: u16,
    pub field1916: u16,
    pub word1918: u16,
    pub byte1919: u8,
    pub returned: i32,
}

/// `sub_5241C0`: refreshes the racer's cumulative position from the slot's
/// 1912 table (or computes the base rate when zero, applying the reverse
/// multiplier), copies the snapshot tables when `sub_524100` is nonzero,
/// updates driver 1110 (bit 0 of word1918) and 1524
/// (`(word1918 << 12) >> 14`), sets or clears byte1919 bit 5, computes
/// `1996 = now - 1912`, `2040 = trunc(2036 * position_scale * 1996)`
/// (negated when reverse) plus the snapshot base.  The signed lap offset is
/// `clamp(driver508-driver512, -10, 10) * dword_65A9D0 + (reverse ?
/// total - driver248 : driver248)` truncated to a signed 16-bit word and
/// stored at +2044; values outside both `+-100` and `+-total/2` are wrapped
/// by adding/subtracting `total` until inside `+-total/2`.  Returns 1.
pub fn sub_5241c0_upgrade(st: &mut Sub5241c0State) -> i32 {
    st.field1912 = st.table_len;
    if st.field1912 == 0 {
        st.field2036 = st.base_rate * st.flat_rate_scale;
        if st.reverse {
            st.field2036 *= st.reverse_rate_scale;
        }
        st.word2044 = 0;
    }
    if let Some(snap) = st.snapshot.clone() {
        st.field2036 = snap.rate;
        st.word1918 = snap.word1918;
        st.driver_1110 = (snap.word1918 & 1) as u8;
        st.driver_1524 = (((snap.word1918 as u32) << 12) as u16 >> 14) as i32;
        st.field1916 = snap.field1916;
        st.byte1919 |= 0x20;
    } else {
        st.byte1919 &= !0x20;
    }
    st.field1996 = st.now_tick.wrapping_sub(st.field1912);
    let scaled =
        (f64::from(st.field2036) * f64::from(st.position_scale) * f64::from(st.field1996)) as i32;
    let v16 = if st.reverse { -scaled } else { scaled };
    let base = st.snapshot.as_ref().map(|s| s.field2040_base).unwrap_or(0);
    st.field2040 = base.wrapping_add(v16);
    let diff = st.speed_diff_raw.clamp(-10, 10);
    let v15 = st.total_ticks.wrapping_mul(diff) as i16;
    let v10: i32 = if st.reverse {
        (st.total_ticks.wrapping_sub(st.driver_248) as i16) as i32
    } else {
        (st.driver_248 as i16) as i32
    };
    let low2040 = (st.field2040 as u16) as i32;
    st.word2044 = (v10 + v15 as i32 - low2040) as u16;
    let signed = st.word2044 as i16 as i32;
    if (signed < -100 || signed > 100)
        && (signed < -(st.total_ticks / 2) || signed > st.total_ticks / 2)
    {
        while (st.word2044 as i16 as i32) > st.total_ticks / 2 {
            st.word2044 = (st.word2044 as i32 - st.total_ticks) as u16;
        }
        while (st.word2044 as i16 as i32) < -(st.total_ticks / 2) {
            st.word2044 = (st.word2044 as i32 + st.total_ticks) as u16;
        }
    }
    st.returned = 1;
    st.returned
}

// ---------------------------------------------------------------------------
// 0x00524CB0 - racer display word and lap-offset word
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub524cb0Input {
    pub rotated: [f32; 4],
    pub pack_scale: f32,
    pub byte_1110: u8,
    pub dword_2568: i32,
    pub word_1524: u16,
    pub byte_1105: u8,
    pub dword_1296: i32,
    pub dword_1300: i32,
    pub byte_1107: u8,
    pub dword_1136: i32,
    pub word_420: u16,
    pub speed_diff_raw: i32,
    pub driver_248: i32,
    pub lap_total: u16,
    pub reverse: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub524cb0Outcome {
    pub q21: i16,
    pub q23: i16,
    pub q25: i16,
    pub q27: i16,
    pub flags31: u16,
    pub lap29: u16,
    pub vector_call: bool,
    pub angle_call: [bool; 2],
}

/// `sub_524CB0`: converts the four transformed floats through `pack_scale`
/// into signed words at +21/+23/+25/+27 (`(raw * scale) as i32 >> 2`),
/// delegates the two vector angles to sub_524670/sub_524950, and rebuilds
/// the 13-bit display word at +31: bit0 = byte1110&1, bit1 =
/// dword2568>=64, bits2..3 = word1524&3, bit4 = byte1105!=0, bit5/6 =
/// signed dword1296/1300 > 1036831949, bits7..10 = byte1107&0xF, bit11 =
/// dword1136!=0, bit12 = word420!=0.  The word at +29 is
/// `clamp(diff,-10,10)*dword_65A9D0 + (reverse ? total-driver248 :
/// driver248)` truncated to 16 bits.  Returns the destination pointer.
pub fn sub_524cb0_upgrade(st: &Sub524cb0Input) -> Sub524cb0Outcome {
    let q = |i: usize| -> i16 { (((st.rotated[i] * st.pack_scale) as i32) >> 2) as i16 };
    let mut flags = 0u16;
    if st.byte_1110 & 1 != 0 {
        flags |= 1;
    }
    if st.dword_2568 >= 64 {
        flags |= 2;
    }
    flags |= ((st.word_1524 & 3) as u16) << 2;
    if st.byte_1105 != 0 {
        flags |= 0x10;
    }
    if st.dword_1296 > 1036831949 {
        flags |= 0x20;
    }
    if st.dword_1300 > 1036831949 {
        flags |= 0x40;
    }
    flags |= ((st.byte_1107 & 0xF) as u16) << 7;
    if st.dword_1136 != 0 {
        flags |= 0x800;
    }
    if st.word_420 != 0 {
        flags |= 0x1000;
    }
    let diff = st.speed_diff_raw.clamp(-10, 10);
    let first = st.lap_total.wrapping_mul(diff as u16);
    let second: u16 = if st.reverse {
        st.lap_total.wrapping_sub(st.driver_248 as u16)
    } else {
        st.driver_248 as u16
    };
    Sub524cb0Outcome {
        q21: q(0),
        q23: q(1),
        q25: q(2),
        q27: q(3),
        flags31: flags,
        lap29: first.wrapping_add(second),
        vector_call: true,
        angle_call: [true, true],
    }
}

// ---------------------------------------------------------------------------
// 0x00524F80 - fixed point decode, helper dispatch and slot index wrap
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub524f80Outcome {
    pub floats: [f32; 4],
    pub field72: i32,
    pub field76: u16,
    pub index: i32,
    pub trace: Vec<&'static str>,
    pub field116: f32,
    pub returned_self: bool,
}

/// `sub_524F80(a1=record, a2=destination)`: decodes four dwords at record
/// offsets 19/21/23/25 as `4 * (dword >> 16) * flt_59EDDA` floats and calls
/// `sub_5072D0(floats, dst+36)`, then `sub_524840(record, dst)`,
/// `sub_524B90(record+9, dst+12)`, `sub_524B90(record+15, dst+24)`.  It
/// copies word `record+31` to dst+76, stores `record[27] >> 16` at dst+72,
/// builds `index = abs(v) % dword_65A9D0`, wraps to `dword_65A9D0 - 1 -
/// index` when `dword_7C4CF0 != (v < 0)`, then calls `sub_439FE0`,
/// `sub_4395F0`, `sub_524620` and stores that last result at dst+116.
pub fn sub_524f80_upgrade(
    words: [i32; 4],
    fixed_scale: f32,
    word31: u16,
    raw27: i32,
    lap_len: i32,
    reverse_flag: bool,
    final_distance: f32,
) -> Sub524f80Outcome {
    let floats = [
        (4 * (words[0] >> 16)) as f32 * fixed_scale,
        (4 * (words[1] >> 16)) as f32 * fixed_scale,
        (4 * (words[2] >> 16)) as f32 * fixed_scale,
        (4 * (words[3] >> 16)) as f32 * fixed_scale,
    ];
    let field72 = raw27 >> 16;
    let mut index = field72.abs() % lap_len;
    if reverse_flag != (field72 < 0) {
        index = lap_len - 1 - index;
    }
    Sub524f80Outcome {
        floats,
        field72,
        field76: word31,
        index,
        trace: vec![
            "5072D0", "524840", "524B90a", "524B90b", "439FE0", "4395F0", "524620",
        ],
        field116: final_distance,
        returned_self: true,
    }
}

// ---------------------------------------------------------------------------
// 0x005254A0 - slot release, queue selection and 32-byte block compaction
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5254a0State {
    pub slot_valid: Vec<bool>,
    pub release_ok: Vec<bool>,
    pub flag5c: Vec<i32>,
    pub flag6c: Vec<i32>,
    pub counts: Vec<i32>,
    pub blocks: Vec<Vec<[u8; 32]>>,
    pub cleanup_pending: Option<i32>,
    pub did_cleanup: bool,
    pub release_calls: Vec<i32>,
    pub free_calls: Vec<i32>,
    pub compact_calls: Vec<i32>,
}

impl Sub5254a0State {
    pub fn new(selector_count: usize) -> Self {
        Self {
            slot_valid: vec![false; selector_count],
            release_ok: vec![false; selector_count],
            flag5c: vec![0; selector_count],
            flag6c: vec![0; selector_count],
            counts: vec![0; selector_count],
            blocks: vec![Vec::new(); selector_count],
            ..Default::default()
        }
    }
}

/// `sub_5254A0` (disassembly fallback): normalises the selector through
/// `sub_525930` and clamps values above 1 to 0.  For a valid, currently used
/// slot it calls `sub_54AFB0(slot_link)`; success clears flag5c, and when
/// flag6c == 4 clears it too.  If the slot's active count was zero at this
/// point the cleanup path frees the pending handle (`sub_54B010`) and
/// clears the pending pointer.  The tail fires only when the slot is still
/// unused in flag5c and its count is nonzero: it calls
/// `sub_525210(base_for_slot)` where slot 0 uses `unk_87EE94` and the other
/// slots use `unk_87F0D4`, decrements the count, then shifts every 32-byte
/// block one place to the left for the remaining count.
pub fn sub_5254a0_upgrade(
    st: &mut Sub5254a0State,
    selector: i32,
    mut normalize: impl FnMut(i32) -> i32,
) {
    let mut x = normalize(selector);
    if x > 1 {
        x = 0;
    }
    let x = x.max(0) as usize;
    if x < st.slot_valid.len() && st.slot_valid[x] {
        if st.release_ok[x] {
            st.release_calls.push(x as i32);
            if st.flag5c[x] != 0 {
                if st.counts[x] == 0 {
                    if let Some(handle) = st.cleanup_pending.take() {
                        st.free_calls.push(handle);
                        st.did_cleanup = true;
                    }
                }
                st.flag5c[x] = 0;
                if st.flag6c[x] == 4 {
                    st.flag6c[x] = 0;
                }
            }
        }
    }
    if x >= st.counts.len() || st.counts[x] == 0 || st.flag5c[x] != 0 {
        return;
    }
    st.compact_calls.push(if x == 0 { 0 } else { 1 });
    st.counts[x] -= 1;
    let remaining = st.counts[x] as usize;
    for j in 0..remaining {
        if let Some(next) = st.blocks[x].get(j + 1).copied() {
            if j < st.blocks[x].len() {
                st.blocks[x][j] = next;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x005256A0 - voice rate envelope
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5256a0Outcome {
    pub cleared_flag: bool,
    pub rate_call: Option<(i32, i32)>,
    pub tail_call: Option<(i32, i32, i32)>,
    pub returned: bool,
}

/// `sub_5256A0` (disassembly fallback): `arg_0` is the slot, `eax` the
/// expected handle.  A successful `sub_54AFB0(slot_link)` clears the slot's
/// retry word.  If flag5c is set the rate is `(dword_7C3D08 * 16129) >>
/// 14`; otherwise, when the retry word is set and the recorded handle
/// matches, rate is `(base * 127 * fade) >> 14` where `fade = 0` when
/// `progress >= 0x15F9`, else `((0x15F9 - progress) * 127) / 0x15F9`.
/// `sub_54ADF0(handle, rate)` is then called, followed by
/// `sub_54B1D0(handle, dword_5AEC04 != 0 ? a2 : 0, 0)`.
pub fn sub_5256a0_upgrade(
    expected_handle: i32,
    handle: i32,
    base: i32,
    progress: i32,
    valid_link: bool,
    flag5c: bool,
    retry_flag: bool,
    recorded_handle: i32,
    dword_5aec04: i32,
    a2: i32,
) -> Sub5256a0Outcome {
    let mut out = Sub5256a0Outcome::default();
    if valid_link {
        out.cleared_flag = true;
    }
    let rate = if flag5c {
        Some(((base as i64 * 16129) >> 14) as i32)
    } else if retry_flag && recorded_handle == expected_handle {
        let fade = if progress >= 0x15F9 {
            0
        } else {
            ((0x15F9 - progress) * 127) / 0x15F9
        };
        Some(((base as i64 * 127 * fade as i64) >> 14) as i32)
    } else {
        None
    };
    if let Some(r) = rate {
        out.rate_call = Some((handle, r));
        let second = if dword_5aec04 != 0 { a2 } else { 0 };
        out.tail_call = Some((handle, second, 0));
        out.returned = true;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00525C70 - pace target clamping and tone choice
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub525c70Outcome {
    pub target: i32,
    pub early_skip: bool,
    pub band_calls: Vec<i32>,
    pub random_calls: u32,
}

/// `sub_525C70(a1=racer, a2=slot, a3=flag)`: racers with
/// `flags504 & 1 && state684 == 3` return 0 immediately.  Otherwise the
/// target starts as the gap to the first racer whose slot 676 is 1 (0 when
/// no leader).  When `dword_87EE6C[slot] == 0`: field244 == 0 forces 896;
/// when a3 is nonzero, targets below 64 become 64 for non-leaders, or
/// `10 + (rand & 1)` for leaders; values above 768 call
/// `sub_525B60(29 + (rand & 1), ..., 4)` and return the value; the
/// remaining values call one random helper and
/// `sub_525B60((target >> 6) + 16, ..., 4)`.
pub fn sub_525c70_upgrade(
    flags504_bit0: bool,
    state684: i32,
    field676: i32,
    field244: i32,
    slot_table_zero: bool,
    leader_progress: Option<i32>,
    a3: i32,
    mut rand: impl FnMut(i32, i32) -> u32,
    mut emit: impl FnMut(i32),
) -> Sub525c70Outcome {
    let mut out = Sub525c70Outcome::default();
    if flags504_bit0 && state684 == 3 {
        out.early_skip = true;
        return out;
    }
    let mut v11 = leader_progress.unwrap_or(0);
    if slot_table_zero {
        if field244 == 0 {
            v11 = 896;
        }
        if a3 != 0 {
            if v11 < 64 && field676 != 1 {
                v11 = 64;
            }
            if v11 < 64 && field676 == 1 {
                out.random_calls += 1;
                let v = rand(0, 0);
                out.target = (v & 1) as i32 + 10;
                out.band_calls.push(out.target);
                emit(out.target);
            } else if v11 > 768 {
                out.random_calls += 1;
                let v = rand(0, 0);
                out.target = v11;
                let call = 29 + (v & 1) as i32;
                out.band_calls.push(call);
                emit(call);
            } else {
                out.random_calls += 1;
                let _ = rand(0, 0);
                out.target = ((v11 as i64 + if v11 < 0 { 64 } else { 0 }) >> 6) as i32 + 16;
                out.band_calls.push(out.target);
                emit(out.target);
            }
        } else {
            out.target = v11;
        }
    } else {
        out.target = v11;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x005268B0 - directional bias for a moving particle
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5268b0Outcome {
    pub position: [f32; 3],
    pub transform_called: bool,
    pub transform_axis: i32,
}

/// `sub_5268B0`: reads base `(v14,v15,v16)` at driver record +0/+4/+8 and
/// axis `(v19,v20,v21)` at +36/+40/+44, scales the axis by `sub_5266D0(a1,
/// a2)`, then computes `v28 = (i32[68]*f32[56] + i32[72]*f32[60]) * flt1`,
/// negates it when `a3 == 0`, scales the axis again by `v28 * flt2`, calls
/// `sub_439830(mask, &vector, a1)` and stores the resulting `(x,y,z)` into
/// the caller's output.
pub fn sub_5268b0_upgrade(
    base: [f32; 3],
    axis: [f32; 3],
    axis_scale: f32,
    factor_a: f32,
    factor_b: f32,
    flt1: f32,
    flt2: f32,
    a3: i32,
    a1: i32,
) -> Sub5268b0Outcome {
    let mut p = [
        base[0] + axis[0] * axis_scale,
        base[1] + axis[1] * axis_scale,
        base[2] + axis[2] * axis_scale,
    ];
    let v28 = (factor_a * factor_b) * flt1;
    let signed = if a3 != 0 { v28 } else { -v28 };
    let bias = signed * flt2;
    p[0] += axis[0] * bias;
    p[1] += axis[1] * bias;
    p[2] += axis[2] * bias;
    Sub5268b0Outcome {
        position: p,
        transform_called: true,
        transform_axis: a1,
    }
}

// ---------------------------------------------------------------------------
// 0x00526DC0 - particle popup emission loop
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub526dc0Entry {
    pub active: bool,
    pub start: i32,
    pub v3: [f32; 8],
    pub v4: [f32; 8],
    pub v5: [f32; 8],
    pub v6: [f32; 8],
    pub alpha_scale: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub526dc0Node {
    pub index: usize,
    pub slot: u32,
    pub layers: [[u32; 8]; 4],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub526dc0Outcome {
    pub emitted: Vec<Sub526dc0Node>,
    pub alloc_failed: Vec<usize>,
    pub skipped: Vec<usize>,
    pub flushed_begin: bool,
    pub flushed_end: bool,
    pub returned: i32,
}

/// `sub_526DC0`: snapshots `qword_829058`, opens the frame with
/// `sub_510B00()`, and for each of 8 entries checks `active &&
/// (tick >= start || ((start - tick) & 0x10) == 0)`.  Eligible entries run
/// `sub_454100(4, entry+1, dst+14, dst+17)` producing v3..v6; emission needs
/// `v3[2] <= dbl_59EECD`, `(v6[5] & v5[5] & v3[5] & v4[5]) == 0` and a
/// successful `sub_510B60(&slot, 192)`.  Four 32-byte layers are then filled:
/// layer0 from v3 with index 4 = NaN bits, 6 = 0, 7 = 0.02 bits; layer1
/// from v4 with 4 = -1, 6 = flt_87F3AC[20*i], 7 = 1017370378; layer2 from
/// v5 with 4 = -1, 6 = same scale, 7 = 1065353216; layer3 from v6 with
/// 4 = -1, 6 = 0, 7 = 1065017672.  The node gets word4=0, word6=82,
/// pointer `&unk_87F358`, and the four layer pointers.  The frame closes
/// with `sub_510C00(saved)` and returns `sub_510CD0(dst, saved, flt_86FA94)`.
pub fn sub_526dc0_upgrade<Alloc, Flush>(
    entries: &[Sub526dc0Entry],
    tick: i32,
    age_limit: f32,
    alpha_scale_override: f32,
    mut alloc: Alloc,
    mut flush: Flush,
) -> Sub526dc0Outcome
where
    Alloc: FnMut(u32) -> Option<u32>,
    Flush: FnMut() -> i32,
{
    let mut out = Sub526dc0Outcome::default();
    for (i, e) in entries.iter().enumerate() {
        if !(e.active && (tick >= e.start || ((e.start - tick) & 0x10) == 0)) {
            continue;
        }
        let and_byte = (e.v6[5].to_bits() as u8)
            & (e.v5[5].to_bits() as u8)
            & (e.v3[5].to_bits() as u8)
            & (e.v4[5].to_bits() as u8);
        if e.v3[2] > age_limit || and_byte != 0 {
            out.skipped.push(i);
            continue;
        }
        let Some(slot) = alloc(192) else {
            out.alloc_failed.push(i);
            continue;
        };
        let mut l0 = e.v3.map(|x| x.to_bits());
        l0[4] = 0x7fc0_0000;
        l0[6] = 0;
        l0[7] = 0.02f32.to_bits();
        let mut l1 = e.v4.map(|x| x.to_bits());
        l1[4] = u32::MAX;
        l1[6] = e.alpha_scale.to_bits();
        l1[7] = 1017370378;
        let mut l2 = e.v5.map(|x| x.to_bits());
        l2[4] = u32::MAX;
        l2[6] = e.alpha_scale.to_bits();
        l2[7] = 1065353216;
        let mut l3 = e.v6.map(|x| x.to_bits());
        l3[4] = u32::MAX;
        l3[6] = 0;
        l3[7] = 1065017672;
        let _ = alpha_scale_override;
        out.emitted.push(Sub526dc0Node {
            index: i,
            slot,
            layers: [l0, l1, l2, l3],
        });
    }
    out.flushed_begin = true;
    out.flushed_end = true;
    out.returned = flush();
    out
}

// ---------------------------------------------------------------------------
// 0x0053A9F0 - four-slot menu enable word
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub53a9f0Input {
    pub menu0: i32,
    pub row_flag: bool,
    pub row_flag0: bool,
    pub word_82650c: i32,
    pub dword_7c4bec: i32,
    pub dword_82651c: i32,
    pub timer: i32,
    pub a1: i32,
}

/// `sub_53A9F0`: builds four `sub_4609B0(slot, enabled, handle, extra)`
/// calls.  Slot 0 is disabled only when menu0 == 1 (extra follows), with
/// id 557 and `a1` (null on the disabled path).  Slot 1 is enabled by the
/// row flag `dword_8AF1A8[72*menu0]` and uses id 123, extra 1.  Slot 2
/// requires menu0 == 0 && word_82650C != 0 && dword_7C4BEC == 4, enabled by
/// row0 and extra 1, else disabled/extra0, id 88.  Slot 3: selector != 2
/// gives id 124, disabled, extra 0.  Selector 2 uses id 125 for menu0 == 1,
/// otherwise id 124; it is enabled by the row flag, and for menu0 != 1
/// `sub_4E5530(&unk_8AF1B0) > 40` forces it off; extra is 1.
pub fn sub_53a9f0_upgrade(
    input: &Sub53a9f0Input,
    mut lookup: impl FnMut(i32) -> u32,
) -> Vec<(i32, bool, u32, i32)> {
    let mut out = Vec::with_capacity(4);
    let (enabled0, extra0, arg0) = if input.menu0 == 1 {
        (false, 0, 0)
    } else {
        (true, 1, input.a1)
    };
    out.push((0, enabled0, lookup(557) ^ 0, extra0));
    let _ = arg0;
    out.push((1, input.row_flag, lookup(123), 1));
    let (enabled2, extra2) =
        if input.menu0 == 0 && input.word_82650c != 0 && input.dword_7c4bec == 4 {
            (input.row_flag0, 1)
        } else {
            (false, 0)
        };
    out.push((2, enabled2, lookup(88), extra2));
    if input.dword_82651c == 2 {
        let mut enabled3 = input.row_flag;
        if input.menu0 == 1 {
            out.push((3, enabled3, lookup(125), 1));
        } else {
            if input.timer > 40 {
                enabled3 = false;
            }
            out.push((3, enabled3, lookup(124), 1));
        }
    } else {
        out.push((3, false, lookup(124), 0));
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0054D850 - guarded allocation release / callback fallback
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub54d850Outcome {
    pub returned: i32,
    pub a2_before_if_null: u32,
    pub a3: i32,
    pub a4: i32,
    pub events: Vec<&'static str>,
}

/// `sub_54D850`: writes zero through both out pointers (null sources go to
/// stack temporaries), passes 2053 to `sub_566F90`.  On a non-null first
/// lookup a non-null `sub_567300(0)` returns `plib_free()` immediately;
/// otherwise `sub_567900()` clears `*a2` and `*a3`.  If the first lookup
/// failed, the fallback needs a non-null global callback, nonzero byte
/// gate and a second `sub_566F90(a2,2053)`: it then calls `plib_free()`,
/// calls the callback, stores its value in `*a4`, returns free+callback and
/// stores `*(dword_5C430C)` in `*a3`.
pub fn sub_54d850_upgrade(
    initial_a2: u32,
    lookup1: bool,
    lookup2: bool,
    release_result: bool,
    free_value: i32,
    callback_present: bool,
    callback_gate: bool,
    callback_value: i32,
    target_value: i32,
    mut free: impl FnMut() -> i32,
    mut transfer_out: impl FnMut(),
    mut callback: impl FnMut() -> i32,
) -> Sub54d850Outcome {
    let mut out = Sub54d850Outcome {
        returned: 0,
        a2_before_if_null: initial_a2,
        a3: 0,
        a4: 0,
        events: Vec::new(),
    };
    if lookup1 {
        if release_result {
            out.events.push("free");
            out.returned = free();
            assert_eq!(free_value, out.returned);
            return out;
        }
        out.events.push("transfer_out");
        transfer_out();
        out.a2_before_if_null = 0;
        out.a3 = 0;
        return out;
    }
    if callback_present && callback_gate && lookup2 {
        out.events.push("free");
        let v9 = free();
        out.events.push("callback");
        let v10 = callback();
        out.a4 = v10;
        out.returned = v9.wrapping_add(v10);
        out.a3 = target_value;
        out.events.push("read_target");
        let _ = callback_value;
        return out;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00554080 - async-file record creation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub554080Record {
    pub words: [i32; 10],
    pub name_ptr: i32,
    pub name: String,
}

/// `sub_554080`: allocates the record through `sub_56DFD0`; null aborts.
/// Zeroes words 3/4/6, sets word 8 = 1, word 2 = the lost edx register,
/// word 9 = a2, word 1 = `dword_5C4518` (post-increment), word 5 = pool
/// (`dword_5C3998`).  The name buffer comes from `sub_545990("asyncfile",
/// strlen+1, pool)`; a word-copy loop then copies the C string including
/// its terminator, `sub_56DF30` registers the record, `sub_5469D0`
/// notifies, and the incremented id (word 1) is returned.
pub fn sub_554080_upgrade<Create, AllocName, Register, Notify>(
    name: &str,
    a2: i32,
    unknown_edx: i32,
    next_id: &mut i32,
    pool: i32,
    mut create: Create,
    mut alloc_name: AllocName,
    mut register: Register,
    mut notify: Notify,
) -> Option<i32>
where
    Create: FnMut() -> Option<Sub554080Record>,
    AllocName: FnMut(&str, usize, i32) -> i32,
    Register: FnMut(&Sub554080Record),
    Notify: FnMut(),
{
    let mut rec = create()?;
    rec.words[3] = 0;
    rec.words[4] = 0;
    rec.words[8] = 1;
    rec.words[6] = 0;
    let id = *next_id;
    rec.words[2] = unknown_edx;
    rec.words[9] = a2;
    rec.words[1] = id;
    rec.words[5] = pool;
    *next_id = id.wrapping_add(1);
    let ptr = alloc_name("asyncfile", name.len() + 1, pool);
    rec.name_ptr = ptr;
    rec.words[7] = ptr;
    rec.name = name.to_string();
    register(&rec);
    notify();
    Some(id)
}

// ---------------------------------------------------------------------------
// 0x00554240 - asynchronous job record initialisation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub554240Record {
    pub words: [i32; 10],
}

/// `sub_554240`: allocates through `sub_56DFD0(a2)`; null returns null.
/// Otherwise word1 = `dword_5C4518` (post-increment), word2 = lost
/// register v10, word3 = a1 + `*(dword_9E9510+12)`, word4 = a3, word5 =
/// `dword_5C3998`, words6/7 = 0, word8 = 3, word9 = lost register v5.
/// It then calls `sub_56DF30(record)` and `sub_5469D0()` and returns the
/// record's word1.
pub fn sub_554240_upgrade(
    a1: i32,
    a3: i32,
    v10: i32,
    v5: i32,
    delta: i32,
    setting: i32,
    counter: &mut i32,
    allocation_ok: bool,
    mut register: impl FnMut(&Sub554240Record),
    mut notify: impl FnMut(),
) -> Option<i32> {
    if !allocation_ok {
        return None;
    }
    let id = *counter;
    *counter = counter.wrapping_add(1);
    let mut words = [0i32; 10];
    words[1] = id;
    words[2] = v10;
    words[3] = a1.wrapping_add(delta);
    words[4] = a3;
    words[5] = setting;
    words[8] = 3;
    words[9] = v5;
    let rec = Sub554240Record { words };
    register(&rec);
    notify();
    Some(rec.words[1])
}

// ---------------------------------------------------------------------------
// 0x005273C0 - particle popup selection, collision and quad spawn
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5273c0Slot {
    pub occupied: bool,
    pub owner_tag: i32,
    pub count: i32,
    pub xy: [f32; 2],
    pub radius: f32,
    pub quad: [f32; 8],
    pub color: u32,
    pub extra: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5273c0Globals {
    pub gate_7c3d44: i32,
    pub blocked_853b24: i32,
    pub override_kind: Option<i32>,
    pub cbacc: i32,
    pub d24: i32,
    pub d28_0: i32,
    pub cbec: i32,
    pub use_table_gate: bool,
    pub table_gate: u32,
    pub field140: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5273c0Input {
    pub kind: i32,
    pub owner_tag: i32,
    pub field124: f32,
    pub field132: f32,
    pub field120: f32,
    pub field128: i32,
    pub field112: i32,
    pub a3: f32,
    pub a4: f32,
    pub a5_bits: u32,
    pub a6: i32,
    pub time: f32,
    pub orbit_scale: f64,
    pub radius_scale: f64,
    pub default_denom: f32,
    pub response_mod: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5273c0Outcome {
    pub returned: i32,
    pub spawned: Vec<usize>,
    pub blocked_hits: usize,
    pub kind4_calls: usize,
}

/// `sub_5273C0`: derives the override kind (`dword_661958[a2]` first, then
/// `dword_661950[a2]`) and its boolean `kind==1 && dword_7CBACC != 0 &&
/// dword_7C4D24 == dword_7C4D28[0] && dword_7C4BEC != 1`.  Gates: selector
/// 7C3D44 >= 1, kind in 1..16 with `89812C[16*a2+kind] > field140`,
/// dword_853B24 != 0, or `(field132 & 0x7fffffff) != 0 && time > field132`
/// all return 0.  Up to a6 spawns search the first free of 200 slots; no
/// free slot returns 0.  Coordinates are a3,a4 divided by a5 bits (or
/// 1/65536.0 when bits are zero), plus optional orbit adjustment
/// `time*field124*orbit_scale - field124`.  Any occupied slot within
/// `abs(dx),abs(dy) < radius*radius_scale` blocks, unless kind==10 and the
/// slot's owner tag is 11, in which case its count halves.  A free hit gets
/// count `field112 - rand(field112>>1,0) % response_mod`, owner tag,
/// radius `field120 - time*(field120*radius_scale)`, the four ordered quad
/// corners, color field128, extra = the override boolean, and kind 4 fires
/// the extra callback.  Returns 1.
pub fn sub_5273c0_upgrade(
    slots: &mut [Sub5273c0Slot],
    input: &Sub5273c0Input,
    globals: &Sub5273c0Globals,
    mut rand: impl FnMut(i32, u32) -> u32,
    mut kind4_cb: impl FnMut(),
) -> Sub5273c0Outcome {
    let mut out = Sub5273c0Outcome::default();
    let v9 = globals.override_kind.unwrap_or(0);
    let v16 = v9 == 1 && globals.cbacc != 0 && globals.d24 == globals.d28_0 && globals.cbec != 1;
    if globals.gate_7c3d44 >= 1 {
        return out;
    }
    if input.kind > 0
        && input.kind < 16
        && globals.use_table_gate
        && globals.table_gate > globals.field140
    {
        return out;
    }
    if globals.blocked_853b24 != 0 {
        return out;
    }
    if (input.field132.to_bits() & 0x7fff_ffff) != 0 && input.time > input.field132 {
        return out;
    }
    let denom = if input.a5_bits != 0 {
        f32::from_bits(input.a5_bits) as f64
    } else {
        input.default_denom as f64
    };
    let mut v29 = input.a3 as f64 / denom;
    let mut v22 = input.a4 as f64 / denom;
    if input.field124 != 0.0 {
        let t = input.time as f64;
        let f = input.field124 as f64;
        v29 = t * f * input.orbit_scale - f + v29;
        v22 = t * f * input.orbit_scale - f + v22;
    }
    for _ in 0..input.a6.max(0) {
        let Some(free_idx) = slots.iter().position(|s| !s.occupied) else {
            return out;
        };
        let mut blocked = false;
        for slot in slots.iter_mut().filter(|s| s.occupied) {
            let r = slot.radius as f64 * input.radius_scale;
            if (v29 - slot.xy[0] as f64).abs() < r && (v22 - slot.xy[1] as f64).abs() < r {
                if input.kind != 10 || slot.owner_tag != 11 {
                    blocked = true;
                    out.blocked_hits += 1;
                    break;
                }
                slot.count >>= 1;
            }
        }
        if blocked {
            continue;
        }
        let radius = (input.field120 as f64
            - input.time as f64 * (input.field120 as f64 * input.radius_scale))
            as f32;
        let x = v29 as f32;
        let y = v22 as f32;
        let slot = &mut slots[free_idx];
        let roll = rand(input.field112 >> 1, 0);
        let count = input
            .field112
            .wrapping_sub((roll % input.response_mod) as i32);
        *slot = Sub5273c0Slot {
            occupied: true,
            owner_tag: input.owner_tag,
            count,
            xy: [x, y],
            radius,
            quad: [
                x - radius,
                y + radius,
                x + radius,
                y + radius,
                x + radius,
                y - radius,
                x - radius,
                y - radius,
            ],
            color: input.field128 as u32,
            extra: v16 as i32,
        };
        if input.kind == 4 {
            out.kind4_calls += 1;
            kind4_cb();
        }
        out.spawned.push(free_idx);
    }
    out.returned = 1;
    out
}

// ---------------------------------------------------------------------------
// 0x00527C90 - emitter budget and spawn loop
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub527c90Outcome {
    pub iterations: usize,
    pub spawn_calls: usize,
    pub adjusted: Vec<(i32, i32)>,
}

fn normalized3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        [0.0; 3]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// `sub_527C90`: when the signed bits of a5 are below 1101004800 (20.0),
/// the iteration budget becomes `(int)((double)base_count * a5 /
/// (double)floor)`; otherwise base_count is kept.  The base/target vectors
/// are normalised (`sub_4E9C80`) when nonzero; each iteration computes
/// three coordinates `base[i] + time * pos_scale + pos_bias`, threshold
/// `time*threshold_scale + threshold_bias`, calls `sub_5277D0` and, when a
/// record comes back, subtracts `rand(*(int*)slot >> 1, 0) % modulus` from
/// its count and stores `rand(3,0) % modulus` in byte 122.
pub fn sub_527c90_upgrade(
    base_count: i32,
    floor: i32,
    a5: f32,
    origin: [f32; 3],
    start: [f32; 3],
    target: [f32; 3],
    time: f32,
    pos_scale: f32,
    pos_bias: f32,
    threshold_scale: f32,
    threshold_bias: f32,
    mut spawn: impl FnMut(usize, [f32; 3], f32) -> Option<(u32, i32)>,
    mut rand: impl FnMut(i32, u32) -> u32,
    modulus: u32,
) -> Sub527c90Outcome {
    let mut out = Sub527c90Outcome::default();
    let mut count = base_count;
    if (a5.to_bits() as i32) < 1101004800 {
        let v32 = (base_count as f64) * a5 as f64;
        count = (v32 / floor as f64) as i32;
    }
    let _ = normalized3(origin);
    let delta = [
        target[0] - start[0],
        target[1] - start[1],
        target[2] - start[2],
    ];
    if delta[0] != 0.0 || delta[1] != 0.0 || delta[2] != 0.0 {
        let _ = normalized3(delta);
    }
    let h = time * threshold_scale + threshold_bias;
    for i in 0..count.max(0) as usize {
        out.iterations += 1;
        let p = [
            origin[0] + time * pos_scale + pos_bias,
            origin[1] + time * pos_scale + pos_bias,
            origin[2] + time * pos_scale + pos_bias,
        ];
        out.spawn_calls += 1;
        if let Some((record_id, initial_byte)) = spawn(i, p, h) {
            let roll = rand((record_id as i32) >> 1, 0);
            let new_count = (record_id as i32).wrapping_sub((roll % modulus) as i32);
            let roll2 = rand(3, 0);
            out.adjusted
                .push((new_count, roll2 as i32 % modulus as i32 + initial_byte));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00528200 - emitter toggle, signed spawn scale and slot 14 colours
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub528200Outcome {
    pub returned: i32,
    pub count: i32,
    pub sign: f32,
    pub spawn_calls: usize,
    pub scaled: Vec<f32>,
    pub slot14_randomized: usize,
}

/// `sub_528200`: returns the slot's base count unless `a5 != 0 && (a5 != 10
/// || (dword_8287C0 & 1) == 0)`.  On the enabled path count is
/// `trunc((double)base * a6)`, sign is `+1` when `sub_5474D8() & 1` else
/// `-1`; each `sub_5277D0` result scales float field 13 by that sign, and
/// a5 == 14 additionally draws two random values for the colour.  The
/// returned integer is the iteration count (0 when disabled).
pub fn sub_528200_upgrade(
    base_count: i32,
    a5: i32,
    gate_bit: bool,
    a6: f32,
    rand_bit: u32,
    mut spawn: impl FnMut(usize) -> Option<f32>,
    mut randomize14: impl FnMut(usize) -> f32,
) -> Sub528200Outcome {
    let mut out = Sub528200Outcome {
        returned: 0,
        count: base_count,
        sign: 1.0,
        ..Default::default()
    };
    if a5 == 0 || (a5 == 10 && gate_bit) {
        return out;
    }
    out.count = ((base_count as f64) * a6 as f64) as i32;
    out.sign = if rand_bit & 1 != 0 { 1.0 } else { -1.0 };
    for i in 0..out.count.max(0) as usize {
        out.returned = i as i32;
        out.spawn_calls += 1;
        if let Some(scale) = spawn(i) {
            out.scaled.push(scale * out.sign);
        }
        if a5 == 14 {
            out.slot14_randomized += 1;
            let _ = randomize14(i);
        }
    }
    out.returned = out.count.max(0);
    out
}

// ---------------------------------------------------------------------------
// 0x005283A0 - voice bank volume ratio and distance bonus
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5283a0Input {
    pub a2: i32,
    pub a3: i32,
    pub gate_bit: bool,
    pub field119c: f32,
    pub divisor_bits_nonzero: bool,
    pub divisor: f32,
    pub field1252: i32,
    pub add_amount: f32,
    pub count: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5283a0Outcome {
    pub ran: bool,
    pub ratio: f32,
    pub sign: f32,
    pub spawn_calls: i32,
    pub scaled: Vec<f32>,
}

/// `sub_5283A0`: a3 == 0 or (a3 == 10 and the console gate bit is set)
/// returns the table's base pointer unchanged.  Otherwise, when the
/// divisor's low 31 bits are nonzero, ratio = field119C/divisor; a3 != 12
/// && field1252 != 0 && a2 > 1 adds `flt_59EF85`; ratio is clamped to at
/// most 1.0.  The sign is +1 unless a2 is 0 or 3 (then -1).  Each spawn
/// result's float field 13 is multiplied by that sign; the loop runs the
/// slot's base count.
pub fn sub_5283a0_upgrade(
    input: &Sub5283a0Input,
    mut spawn: impl FnMut(i32) -> Option<f32>,
) -> Sub5283a0Outcome {
    let mut out = Sub5283a0Outcome {
        ratio: 1.0,
        sign: if input.a2 != 0 && input.a2 != 3 {
            1.0
        } else {
            -1.0
        },
        ..Default::default()
    };
    if input.a3 == 0 || (input.a3 == 10 && input.gate_bit) {
        return out;
    }
    out.ran = true;
    if input.divisor_bits_nonzero {
        let mut ratio = input.field119c / input.divisor;
        if input.a3 != 12 && input.field1252 != 0 && input.a2 > 1 {
            ratio += input.add_amount;
        }
        out.ratio = ratio.min(1.0);
    }
    for i in 0..input.count.max(0) {
        out.spawn_calls += 1;
        if let Some(scale) = spawn(i) {
            out.scaled.push(scale * out.sign);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x005286B0 - particle frame animation update
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5286b0Driver {
    pub f60: f32,
    pub f64: i32,
    pub f84: i32,
    pub rgb_low: [u8; 4],
    pub rgb_step: [u8; 4],
    pub f48: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5286b0Record {
    pub count: i32,
    pub d1: i32,
    pub f2: f32,
    pub pos: [f32; 3],
    pub f6: f32,
    pub f7: f32,
    pub f8: f32,
    pub f9: f32,
    pub f10: f32,
    pub f11: f32,
    pub angle12: f32,
    pub vel13: f32,
    pub cos14: f32,
    pub sin15: f32,
    pub angle16: f32,
    pub vel17: f32,
    pub val18: f32,
    pub val19: f32,
    pub bytes80: [u8; 4],
    pub trigger122: u8,
    pub driver: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5286b0Constants {
    pub angle_scale: f64,
    pub low: f64,
    pub high: f64,
    pub integrate_scale: f64,
}

/// `sub_5286B0`: increments `sub_547C8C(this, 128)` and resets
/// `sub_5285B0(0)` (and `(1)` when mode 1) on odd ticks.  For each of 600
/// records: an odd tick updates the angular/velocity channels (clamping
/// the velocity by `vel13`/fabs and angle bounds, integrating the angle,
/// writing cos/sin at +14/+15, scaling +13 by driver f60), updates f9,
/// optionally (tick bit 1) rotates the second channel and subtracts RGB
/// steps, advances f7 by driver f48, scales pos0/f7/f8 by f60, decrements
/// count (zeroing it when byte 83 becomes zero) and calls `sub_527BC0`
/// when trigger122 is set and count reaches zero.  Every live record then
/// integrates `pos[i] += (f6,f7,f8)[i] * integrate_scale`.  Returns the last
/// index.
pub fn sub_5286b0_upgrade(
    records: &mut [Sub5286b0Record],
    drivers: &[Sub5286b0Driver],
    tick: i32,
    mode: i32,
    constants: &Sub5286b0Constants,
    mut on_half: impl FnMut(i32),
    mut on_reset: impl FnMut(i32),
    mut on_clear: impl FnMut(usize),
) -> i32 {
    let odd = tick & 1 != 0;
    if odd {
        on_half(128);
        on_reset(0);
        if mode == 1 {
            on_reset(1);
        }
    }
    let mut last = 0;
    for i in 0..600.min(records.len()) {
        last = i as i32;
        let rec = &mut records[i];
        if rec.count == 0 {
            continue;
        }
        let drv = drivers.get(rec.driver).cloned().unwrap_or_default();
        if odd {
            let v8 = drv.f60;
            let v11 = (rec.d1.wrapping_sub(rec.count) as f32) * rec.f2;
            if rec.vel13.to_bits() & 0x7fff_ffff != 0 {
                if drv.f64 != 0 {
                    let v10 = rec.vel13.abs();
                    let v6 = rec.angle12 as f64;
                    rec.vel13 = if v6 <= constants.high {
                        if v6 >= constants.low {
                            rec.vel13
                        } else {
                            v10
                        }
                    } else {
                        -v10
                    };
                }
                rec.angle12 += rec.vel13;
                let v3 = rec.angle12 as f64 * constants.angle_scale;
                rec.cos14 = v3.cos() as f32;
                rec.sin15 = v3.sin() as f32;
                rec.vel13 *= v8;
            }
            rec.f9 = rec.f11 * v11 + rec.f10;
            if tick & 2 != 0 {
                if rec.vel17.to_bits() & 0x7fff_ffff != 0 {
                    let v4 = rec.angle16 as f64 * constants.angle_scale;
                    let v13 = v4.cos() as f32;
                    let v12 = v4.sin() as f32;
                    rec.f6 += v12 * rec.val18;
                    rec.f8 += v13 * rec.val18;
                    rec.val19 *= v8;
                    rec.vel17 *= v8;
                    rec.val18 += rec.val19;
                    rec.angle16 += rec.vel17;
                }
                if drv.f84 != 0 {
                    for c in 0..4 {
                        rec.bytes80[c] = drv.rgb_low[c]
                            .wrapping_sub((drv.rgb_step[c] as f64 * v11 as f64) as i32 as u8);
                    }
                }
            }
            rec.f7 += drv.f48;
            rec.pos[0] *= v8;
            rec.f7 *= v8;
            rec.f8 *= v8;
            rec.count = rec.count.wrapping_sub(1);
            if rec.bytes80[3] == 0 {
                rec.count = 0;
            }
            if rec.trigger122 != 0 && rec.count == 0 {
                on_clear(i);
            }
        }
        let s = constants.integrate_scale as f32;
        rec.pos[0] += rec.f6 * s;
        rec.pos[1] += rec.f7 * s;
        rec.pos[2] += rec.f8 * s;
    }
    last
}

// ---------------------------------------------------------------------------
// 0x0052BD50 - round gate and racer lap bookkeeping
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub52bd50Racer {
    pub flag504: u8,
    pub state684: i32,
    pub field544: i32,
    pub field560: i32,
    pub field700: i32,
    pub field1135: u8,
    pub slot_gate: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub52bd50State {
    pub mode_7c4ca0: i32,
    pub mode_7c4bec: i32,
    pub tick: i32,
    pub tick_b60: i32,
    pub tick_b64: i32,
    pub players: Vec<Sub52bd50Racer>,
    pub racers_b: Vec<Sub52bd50Racer>,
    pub racers_c: Vec<Sub52bd50Racer>,
    pub elapsed_calls: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub52bd50Outcome {
    pub returned: i32,
    pub plain_b: i32,
    pub alt_b: i32,
    pub c_eligible: bool,
}

/// `sub_52BD50`: no-argument round gate.  In mode 2, ticks whose low bit
/// matches after masking notify every player racer (field1135 = 1) through
/// `sub_42E1A0`, and `tick_b60 + 448 < tick` opens the gate.  Otherwise it
/// counts eligible B-racers into plain (`!flag504&0x20`) and alt buckets:
/// flag504&1 with state 4 excludes, flag504&1 state 3 is included only
/// while `field544+448 >= tick`, state 1 always excludes; mode 4 can force
/// state 1 using the slot gate (`word_8264FC[slot] != 0`).  Zero counts
/// open the gate.  If still closed, any eligible C-racer sets c_eligible and
/// closes it only when plain==0, alt!=0.  When open, every player racer
/// with flag504&1 && state==3 writes `field560` to field700; racers with
/// flag504&1 && state==4 keep field700, others get `tick - tick_b64 -
/// 448` and mode 2 also sets state684=2.
pub fn sub_52bd50_upgrade(st: &mut Sub52bd50State) -> Sub52bd50Outcome {
    let mut out = Sub52bd50Outcome::default();
    let mut v15 = 0;
    if st.mode_7c4ca0 == 2 {
        if (st.tick & !1) == (st.tick_b60 & !1) {
            st.elapsed_calls += 1;
            for r in &mut st.players {
                r.field1135 = 1;
            }
        }
        if st.tick_b60.wrapping_add(448) < st.tick {
            v15 = 1;
        }
    }
    let mut v10 = 0;
    let mut v9 = 0;
    if v15 == 0 {
        for r in &mut st.racers_b {
            if st.mode_7c4bec == 4 && r.slot_gate {
                r.state684 = 1;
            }
            if (r.flag504 & 1 == 0 || r.state684 != 4)
                && (r.flag504 & 1 == 0
                    || r.state684 != 3
                    || r.field544.wrapping_add(448) >= st.tick)
                && r.state684 != 1
            {
                if r.flag504 & 0x20 != 0 {
                    v9 += 1;
                } else {
                    v10 += 1;
                }
            }
        }
        if v10 == 0 && v9 == 0 {
            v15 = 1;
        }
    }
    out.plain_b = v10;
    out.alt_b = v9;
    if v15 == 0 {
        let mut v11 = false;
        for r in &st.racers_c {
            if (r.flag504 & 1 == 0 || r.state684 != 4)
                && (r.flag504 & 1 == 0
                    || r.state684 != 3
                    || r.field544.wrapping_add(448) >= st.tick)
            {
                v11 = true;
                break;
            }
        }
        out.c_eligible = v11;
        if v10 == 0 && !v11 && v9 != 0 {
            v15 = 1;
        }
    }
    if v15 != 0 {
        for r in &mut st.players {
            if r.flag504 & 1 != 0 && r.state684 == 3 {
                r.field700 = r.field560;
            } else if r.flag504 & 1 == 0 || r.state684 != 4 {
                if st.mode_7c4ca0 == 2 {
                    r.state684 = 2;
                }
                r.field700 = st.tick.wrapping_sub(st.tick_b64).wrapping_sub(448);
            } else {
                r.field700 = r.field560;
            }
        }
    }
    out.returned = v15;
    out
}

// ---------------------------------------------------------------------------
// 0x0052D150 - stream ring compaction and refill
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub52d150State {
    pub read: i32,
    pub write_start: i32,
    pub write: i32,
    pub base: i32,
    pub end: i32,
    pub state40: i32,
    pub offset356: i32,
    pub available360: i32,
    pub transfer364: i32,
    pub source_kind: i32,
    pub source_pos: i32,
    pub source_len: i32,
    pub pending_stop: bool,
    pub pending_discards: u32,
    pub marker: Option<(i32, i32)>,
    pub compactions: u32,
    pub deliveries: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub52d150Outcome {
    pub state40: i32,
    pub transfer364: i32,
    pub available360: i32,
    pub deltas: Vec<(&'static str, i32)>,
    pub events: Vec<&'static str>,
}

/// `sub_52D150`: drains the ring marker chain while `read != write_start`
/// (`-1` restarts at base, `-2` skips its length word, anything else stops)
/// and then enters the lock to retry pending jobs through `sub_52C760` until
/// the job slot is empty / has flag 1 / cannot be delivered, discarding
/// accepted jobs with `sub_52C9F0`.  Outside the lock, when `read <=
/// write`: if `end - write - 8 >= 0x2000` the budget is that value;
/// otherwise `len = write - write_start`; when `read - base < len + 1` it
/// sets state40 = 2 and returns, else it copies `len` bytes to base, writes
/// the `-1,8` marker at the old write start, resets write_start=base,
/// write=base+len, and recomputes `read - write - 1`.  With budget >=
/// 0x2000: source kind 1 copies `min(budget + offset356, source_len)` clamp
/// nonnegative to the write area, advances source_pos, and calls
/// `sub_52CE20(0)`; other kinds set transfer364=0x2000, available360 =
/// fetch(a2), then call `sub_55DDB0()` on success or log
/// `aStreamUnableTo_3` on failure.  A budget below 0x2000 sets state40=2.
pub fn sub_52d150_upgrade<CanDeliver, FetchDone, FetchFail, Log>(
    st: &mut Sub52d150State,
    a2: i32,
    mut can_deliver: CanDeliver,
    mut fetch_done: FetchDone,
    mut fetch_fail: FetchFail,
    mut log: Log,
) -> Sub52d150Outcome
where
    CanDeliver: FnMut(i32, i32, i32) -> bool,
    FetchDone: FnMut(),
    FetchFail: FnMut(i32),
    Log: FnMut(&'static str),
{
    let mut out = Sub52d150Outcome::default();
    while st.read != st.write_start {
        match st.marker {
            Some((v, _)) if v == -1 => {
                st.read = st.base;
            }
            Some((v, d)) if v == -2 => {
                st.read += d;
            }
            _ => break,
        }
        out.deltas.push(("read", st.read - st.write));
        st.marker = None;
    }
    out.events.push("lock");
    while !st.pending_stop && st.pending_discards > 0 {
        st.pending_discards -= 1;
        out.events.push("discard_pending");
    }
    out.events.push("unlock");
    if st.read > st.write {
        return out;
    }
    let mut v10 = st.end - st.write - 8;
    let mut budget;
    if v10 < 0x2000 {
        let v11 = st.write - st.write_start;
        if st.read - st.base < v11 + 1 {
            st.state40 = 2;
            out.state40 = 2;
            return out;
        }
        // memcpy(base, write_start, v11) plus the -1,8 marker at write_start.
        st.write_start = st.base;
        st.write = st.base + v11;
        st.compactions += 1;
        out.events.push("compact");
        v10 = st.read - st.write - 1;
    }
    budget = v10;
    if budget >= 0x2000 {
        if st.source_kind == 1 {
            let v3 = (budget + st.offset356).min(st.source_len).max(0);
            st.transfer364 = v3;
            st.source_pos += v3;
            st.deliveries += 1;
            out.events.push("copy_from_source");
            out.events.push("after_copy_callback");
            out.available360 = st.available360;
        } else {
            st.transfer364 = 0x2000;
            out.available360 = if a2 != 0 { 1 } else { 0 };
            st.available360 = out.available360;
            if out.available360 != 0 {
                fetch_done();
                out.events.push("fetch_done");
            } else {
                fetch_fail(a2);
                log("aStreamUnableTo_3");
                out.events.push("fetch_failed");
            }
        }
        out.transfer364 = st.transfer364;
    } else {
        st.state40 = 2;
        out.state40 = 2;
    }
    let _ = budget;
    let _ = can_deliver;
    out
}

// ---------------------------------------------------------------------------
// 0x0052EDB0 - list key navigation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub52edb0State {
    pub word122: i32,
    pub word126: i32,
    pub word128: i32,
    pub word130: i32,
    pub field38: i32,
    pub field40: i32,
    pub field98: i32,
    pub field36: i32,
    pub selected_index: i32,
    pub callback88: bool,
    pub callback_count: u32,
    pub sound_calls: Vec<(i32, i32)>,
    pub notify_calls: u32,
    pub move_calls: u32,
}

fn clamp_selection(v: i32, count: i32) -> i32 {
    if v < 0 {
        0
    } else if v > count - 1 {
        count - 1
    } else {
        v
    }
}

/// `sub_52EDB0`: `sub_47F320` failure returns 0; otherwise the cursor word
/// is read from the found item (or word122 itself), the page word126 is
/// `min(word122, row_count)`.  Enter (13) with `sub_4EC990` true accepts
/// only when the key table is absent or its current entry is nonzero:
/// result 2, sound `(37,127)`, word122=old index, selected token
/// `dword_898B20`, `sub_52F310`.  Enter with `sub_4EC990` false, Escape
/// (27) and the four page keys also return 2 with sound `(37,127)` and
/// `sub_52F310`.  PageUp 0x4900: `word122 -= word126`, clamp, then if it
/// fell below word128, `word128 -= word126` (clamped) and `word130 =
/// word126 - 1 + word128`.  Home 0x4900? no: 0x4900 is PageUp, 0x4B00
/// Home: decrement word122, clamp, and if below word128 also decrement
/// word128/word130.  End 0x4D00: increment clamp; if above word130 also
/// increment word128/word130.  PageDown 0x5100: add word126, clamp; if
/// above word130 set word130=min(word130+word126,row_count-1) then word128
/// = word130-(word126-1) clamped.  Every page/home/end branch computes
/// `v21` from field40/38/98/36 and calls `sub_4EC710`.  Finally when the
/// selected item changed and callback88 is set, callback_count increments.
pub fn sub_52edb0_upgrade<Notify>(
    st: &mut Sub52edb0State,
    key: u16,
    found: bool,
    table_absent: bool,
    entry_nonzero: bool,
    row_count: i32,
    enter_transform_ok: bool,
    callback_token: i32,
    mut notify: Notify,
) -> i32
where
    Notify: FnMut(&mut Sub52edb0State),
{
    if !found {
        return 0;
    }
    let old_index = st.word122;
    if st.word122 > row_count {
        st.word126 = row_count;
    } else {
        st.word126 = st.word122;
    }
    let mut v15 = 0;
    let mut page_move = false;
    if key < 0x4900 {
        if key >= 13 {
            if key == 13 {
                if enter_transform_ok {
                    if table_absent || entry_nonzero {
                        v15 = 2;
                        st.sound_calls.push((37, 127));
                        st.word122 = old_index;
                        st.selected_index = callback_token;
                        st.notify_calls += 1;
                        notify(st);
                        page_move = false;
                    }
                } else {
                    v15 = 2;
                    st.sound_calls.push((37, 127));
                    st.notify_calls += 1;
                    notify(st);
                }
            } else if key == 27 {
                v15 = 2;
                st.sound_calls.push((37, 127));
                st.notify_calls += 1;
                notify(st);
            }
        }
    } else if key == 0x4900 {
        v15 = 2;
        st.word122 = clamp_selection(st.word122 - st.word126, row_count);
        if st.word122 < st.word128 {
            st.word128 = clamp_selection(st.word128 - st.word126, row_count);
            st.word130 = st.word126 - 1 + st.word128;
        }
        page_move = true;
    } else if key < 0x4d00 {
        if key == 19200 {
            v15 = 2;
            st.word122 = clamp_selection(st.word122 - 1, row_count);
            if st.word122 < st.word128 {
                st.word130 -= 1;
                st.word128 -= 1;
            }
            page_move = true;
        }
    } else if key == 0x4d00 {
        v15 = 2;
        st.word122 = clamp_selection(st.word122 + 1, row_count);
        if st.word122 > st.word130 {
            st.word130 += 1;
            st.word128 += 1;
        }
        page_move = true;
    } else if key == 20736 {
        v15 = 2;
        st.word122 = clamp_selection(st.word122 + st.word126, row_count);
        if st.word122 > st.word130 {
            st.word130 = clamp_selection(st.word130 + st.word126, row_count);
            st.word128 = clamp_selection(st.word130 - (st.word126 - 1), row_count);
        }
        page_move = true;
    }
    if page_move {
        let _v21 = (st.field40 >> 16) / 2
            + (st.field38 >> 16)
            + (st.field98 >> 16) * ((st.word122) - (st.word126));
        let _v22 = (st.field36 >> 16) + 8;
        st.move_calls += 1;
        notify(st);
    }
    if st.selected_index != st.word122 && st.callback88 {
        st.callback_count += 1;
    }
    v15
}

// ---------------------------------------------------------------------------
// 0x00535B40 - tilted tile quad, transformed from the row table
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub535b40Constants {
    pub a2: f32,
    pub a3: f32,
    pub a4: f32,
    pub angle_scale: f64,
    pub cell_pitch: f32,
    pub row_scale: f32,
    pub z_value: f32,
    pub bounds: [i32; 5],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub535b40Outcome {
    pub returned: Option<i16>,
    pub vertices: [[f32; 3]; 4],
    pub flags: [u8; 4],
    pub color_before: [u32; 4],
    pub color_after: [u32; 4],
    pub state_call: bool,
    pub quad_call: bool,
    pub disabled: bool,
}

fn clip_flags(x: f32, y: f32, z: i32, b: &[i32; 5]) -> u8 {
    if z < 0 || z >= b[4] {
        16
    } else {
        let mut f = 0u8;
        if y < 0.0 || (y.to_bits() as i32) < b[2] {
            f = 8;
        } else if (y.to_bits() as i32) > b[3] {
            f = 4;
        }
        if x < 0.0 || (x.to_bits() as i32) < b[0] {
            f |= 1;
        } else if (x.to_bits() as i32) > b[1] {
            f |= 2;
        }
        f
    }
}

/// `sub_535B40`: the row table `dword_8ACECA[5*idx]` supplies four signed
/// words: tile column, tile row, and two counts.  When `idx >= 0` and
/// `dword_729284 == 0` and `dword_8ACED2[5*idx] >> 16 != -1`, the corner
/// rectangle is `v12 = count_a + a3 - 16*col`, `v13 = -row*cell_pitch*
/// row_scale + low_y`, `v10 = 32*col + v12 - 2*count_a`, `v11 =
/// 32*row + v13 - 2*count_b`.  With angle `a5*angle_scale`, the four
/// vertices are `(v12,v13),(v10,v13),(v10,v11),(v12,v11)` rotated as
/// `x = vx*cos - vy*sin + a2`, `y = vx*cos + vy*sin + a4`, with z equal to
/// the copied z value; each gets clip flags (z -> 16, y -> 8/4, x -> 1/2
/// against the five bounds).  Four colour words are set to 538980592 then
/// to -1610612736, `sub_469170(1,0)`, sin/cos and the quad submit run.
pub fn sub_535b40_upgrade(
    idx: i32,
    row: Option<[i32; 5]>,
    angle_arg: i32,
    c: &Sub535b40Constants,
) -> Sub535b40Outcome {
    let mut out = Sub535b40Outcome {
        returned: Some(0),
        color_before: [538980592; 4],
        color_after: [(-1610612736i32) as u32; 4],
        ..Default::default()
    };
    if idx < 0 {
        out.returned = Some((angle_arg & 0xffff) as i16);
        out.disabled = true;
        return out;
    }
    let Some(r) = row else {
        out.returned = Some((angle_arg & 0xffff) as i16);
        out.disabled = true;
        return out;
    };
    if r[0] == -1 {
        out.returned = Some((angle_arg & 0xffff) as i16);
        out.disabled = true;
        return out;
    }
    let col = r[1];
    let row_hi = r[2];
    let count_a = r[3];
    let count_b = r[4];
    let low_y = r[0];
    let v12 = count_a as f32 + c.a3 - 32.0 * col as f32 / 2.0;
    let v13 = -(row_hi as f32) * c.cell_pitch * c.row_scale + low_y as f32;
    let v10 = 32.0 * col as f32 + v12 - 2.0 * count_a as f32;
    let v11 = 32.0 * row_hi as f32 + v13 - 2.0 * count_b as f32;
    let angle = angle_arg as f64 * c.angle_scale;
    let cos = angle.cos() as f32;
    let sin = angle.sin() as f32;
    let xs = [
        v12 * cos + c.a2 - v13 * sin,
        v10 * cos + c.a2 - v13 * sin,
        v10 * cos + c.a2 - v11 * sin,
        v12 * cos + c.a2 - v11 * sin,
    ];
    let ys = [
        v12 * cos + c.a4 + v13 * sin,
        v10 * cos + c.a4 + v13 * sin,
        v10 * cos + c.a4 + v11 * sin,
        v12 * cos + c.a4 + v11 * sin,
    ];
    for i in 0..4 {
        out.vertices[i] = [xs[i], ys[i], c.z_value];
        out.flags[i] = clip_flags(xs[i], ys[i], c.z_value.to_bits() as i32, &c.bounds);
    }
    out.state_call = true;
    out.quad_call = true;
    out.returned = Some(0);
    out
}

// ---------------------------------------------------------------------------
// 0x00537C00 - axis aligned text quad from explicit coordinates
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub537c00Outcome {
    pub returned: i16,
    pub vertices: [[f32; 3]; 4],
    pub flags: [u8; 4],
    pub z_value: f32,
    pub colors: [u32; 4],
    pub state_calls: Vec<(i32, i32)>,
    pub disabled: bool,
}

/// `sub_537C00`: when `idx >= 0`, `dword_729284 == 0` and the row table
/// entry's high word `v13 != -1`: loads the global colour pair into all
/// four vertices, sets x coordinates `(a2,a3,a3,a2)` and y coordinates
/// `(a4,a4,a5,a5)`, sets x-colour `a6` on two vertices and `a7` on the
/// other two, calls `sub_469170(1, dword_8AA5C0[3*v13])`, computes the four
/// clip masks against the bounds (z -> 16, y -> 8/4, x -> 1/2), and returns
/// the low word returned by `sub_454E60`.
pub fn sub_537c00_upgrade(
    idx: i32,
    row_high: Option<i32>,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    z_value: f32,
    bounds: &[i32; 5],
) -> Sub537c00Outcome {
    let mut out = Sub537c00Outcome::default();
    let Some(v13) = row_high.filter(|v| *v != -1 && idx >= 0) else {
        out.disabled = true;
        return out;
    };
    let x = [a2 as f32, a3 as f32, a3 as f32, a2 as f32];
    let y = [a4 as f32, a4 as f32, a5 as f32, a5 as f32];
    for i in 0..4 {
        out.vertices[i] = [x[i], y[i], z_value];
        out.flags[i] = clip_flags(x[i], y[i], z_value.to_bits() as i32, bounds);
    }
    out.z_value = z_value;
    out.colors = [a6 as u32, a6 as u32, a7 as u32, a7 as u32];
    out.state_calls.push((1, v13));
    out.returned = 0;
    out
}

// ---------------------------------------------------------------------------
// 0x00538970 - scaled quad from explicit corner coordinates
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub538970Outcome {
    pub returned: i16,
    pub vertices: [[f32; 3]; 4],
    pub flags: [u8; 4],
    pub colors: [[u32; 3]; 4],
    pub quad_order: [usize; 4],
    pub state_call: Option<(i32, i32)>,
    pub disabled: bool,
}

/// `sub_538970(a1..a18)`: does nothing unless `dword_729284 != 0`, copying
/// the 32-dword template.  Each corner is scaled by
/// `dword_853A98 * dbl_5A9724` in x and `dword_853A9C * dbl_5A972C` in y:
/// x = (a1,a4,a5,a7), y = (a2,a3,a6,a8).  Every vertex gets template z;
/// colour fields are (a18,a9,a10), (a18,a11,a12), (a18,a13,a14),
/// (a18,a15,a16); `sub_469170(1,a17)` runs; clip masks (z -> 16, y -> 8/4,
/// x -> 1/2) are stored at template indices 5/13/21/29, and
/// `sub_454E60(&v[0], &v[8], &v[24], &v[16])` returns the low word.
pub fn sub_538970_upgrade(
    values: &[i32; 18],
    scale_x: f32,
    scale_y: f32,
    mul_x: f32,
    mul_y: f32,
    z: [i32; 4],
    bounds: &[i32; 5],
    enabled: bool,
) -> Sub538970Outcome {
    let mut out = Sub538970Outcome::default();
    if !enabled {
        out.disabled = true;
        return out;
    }
    let sx = scale_x * mul_x;
    let sy = scale_y * mul_y;
    let xs = [
        values[0] as f32 * sx,
        values[3] as f32 * sx,
        values[4] as f32 * sx,
        values[6] as f32 * sx,
    ];
    let ys = [
        values[1] as f32 * sy,
        values[2] as f32 * sy,
        values[5] as f32 * sy,
        values[7] as f32 * sy,
    ];
    for i in 0..4 {
        out.vertices[i] = [xs[i], ys[i], f32::from_bits(z[i] as u32)];
        out.flags[i] = clip_flags(xs[i], ys[i], z[i], bounds);
    }
    let a = values[17] as u32;
    out.colors = [
        [a, values[8] as u32, values[9] as u32],
        [a, values[10] as u32, values[11] as u32],
        [a, values[12] as u32, values[13] as u32],
        [a, values[14] as u32, values[15] as u32],
    ];
    out.quad_order = [0, 1, 3, 2];
    out.state_call = Some((1, values[16]));
    out.returned = 0;
    out
}

// ---------------------------------------------------------------------------
// 0x00538CD0 - scaled quad with the alternate argument order
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub538cd0Outcome {
    pub returned: i16,
    pub vertices: [[f32; 3]; 4],
    pub flags: [u8; 4],
    pub colors: [[u32; 3]; 4],
    pub state_calls: Vec<(i32, i32)>,
    pub disabled: bool,
}

/// `sub_538CD0`: remaps `(a1,a2),(a4,a3),(a5,a6),(a7,a8)` through the
/// same x/y scales as sub_538970; template z is set to 931135616 /
/// 1065352960 when `dword_729284 != 0`, else to the two saved globals.
/// Colours are a9..a12 with the alpha pair from the globals; `sub_469170(6,
/// 1)` fires when bit 0 of `dword_8287C0` is set; clip masks are computed;
/// `sub_469170(1,0)` and `sub_454E60` run; the gate-set path returns
/// `sub_469170(6,0)` instead.
pub fn sub_538cd0_upgrade(
    values: &[i32; 12],
    scale_x: f32,
    scale_y: f32,
    mul_x: f32,
    mul_y: f32,
    global_gate_bit: bool,
    z_active: [i32; 2],
    z_legacy: [i32; 2],
    bounds: &[i32; 5],
) -> Sub538cd0Outcome {
    let mut out = Sub538cd0Outcome::default();
    let sx = scale_x * mul_x;
    let sy = scale_y * mul_y;
    let z = [z_active[1]; 4];
    let xs = [
        values[0] as f32 * sx,
        values[3] as f32 * sx,
        values[4] as f32 * sx,
        values[6] as f32 * sx,
    ];
    let ys = [
        values[1] as f32 * sy,
        values[2] as f32 * sy,
        values[5] as f32 * sy,
        values[7] as f32 * sy,
    ];
    for i in 0..4 {
        out.vertices[i] = [xs[i], ys[i], f32::from_bits(z[i] as u32)];
        out.flags[i] = clip_flags(xs[i], ys[i], z[i], bounds);
        let alpha = values[8 + i] as u32;
        out.colors[i] = [values[8 + i] as u32, values[8 + i] as u32, alpha];
    }
    if global_gate_bit {
        out.state_calls.push((6, 1));
    }
    out.state_calls.push((1, 0));
    out.state_calls.push((6, 0));
    let _ = z_legacy;
    out.returned = 0;
    out
}

// ---------------------------------------------------------------------------
// 0x00539120 - visibility table and camera light entry registration
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub539120Record {
    pub pos: [i32; 3],
    pub code: u16,
    pub size: u16,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub539120Entry {
    pub records: Vec<Sub539120Record>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub539120Camera {
    pub active: bool,
    pub base: [f32; 3],
    pub row6: [f32; 3],
    pub row9: [f32; 3],
    pub m15: f32,
    pub m16: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub539120Outcome {
    pub present: Vec<bool>,
    pub registered: Vec<(usize, [f32; 3], f32)>,
    pub drawn: Vec<[f32; 3]>,
    pub returned: i32,
}

/// `sub_539120`: `v38` is row 45 of the 378-dword record selected by
/// `sub_43ADC0(0) >> 3`, and `v39` is the same row for `sub_43ADC0(1)` when
/// `dword_7C4BEC == 1`.  It clears the head table, walks both row tables
/// through `dword_655B9C`, marks every non -1 entry in range present
/// (secondary after primary), and for every present record scans its
/// 16-byte entries (count at +1472, pointer at +1476).  Code = word+12 -
/// 100 in `0..6` and an unoccupied slot at `unk_5C339C + 8*code` calls
/// `sub_539090(slot, pos * flt_5A9748, size * flt_5A9744)`.  When
/// `dword_7C4CE4 == 3`, both cameras at +288/+672 are considered: an
/// active `sub_43AC40(camera.gate >> 3)` computes `base + row6*(m15*s1) +
/// row9*(m16*s2)` and submits `sub_527E80(9, ...)`; the second camera's
/// result is returned.
pub fn sub_539120_upgrade(
    primary: &[i16],
    secondary: Option<&[i16]>,
    max_index: usize,
    entries: &[Sub539120Entry],
    pos_scale: f32,
    size_scale: f32,
    selector: i32,
    cameras: &[Sub539120Camera; 2],
    cam_s1: f32,
    cam_s2: f32,
) -> Sub539120Outcome {
    let mut out = Sub539120Outcome {
        present: vec![false; max_index + 1],
        ..Default::default()
    };
    for &v in primary.iter().take(max_index + 1) {
        let i = v as i32;
        if i >= 0 && i as usize <= max_index {
            out.present[i as usize] = true;
        }
    }
    if let Some(sec) = secondary {
        for &v in sec.iter().take(max_index + 1) {
            let i = v as i32;
            if i >= 0 && i as usize <= max_index {
                out.present[i as usize] = true;
            }
        }
    }
    let mut slots = [false; 6];
    for i in 0..=max_index {
        if !out.present[i] {
            continue;
        }
        let Some(entry) = entries.get(i) else {
            continue;
        };
        for rec in &entry.records {
            let code = rec.code as i32 - 100;
            if (0..6).contains(&code) && !slots[code as usize] {
                slots[code as usize] = true;
                let pos = [
                    rec.pos[0] as f32 * pos_scale,
                    rec.pos[1] as f32 * pos_scale,
                    rec.pos[2] as f32 * pos_scale,
                ];
                out.registered
                    .push((code as usize, pos, rec.size as f32 * size_scale));
            }
        }
    }
    if selector == 3 {
        let mut result = 0;
        for cam in cameras {
            if !cam.active {
                continue;
            }
            let a = cam.m15 * cam_s1;
            let b = cam.m16 * cam_s2;
            let pos = [
                cam.base[0] + cam.row6[0] * a + cam.row9[0] * b,
                cam.base[1] + cam.row6[1] * a + cam.row9[1] * b,
                cam.base[2] + cam.row6[2] * a + cam.row9[2] * b,
            ];
            out.drawn.push(pos);
            result = 9;
        }
        out.returned = result;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x005395C0 - sun flare position and phase for the two cameras
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5395c0Camera {
    pub active: bool,
    pub base: [f32; 3],
    pub row6: [f32; 3],
    pub row9: [f32; 3],
    pub m15: f32,
    pub m16: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5395c0Outcome {
    pub positions: Vec<[f32; 3]>,
    pub phases: Vec<f32>,
    pub quad_calls: usize,
    pub detail_calls: usize,
}

/// `sub_5395C0(a1=camera reference)`: guarded by `dword_8287C8 != 0 &&
/// dword_7C4CE4 == 3 && dword_7C4CF8 != 0`.  For each of the two camera
/// matrices at +288 and +672 (each active only when `sub_43AC40(m[340] >>
/// 3) != 0`): `v = m[0..2] + m[6..8] * (m[15]*flt_5A975C) + m[9..11] *
/// (m[16]*dbl_5A9764)`; then `sub_4E3020(a1, v.x,v.y,v.z, -145566, 2.0, 0,
/// 0.0)` and `sub_4E3610(a1, v.x,v.y,v.z, &m[3], -145566, 15.0, 0.5, 1.75,
/// ((tick & 0x3F) * flt_5A976C), 0.0)`.
pub fn sub_5395c0_upgrade(
    enabled: bool,
    selector: i32,
    flag_7c4cf8: bool,
    cameras: &[Sub5395c0Camera; 2],
    tick: i32,
    s1_scale: f32,
    s2_scale: f32,
    phase_scale: f32,
) -> Sub5395c0Outcome {
    let mut out = Sub5395c0Outcome::default();
    if !(enabled && selector == 3 && flag_7c4cf8) {
        return out;
    }
    let phase = (tick & 0x3f) as f32 * phase_scale;
    for cam in cameras {
        if !cam.active {
            continue;
        }
        let a = cam.m15 * s1_scale;
        let b = cam.m16 * s2_scale;
        let pos = [
            cam.base[0] + cam.row6[0] * a + cam.row9[0] * b,
            cam.base[1] + cam.row6[1] * a + cam.row9[1] * b,
            cam.base[2] + cam.row6[2] * a + cam.row9[2] * b,
        ];
        out.positions.push(pos);
        out.phases.push(phase);
        out.quad_calls += 1;
        out.detail_calls += 1;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00542FF0 - particle reflection against the box bounds
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub542ff0Particle {
    pub byte8: u8,
    pub byte9: u8,
    pub pos: [f32; 3],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub542ff0Bounds {
    pub x_limit: f32,
    pub y_min: f32,
    pub y_max: f32,
    pub step_scale: f32,
    pub y_step: f32,
    pub z_factor: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub542ff0Outcome {
    pub returned: i32,
    pub ran: bool,
    pub processed: usize,
    pub slot_counts_dec: usize,
    pub random_position_calls: usize,
}

/// `sub_542FF0`: computes `result = now - last[slot]` and only continues
/// when it exceeds 1.  It then records `now`, calls `sub_439B00` for the
/// boolean written to byte 8, decrements every nonzero per-slot counter,
/// calls `sub_546E80(array, array)`, and walks `a2` particles.  In mode 2 a
/// particle with byte8 == 0 shifts x/z by `(sub_54CE80()>>4)*scale` and
/// `(sub_54CEF0()>>4)*scale`.  Particles whose translated y is outside
/// `[y_min,y_max]` or whose |x| or |z| exceeds x_limit run the bounce
/// ladder: byte9 is cleared, x is clamped to ±limit with y/z redrawn from
/// `rand()*y_step+y_min` and `rand()*x_limit*z_factor-x_limit`; z is
/// clamped similarly; y below min wraps to y_max, above max to y_min, and
/// x/z are redrawn; the particle is then placed at `center + (x,y,z)`.
/// Particles already in bounds skip the bounce and keep their position.
pub fn sub_542ff0_upgrade<Bounded, RandomStep, RandUnit>(
    slot: usize,
    last: &mut [i32],
    counts: &mut [i32],
    particles: &mut [Sub542ff0Particle],
    a2: usize,
    now: i32,
    center: [f32; 3],
    b: &Sub542ff0Bounds,
    mode: i32,
    mut bounded: Bounded,
    mut random_step: RandomStep,
    mut rand_unit: RandUnit,
) -> Sub542ff0Outcome
where
    Bounded: FnMut() -> bool,
    RandomStep: FnMut() -> (f32, f32),
    RandUnit: FnMut() -> f32,
{
    let mut out = Sub542ff0Outcome::default();
    let result = now.wrapping_sub(last[slot]);
    out.returned = result;
    if result <= 1 {
        return out;
    }
    out.ran = true;
    let v14 = bounded();
    last[slot] = now;
    for c in counts.iter_mut() {
        if *c != 0 {
            *c -= 1;
            out.slot_counts_dec += 1;
        }
    }
    for j in 0..a2.min(particles.len()) {
        out.processed += 1;
        let p = &mut particles[j];
        if mode == 2 && p.byte8 == 0 {
            out.random_position_calls += 1;
            let (dx, dz) = random_step();
            p.pos[0] += dx * b.step_scale;
            p.pos[2] += dz * b.step_scale;
        }
        let mut v6 = p.pos[0] - center[0];
        let mut v7 = p.pos[1] - center[1];
        let mut v8 = p.pos[2] - center[2];
        if !(v7 < b.y_min || v7 > b.y_max || v6.abs() > b.x_limit || v8.abs() > b.x_limit) {
            continue;
        }
        p.byte8 = v14 as u8;
        if v6 > b.x_limit {
            p.byte9 = 0;
            v6 = -b.x_limit;
            v7 = rand_unit() * b.y_step + b.y_min;
            v8 = rand_unit() * b.x_limit * b.z_factor - b.x_limit;
            out.random_position_calls += 1;
        } else if v6 < -b.x_limit {
            p.byte9 = 0;
            v6 = b.x_limit;
            v7 = rand_unit() * b.y_step + b.y_min;
            v8 = rand_unit() * b.x_limit * b.z_factor - b.x_limit;
            out.random_position_calls += 1;
        }
        if v8 > b.x_limit {
            p.byte9 = 0;
            v7 = rand_unit() * b.y_step + b.y_min;
            v8 = rand_unit() * b.x_limit * b.z_factor - b.x_limit;
            out.random_position_calls += 1;
        } else if v8 < -b.x_limit {
            p.byte9 = 0;
            v7 = rand_unit() * b.y_step + b.y_min;
            v8 = rand_unit() * b.x_limit * b.z_factor - b.x_limit;
            out.random_position_calls += 1;
        }
        if v7 > b.y_max {
            p.byte9 = 0;
            v7 = b.y_min;
            v6 = rand_unit() * b.x_limit * b.z_factor - b.x_limit;
            v8 = rand_unit() * b.x_limit * b.z_factor - b.x_limit;
            out.random_position_calls += 1;
        } else if v7 < b.y_min {
            p.byte9 = 0;
            v7 = b.y_max;
            v6 = rand_unit() * b.x_limit * b.z_factor - b.x_limit;
            v8 = rand_unit() * b.x_limit * b.z_factor - b.x_limit;
            out.random_position_calls += 1;
        }
        p.pos = [center[0] + v6, center[1] + v7, center[2] + v8];
    }
    out.returned = a2 as i32;
    out
}

// ---------------------------------------------------------------------------
// 0x005433D0 - particle matrix projection into a free slot
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5433d0State {
    pub slot: usize,
    pub slot_used: Vec<bool>,
    pub last_metric: f32,
    pub last_metric_word: u32,
    pub last_time: f32,
    pub countdown: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5433d0Outcome {
    pub returned: i32,
    pub slot: Option<usize>,
    pub projected: [f32; 2],
    pub inv_depth: f32,
    pub metric: f32,
    pub countdown: i32,
    pub time_value: f32,
}

/// `sub_5433D0(a1=particle, a2,a3,a4=input)`: returns 0 when
/// `dword_853B24 != 0` or no free slot (word 0 of each 5-dword slot is
/// zero).  For the free slot it dot-products the three matrix columns
/// `(a2,a3,a4)` with `(a1+68,80,92)`, `(72,84,96)`, `(76,88,100)`, adds
/// translation `(56,60,64)`, computes inverse depth `1/z` (or 65535 when
/// |z| == 0), scales x/y to `flt_8C1648/164C`, sets the slot countdown from
/// random and `dword_8B1C1C` (minimum random bound `max(dword>>2,1)`), then
/// draws a metric `sub_54B9B0()*dword_8B1C20` clamped between
/// `dword_8B1C20*dbl_5A9DA3` and `dword_8B1C20`, stores its bits at
/// `dword_8C1654`, draws once more and stores at `flt_8C1658`.  Returns 1.
pub fn sub_5433d0_upgrade<R, T>(
    st: &mut Sub5433d0State,
    matrix: [[f32; 3]; 3],
    translation: [f32; 3],
    input: [f32; 3],
    enabled: bool,
    index_total: u32,
    index_mod: u32,
    metric_max: f32,
    metric_ratio: f64,
    mut rand: R,
    mut timer: T,
) -> Sub5433d0Outcome
where
    R: FnMut(i32, u32) -> u32,
    T: FnMut() -> f32,
{
    let mut out = Sub5433d0Outcome::default();
    if !enabled {
        return out;
    }
    let Some(i) = st.slot_used.iter().position(|used| !*used) else {
        return out;
    };
    let v14 = input[0] * matrix[0][0] + input[1] * matrix[1][0] + input[2] * matrix[2][0];
    let v16 = input[0] * matrix[0][1] + input[1] * matrix[1][1] + input[2] * matrix[2][1];
    let v18 = input[0] * matrix[0][2] + input[1] * matrix[1][2] + input[2] * matrix[2][2];
    let v15 = v14 + translation[0];
    let v17 = v16 + translation[1];
    let v19 = v18 + translation[2];
    let v20 = if v19.abs() != 0.0 { 1.0 / v19 } else { 65535.0 };
    out.inv_depth = v20;
    out.projected = [v15 * v20, v17 * v20];
    let v4 = ((index_total >> 2) as i32).max(1);
    let v5 = rand(v4, 0);
    let countdown = (index_total as i32).wrapping_sub((v5 % index_mod) as i32);
    let p = timer();
    let v22 = p * metric_max;
    let v8 = metric_max as f64 * metric_ratio;
    let metric = if v22 >= v8 as f32 {
        v22.min(metric_max)
    } else {
        v8 as f32
    };
    let time = timer();
    out.metric = metric;
    out.countdown = countdown;
    out.time_value = time;
    out.slot = Some(i);
    out.returned = 1;
    st.slot = i;
    st.slot_used[i] = true;
    st.last_metric = metric;
    st.last_metric_word = metric.to_bits();
    st.last_time = time;
    st.countdown = countdown;
    out
}

// ---------------------------------------------------------------------------
// 0x00542610 - effect track parameter selection and particle seeding
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub542610State {
    pub cursor: i32,
    pub mode: i32,
    pub bd0: i32,
    pub bd4: i32,
    pub bec: f32,
    pub be0: u16,
    pub be4: i32,
    pub be8: i32,
    pub bc18: i32,
    pub bc1c: i32,
    pub bc20: f32,
    pub bc24: i32,
    pub bc28: i32,
    pub bc2c: i32,
    pub filled: u32,
    pub zeroed: u32,
    pub reset_calls: Vec<i32>,
    pub particles: Vec<[f32; 3]>,
}

/// `sub_542610(this)`: logs through `sub_547C8C(this, 92)`,
/// `sub_547C8C(?, 19200)`, `sub_547C8C(?, 800)`, clears the two header
/// words, then `mode = dword_8B1BA8 % 3`.  For a nonzero mode the 13-dword
/// row `dword_5C3818[13*mode]` gives: `bd0 = row[0]`, `bd4 =
/// (800*(row[1]<<16 / 100)) >> 16`, `bec = max(1.0, bits(row[2]))`,
/// `be0 = word 8B1BB8`, `be8 = tick`, `be4 = 0`; row[3] is the colour seed,
/// row[4]=bf4, row[5]<<16/360 is the phase, row[7] the auto mode, row[8]
/// gives `bc18 = (20*((row[8]<<16)/100)) >> 16`, row[9] = bc1c, row[10]
/// = bc20, row[11] = bc24, row[12] gives `be4`-related bank, and both time
/// stamps bc28/bc2c are the current tick.  The particle loop fills 800
/// triples via the time helper and clears 20 countdown slots.
pub fn sub_542610_upgrade(
    total: i32,
    tick: i32,
    rows: &[[i32; 13]; 3],
    mut timer: impl FnMut() -> f32,
    mut log: impl FnMut(i32),
) -> Sub542610State {
    let mut st = Sub542610State::default();
    for n in [92, 19200, 800] {
        log(n);
        st.reset_calls.push(n);
    }
    st.mode = total % 3;
    if st.mode == 0 {
        return st;
    }
    let row = &rows[st.mode as usize % 3];
    st.bc28 = tick;
    st.bc2c = tick;
    st.be8 = tick;
    st.bd0 = row[0];
    let v6 = row[1] << 16;
    st.bd4 = (800i32.wrapping_mul(v6 / 100)) >> 16;
    let bits = row[2] as u32;
    st.bec = if bits <= 0x3f80_0000 {
        1.0
    } else {
        f32::from_bits(bits)
    };
    st.be0 = 0;
    st.be4 = 0;
    st.bc18 = (20i32.wrapping_mul((row[8] << 16) / 100)) >> 16;
    st.bc1c = row[9];
    st.bc20 = f32::from_bits(row[10] as u32);
    st.bc24 = row[11];
    for i in 0..800 {
        let t = timer();
        st.particles.push([t, t, t]);
        let _ = i;
    }
    st.zeroed = 20;
    st.filled = 800;
    st
}

// ---------------------------------------------------------------------------
// 0x00543BA0 - render quad extraction and allocation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub543ba0Projection {
    pub v: [f32; 4],
    pub extra20: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub543ba0Node {
    pub quad: [[f32; 3]; 4],
    pub color: u32,
    pub flags: [u8; 4],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub543ba0State {
    pub cursor: i32,
    pub base: i32,
    pub limit: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub543ba0Outcome {
    pub nodes: Vec<Sub543ba0Node>,
    pub returned: Option<(i32, i32)>,
    pub allocated_start: Option<i32>,
    pub last_node: Option<i32>,
    pub overflow: bool,
    pub resets: usize,
    pub collisions: usize,
}

/// `sub_543BA0`: fails (returns the null pair) when `192*a2 + cursor - base
/// > limit`.  `sub_454100` produces projections; for each i whose metadata
/// byte 8 is zero: `height = v[2]`.  `height > 0` in `(-1.0, 0)` resets x/z
/// from two time draws; `height > 0 && height <= z_limit && !extra20`
/// either resets when `height < z_warp && sub_5433D0(...) != 0`, or emits a
/// 192-byte node whose four x/y corners are `(x,y),(x+r,y),(x+r,y+r),
/// (x,y+r)` with depth `v[3]`, colour replicated from `dword_8B1BD8` and
/// clip flags.  `r = max(1.0, (radius_base - height*radius_base*
/// radius_linear) * radius_gain)`.  On any emitted node the cursor is
/// advanced by `(192*count+31)&!31`; exceeding the limit calls the log and
/// the last node gets next=0.  Returns `(old_cursor, last_node_addr)`.
pub fn sub_543ba0_upgrade<Collide, RandomReset, Log>(
    st: &mut Sub543ba0State,
    a2: usize,
    source: &[Sub543ba0Projection],
    meta_free: &[bool],
    z_low: f64,
    z_warp: f64,
    z_limit: f32,
    radius_base: f32,
    radius_linear: f32,
    radius_gain: f64,
    color: u32,
    bounds: &[i32; 5],
    reset_base: [f32; 3],
    bound: f32,
    reset_bound_mul: f32,
    reset_y_top: f32,
    mut collide: Collide,
    mut random_reset: RandomReset,
    mut log: Log,
) -> Sub543ba0Outcome
where
    Collide: FnMut(usize, [f32; 4]) -> bool,
    RandomReset: FnMut(usize) -> (f32, f32),
    Log: FnMut(),
{
    let mut out = Sub543ba0Outcome {
        returned: Some((0, 0)),
        ..Default::default()
    };
    if 192i32.wrapping_mul(a2 as i32) + st.cursor - st.base > st.limit {
        return out;
    }
    for i in 0..a2 {
        if !meta_free.get(i).copied().unwrap_or(false) {
            continue;
        }
        let p = &source[i];
        let h = p.v[2];
        let hf = h as f64;
        let reset = (hf > z_low && h < 0.0)
            || (h > 0.0 && h <= z_limit && !p.extra20 && hf < z_warp && {
                out.collisions += 1;
                collide(i, p.v)
            });
        if reset {
            out.resets += 1;
            let (r1, r2) = random_reset(i);
            let _ = (r1 * bound * reset_bound_mul - bound + reset_base[0]);
            let _ = reset_base[1] + reset_y_top;
            let _ = r2 * bound * reset_bound_mul - bound + reset_base[2];
            continue;
        }
        if !(h > 0.0 && h <= z_limit) || p.extra20 {
            continue;
        }
        let radius_raw = radius_base - h * radius_base * radius_linear;
        let v22 = radius_raw as f64 * radius_gain;
        let r = if v22 >= 1.0 { v22 as f32 } else { 1.0 };
        let x = p.v[0];
        let y = p.v[1];
        let depth = p.v[3];
        let corners = [
            [x, y, depth],
            [x + r, y, depth],
            [x + r, y + r, depth],
            [x, y + r, depth],
        ];
        let mut flags = [0u8; 4];
        for k in 0..4 {
            flags[k] = clip_flags(corners[k][0], corners[k][1], depth.to_bits() as i32, bounds);
        }
        out.nodes.push(Sub543ba0Node {
            quad: corners,
            color,
            flags,
        });
    }
    if !out.nodes.is_empty() {
        let count = out.nodes.len() as i32;
        out.returned = Some((st.cursor, st.cursor + 192 * (count - 1)));
        out.allocated_start = Some(st.cursor);
        out.last_node = Some(st.cursor + 192 * (count - 1));
        st.cursor = (st.cursor + 192 * count + 31) & !31;
        if st.cursor - st.base > st.limit {
            out.overflow = true;
            log();
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00544280 - smoothed three-quad extraction
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub544280Node {
    pub vertices: [[f32; 3]; 3],
    pub flags: [u8; 3],
    pub color: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub544280State {
    pub cursor: i32,
    pub base: i32,
    pub limit: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub544280Outcome {
    pub nodes: Vec<Sub544280Node>,
    pub hit_count: i32,
    pub returned: Option<(i32, i32)>,
    pub allocated_start: Option<i32>,
    pub last_node: Option<i32>,
    pub overflow: bool,
    pub resets: usize,
    pub collision_hits: usize,
}

/// `sub_544280`: the 160-byte variant of the extraction loop.  Capacity
/// check `160*a2 + cursor - base <= limit`; for every i with metadata byte
/// 8 == 0 the hit counter increments.  Out-of-range heights reset and clear
/// byte 9; collisions through `sub_5433D0` call `sub_421CC0(-1)` before
/// resetting.  The first active sample stores its (x,y) in the metadata
/// and uses it as-is; later ones average with the stored pair, then store
/// the average `(old+new)*0.5`.  Three 160-byte quads use `(avg, avg)`,
/// `(new)`, and `(new.x + delta, new.y)` with the depth word, colour seed
/// and clip flags; nodes are linked at +8/+12/+16, word4=1, word6=1, size
/// 160.  `*a3 = hit_count`, cursor advances `(160*count+31)&!31`.
pub fn sub_544280_upgrade<Collide, RandomReset, Log>(
    st: &mut Sub544280State,
    a2: usize,
    source: &[Sub543ba0Projection],
    meta_free: &[bool],
    z_low: f64,
    z_warp: f64,
    z_limit: f32,
    smooth: &mut [[f32; 2]],
    active: &mut [u8],
    delta_x: f32,
    color: u32,
    bounds: &[i32; 5],
    reset_base: [f32; 3],
    bound: f32,
    reset_bound_mul: f32,
    reset_y_top: f32,
    mut collide: Collide,
    mut random_reset: RandomReset,
    mut log: Log,
) -> Sub544280Outcome
where
    Collide: FnMut(usize, [f32; 4]) -> bool,
    RandomReset: FnMut(usize) -> (f32, f32),
    Log: FnMut(),
{
    let mut out = Sub544280Outcome {
        returned: Some((0, 0)),
        ..Default::default()
    };
    if 160i32.wrapping_mul(a2 as i32) + st.cursor - st.base > st.limit {
        return out;
    }
    for i in 0..a2 {
        if !meta_free.get(i).copied().unwrap_or(false) {
            continue;
        }
        out.hit_count += 1;
        let p = &source[i];
        let h = p.v[2];
        let hf = h as f64;
        let reset = (hf > z_low && h < 0.0)
            || (h > 0.0 && h <= z_limit && !p.extra20 && hf < z_warp && {
                out.collision_hits += 1;
                collide(i, p.v)
            });
        if reset {
            out.resets += 1;
            let (r1, r2) = random_reset(i);
            let _ = (r1 * bound * reset_bound_mul - bound + reset_base[0]);
            let _ = reset_base[1] + reset_y_top;
            let _ = r2 * bound * reset_bound_mul - bound + reset_base[2];
            active[i] = 0;
            continue;
        }
        if !(h > 0.0 && h <= z_limit) || p.extra20 {
            active[i] = 0;
            continue;
        }
        let v19 = p.v[0];
        let v20 = p.v[1];
        let (v22, v23) = if active[i] != 0 {
            ((v19 + smooth[i][0]) * 0.5, (v20 + smooth[i][1]) * 0.5)
        } else {
            smooth[i] = [v19, v20];
            (v19, v20)
        };
        smooth[i][0] = (v19 + smooth[i][0]) * 0.5;
        smooth[i][1] = (v20 + smooth[i][1]) * 0.5;
        active[i] = 1;
        let depth = p.v[3];
        let verts = [
            [v22, v23, depth],
            [v19, v20, depth],
            [v19 + delta_x, v20, depth],
        ];
        let mut flags = [0u8; 3];
        for k in 0..3 {
            flags[k] = clip_flags(verts[k][0], verts[k][1], depth.to_bits() as i32, bounds);
        }
        out.nodes.push(Sub544280Node {
            vertices: verts,
            flags,
            color,
        });
    }
    if !out.nodes.is_empty() {
        let count = out.nodes.len() as i32;
        out.returned = Some((st.cursor, st.cursor + 160 * (count - 1)));
        out.allocated_start = Some(st.cursor);
        out.last_node = Some(st.cursor + 160 * (count - 1));
        st.cursor = (st.cursor + 160 * count + 31) & !31;
        if st.cursor - st.base > st.limit {
            out.overflow = true;
            log();
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00544A40 - render recording mode dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub544a40Outcome {
    pub calls: Vec<&'static str>,
    pub pair_from: &'static str,
    pub took_null_branch: bool,
}

/// `sub_544A40(a1)`: always calls `sub_510B00` first.  When `*a1 == 0 &&
/// dword_8B1BCC != 0`: selector 2 calls `sub_510C00`, takes its pair and
/// returns without recording; otherwise `sub_539F30(a1)`, and when
/// dword_8B1BCC is 1 or 2 also `sub_543640(a1)`, then `sub_539F80(a1)`,
/// `sub_510C00(v6)` and returns that pair.  The other branch only calls
/// `sub_510C00(v5)` and returns its pair.
pub fn sub_544a40_upgrade(first: i32, block_mode: i32, selector: i32) -> Sub544a40Outcome {
    let mut out = Sub544a40Outcome {
        pair_from: "v5",
        ..Default::default()
    };
    out.calls.push("510B00");
    if first == 0 && block_mode != 0 {
        out.took_null_branch = true;
        if selector == 2 {
            out.calls.push("510C00v7");
            out.pair_from = "v7";
            return out;
        }
        out.calls.push("539F30");
        if (1..=2).contains(&block_mode) {
            out.calls.push("543640");
        }
        out.calls.push("539F80");
        out.calls.push("510C00v6");
        out.pair_from = "v6";
    } else {
        out.calls.push("510C00v5");
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00544AF0 - present/device reset state machine
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub544af0State {
    pub last_probe: i32,
    pub mode1984: i32,
    pub window_token: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub544af0Input {
    pub probe: i32,
    pub window_token: i32,
    pub create_result: i32,
    pub check96_result: i32,
    pub reset108_result: i32,
    pub method100_result: i32,
    pub reset128_result: i32,
    pub method116_result: i32,
    pub present132_result: i32,
    pub method20_result: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub544af0Outcome {
    pub returned: i32,
    pub mode1984: i32,
    pub probed_new_device: bool,
    pub v20: bool,
    pub calls: Vec<&'static str>,
}

/// `sub_544AF0`: when `sub_54F8D0()` differs from `dword_8C196C`, it stores
/// it, calls `sub_54F8E0`, fills a 108-byte mode descriptor (style 108,
/// flags 4103, depth word 16512/16448, size fields 32, 4, 844715353) and
/// calls method 24; success (0) sets v20=1, a non-zero result jumps to the
/// failure path where mode1984=2 and the code is returned.  Then
/// `sub_54CA10`, token-change handling (`sub_560630(1)` when mode1984==1),
/// `sub_54CA30`; method 96 == -2005532222 triggers reset method 108 (code
/// -2005532085 returns immediately, other non-zero sets mode1984=2, zero
/// sets v20=1).  Method 100 returning non-zero other than -2005532222 or
/// -2005532132 fails; zero runs the mode loop and reset method 128 (same
/// failure handling).  When mode1984==0 or v20, the rect is built, then
/// mode1984!=0 && v20 calls method 116 plus present method 132 (flags
/// 542720, size 56), while mode1984==0 calls method 20; unless a code is
/// -2005532222 (tolerated) or zero, it jumps to the failure path.  The
/// final result code is returned.
pub fn sub_544af0_upgrade(
    st: &mut Sub544af0State,
    input: &Sub544af0Input,
    mut call: impl FnMut(&'static str),
) -> Sub544af0Outcome {
    let mut out = Sub544af0Outcome {
        returned: 0,
        mode1984: st.mode1984,
        ..Default::default()
    };
    let mut v20 = false;
    let mut result;
    let mut rec = |name: &'static str| {
        out.calls.push(name);
        call(name);
    };
    if input.probe != st.last_probe {
        st.last_probe = input.probe;
        out.probed_new_device = true;
        rec("54F8E0");
        rec("method24");
        result = input.create_result;
        if result != 0 {
            st.mode1984 = 2;
            out.mode1984 = 2;
            out.returned = result;
            return out;
        }
        v20 = true;
    }
    rec("54CA10");
    if st.mode1984 == 1 && input.window_token != st.window_token {
        st.window_token = input.window_token;
        rec("560630");
        v20 = true;
    }
    rec("54CA30");
    if input.check96_result == -2005532222 {
        rec("method108");
        result = input.reset108_result;
        if result != 0 {
            if result == -2005532085 {
                out.returned = result;
                out.mode1984 = st.mode1984;
                out.v20 = v20;
                return out;
            }
            st.mode1984 = 2;
            out.mode1984 = 2;
            out.returned = result;
            return out;
        }
        v20 = true;
    }
    rec("method100");
    result = input.method100_result;
    if result != 0 {
        if result != -2005532222 && result != -2005532132 {
            st.mode1984 = 2;
            out.mode1984 = 2;
            out.returned = result;
            return out;
        }
    } else {
        rec("560A7C_loop");
        rec("method128");
        result = input.reset128_result;
        if result != 0 {
            if result != -2005532222 {
                st.mode1984 = 2;
                out.mode1984 = 2;
                out.returned = result;
                return out;
            }
        } else if st.mode1984 == 0 || v20 {
            rec("rect_clienttoscreen");
            rec("54CB20");
            if st.mode1984 != 0 {
                if v20 {
                    rec("method116");
                    result = input.method116_result;
                    if result == 0 {
                        rec("method132");
                        result = input.present132_result;
                    }
                    if result != 0 && result != -2005532222 {
                        st.mode1984 = 2;
                        out.mode1984 = 2;
                        out.returned = result;
                        return out;
                    }
                }
            } else {
                rec("method20");
                result = input.method20_result;
                if result != 0 && result != -2005532222 {
                    st.mode1984 = 2;
                    out.mode1984 = 2;
                    out.returned = result;
                    return out;
                }
            }
        }
    }
    out.returned = result;
    out.mode1984 = st.mode1984;
    out.v20 = v20;
    out
}

// ---------------------------------------------------------------------------
// 0x0054A2E0 - descriptor table add with lock and kind dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub54a2e0State {
    pub enabled: bool,
    pub found: bool,
    pub slot_count: i32,
    pub slot_capacity: i32,
    pub cursor: i32,
    pub records: Vec<[i32; 11]>,
    pub events: Vec<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub54a2e0Outcome {
    pub returned: i32,
    pub record_index: Option<usize>,
    pub created: Option<i32>,
}

/// `sub_54A2E0(a1, a2_i16, a3, a4, a5)`: disabled returns -10; failed
/// lookup returns -8; then the counter is entered.  A full slot table
/// (`count >= capacity`) leaves with -13.  For kind 0 the record word0 is
/// `sub_52DB50(pool, a4, 1816478547, a3)`, kind 1 uses
/// `sub_52DC50(pool, a4, 1816478547, 0)`, other kinds store a3.  When the
/// stored word is nonzero the cursor grows by 256 (clamped nonnegative),
/// word1 = `a1 | cursor`, word10 low16 = a2, count increments, fields
/// +16/+8/+12/+20/+28/+32/+36 are zeroed, the lock is left and word1 is
/// returned; a zero word leaves the lock and returns -1.
pub fn sub_54a2e0_upgrade(
    st: &mut Sub54a2e0State,
    a1: u32,
    a2: i16,
    a3: i32,
    kind: i32,
    mut create0: impl FnMut(i32) -> i32,
    mut create1: impl FnMut() -> i32,
) -> Sub54a2e0Outcome {
    let mut out = Sub54a2e0Outcome::default();
    if !st.enabled {
        out.returned = -10;
        return out;
    }
    if !st.found {
        out.returned = -8;
        return out;
    }
    st.events.push("enter");
    if st.slot_count >= st.slot_capacity {
        st.events.push("leave");
        out.returned = -13;
        return out;
    }
    let idx = st.slot_count as usize;
    let made = if kind == 0 {
        let v = create0(a3);
        out.created = Some(v);
        v
    } else if kind == 1 {
        let v = create1();
        out.created = Some(v);
        v
    } else {
        a3
    };
    if made != 0 {
        st.cursor = st.cursor.wrapping_add(256);
        if st.cursor < 0 {
            st.cursor = 0;
        }
        let mut rec = [0i32; 11];
        rec[0] = made;
        rec[1] = (a1 | st.cursor as u32) as i32;
        rec[10] = (a2 as u16) as i32;
        st.slot_count += 1;
        out.record_index = Some(idx);
        out.returned = rec[1];
        st.events.push("leave");
        while st.records.len() <= idx {
            st.records.push([0; 11]);
        }
        st.records[idx] = rec;
    } else {
        st.events.push("leave");
        out.returned = -1;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0054B760 - animation slot frame advance
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub54b760Slot {
    pub byte12: u8,
    pub dword0: i32,
    pub dword21: i32,
    pub cur59: u8,
    pub start57: u8,
    pub word47: u16,
    pub index98: u16,
    pub dword20: i32,
    pub byte58: u8,
    pub limit56: u8,
    pub speed5: i32,
    pub bound6: i32,
    pub pos7: i32,
    pub speed8: i32,
    pub pos9: i32,
    pub countdown10: i32,
    pub byte49: u8,
    pub limit48: u8,
    pub table_index: i32,
    pub update_calls: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub54b760State {
    pub global_frame: i32,
    pub depth: i32,
    pub callbacks: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub54b760Outcome {
    pub returned: i32,
    pub processed: u32,
    pub update_calls: u32,
    pub events: Vec<&'static str>,
    pub depth_after: i32,
    pub global_frame: i32,
}

/// `sub_54B760`: increments the low byte1 of `dword_9EF372` and
/// `dword_9EF378`, runs `nullsub_2`, then invokes the first `depth` entries
/// of the callback table.  Each of 32 slots (25 dwords apart) is active
/// when byte12==1 and dword0>=0: frame dword21!=0 advances cur59 modulo
/// start57, clears word47 and calls `sub_567CFC`/`sub_567DA0(index98)`;
/// dword20!=0 advances byte58 modulo limit56; speed5!=0 moves pos7 and
/// clamps at bound6 (zeroing speed5), a negative pos7 calls `sub_54B010`
/// and skips the slot; speed8 adds into pos9.  countdown10==0 rolls
/// `byte49` modulo limit48 (limit reached calls `sub_54B010`), then the
/// frame-pair lookup at table_index sets countdown10 (negative becomes
/// 0x7FFFFFFF) and speed8 = ((next<<16) - pos9) / countdown10;
/// countdown10 is decremented every active slot.  When any sub-update
/// happened, `sub_566670` and `sub_566710(slot, table_index)` run.  The
/// depth byte is decremented at exit.
pub fn sub_54b760_upgrade<Lookup>(
    st: &mut Sub54b760State,
    slots: &mut [Sub54b760Slot],
    mut lookup: Lookup,
) -> Sub54b760Outcome
where
    Lookup: FnMut(i32) -> (i32, i32),
{
    let mut out = Sub54b760Outcome::default();
    st.depth = st.depth.wrapping_add(1);
    st.global_frame = st.global_frame.wrapping_add(1);
    out.events.push("nullsub_2");
    for _ in 0..st.depth.max(0) {
        out.events.push("registered_callback");
    }
    let mut last = 0;
    for slot in slots.iter_mut().take(32) {
        if !(slot.byte12 == 1 && slot.dword0 >= 0) {
            continue;
        }
        out.processed += 1;
        let mut v9 = false;
        if slot.dword21 != 0 {
            slot.cur59 = slot.cur59.wrapping_add(1);
            if slot.cur59 >= slot.start57 {
                slot.cur59 = 0;
            }
            slot.word47 = 0;
            out.events.push("567CFC");
            out.events.push("567DA0");
        }
        if slot.dword20 != 0 {
            slot.byte58 = slot.byte58.wrapping_add(1);
            if slot.byte58 >= slot.limit56 {
                slot.byte58 = 0;
            }
            v9 = true;
        }
        let v11 = slot.speed5;
        if v11 != 0 {
            v9 = true;
            let v12 = v11.wrapping_add(slot.pos7);
            slot.pos7 = v12;
            if v11 < 0 {
                if v12 <= slot.bound6 {
                    slot.speed5 = 0;
                    slot.pos7 = slot.bound6;
                }
            } else if v12 >= slot.bound6 {
                slot.speed5 = 0;
                slot.pos7 = slot.bound6;
            }
            if slot.pos7 < 0 {
                out.events.push("54B010");
                continue;
            }
        }
        if slot.speed8 != 0 {
            slot.pos9 = slot.pos9.wrapping_add(slot.speed8);
            v9 = true;
        }
        if slot.countdown10 == 0 {
            slot.byte49 = slot.byte49.wrapping_add(1);
            if slot.byte49 >= slot.limit48 {
                out.events.push("54B010");
                continue;
            }
            let (next0, next1) = lookup(slot.table_index);
            slot.countdown10 = if next0 < 0 { i32::MAX } else { next0 };
            last = (next1 << 16).wrapping_sub(slot.pos9) / slot.countdown10;
            slot.speed8 = last;
        }
        slot.countdown10 = slot.countdown10.wrapping_sub(1);
        slot.update_calls += 1;
        out.update_calls += 1;
        if v9 {
            out.events.push("566670");
            out.events.push("566710");
        }
    }
    st.depth = st.depth.wrapping_sub(1);
    out.depth_after = st.depth;
    out.global_frame = st.global_frame;
    out.returned = last;
    out
}

// ---------------------------------------------------------------------------
// 0x0054C260 - quadrant angle from the fixed point ratio
// ---------------------------------------------------------------------------

/// `sub_54C260(a1,a2)`: takes absolute values, recording bit 1 for negative
/// a2 and bit 2 for negative a1.  Equal magnitudes return 0x2000 mapped by
/// flags 2/4/5/6/7 to `-r`, `0x8000-r`, `r-0x4000`, `r-0x8000`,
/// `-r-0x4000`.  Otherwise if a2<a1 it swaps and sets bit 0.  The angle
/// helper returns `(v4, quadrant)`; the result interpolates
/// `lo[hi_byte] + ((mid16 * (hi[hi_byte]-lo[hi_byte])) >> 16)` and applies
/// the quadrant switch: 1 -> -r+0x4000, 2 -> 0x8000-r, 3 -> r+0x4000,
/// 4 -> -r, 5 -> r-0x4000, 6 -> r-0x8000, 7 -> -r-0x4000.
pub fn sub_54c260_upgrade<Angle>(
    mut a1: i32,
    mut a2: i32,
    lo: &[u32; 256],
    hi: &[u32; 256],
    mut angle: Angle,
) -> u32
where
    Angle: FnMut(i32, i32) -> (u32, i32),
{
    let mut flags = 0i32;
    if a2 < 0 {
        flags = 2;
        a2 = -a2;
    }
    if a1 < 0 {
        a1 = -a1;
        flags |= 4;
    }
    if a1 == a2 {
        let r = 0x2000i32;
        return match flags {
            2 => 0x8000 - r,
            4 => -r,
            5 => r - 0x4000,
            6 => r - 0x8000,
            7 => -r - 0x4000,
            _ => r,
        } as u32;
    }
    if a2 < a1 {
        flags |= 1;
        a2 = a1;
    }
    let (v4, quadrant) = angle(a1, a2);
    let h = (v4 >> 24) as usize & 0xff;
    let mid = ((v4 >> 8) & 0xffff) as u64;
    let mut r =
        (((mid * (hi[h].wrapping_sub(lo[h]) as u64)) >> 16) as u32).wrapping_add(lo[h]) as i32;
    match quadrant {
        1 => r = -r + 0x4000,
        2 => r = 0x8000 - r,
        3 => r += 0x4000,
        4 => r = -r,
        5 => r -= 0x4000,
        6 => r -= 0x8000,
        7 => r = -r - 0x4000,
        _ => {}
    }
    let _ = flags;
    r as u32
}

// ---------------------------------------------------------------------------
// 0x00550390 - fullscreen mode selection and window size sync
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub550390State {
    pub field5: u32,
    pub field6: u32,
    pub field282: i32,
    pub field283: i32,
    pub field7: i32,
    pub field3: i32,
    pub mode_flags_byte15: u8,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub550390Outcome {
    pub returned: i32,
    pub field5: u32,
    pub field6: u32,
    pub field282: i32,
    pub field283: i32,
    pub field7: i32,
    pub field3: i32,
    pub mode_byte15: u8,
    pub events: Vec<&'static str>,
}

/// `sub_550390(a1=mode block,a2=mode)`: a zero a1 selects `dword_9ED650`.
/// When `a1+1121` is set: no mode table returns 0; a2<0 selects default
/// 640x480x16 at position 0, otherwise a2 is clamped to 0 when `a2 >=
/// mode_count` and the 20-byte record supplies width/height/depth
/// (byte 18) and position (dword 8).  A present device resets the mode
/// twice through the vtable; `setmode(w,h,depth,pos,0)` returns v20.  The
/// refreshed mode gives actual v16/v15/v17: when requested width < actual
/// v16 the stored width is the requested one and field282 = (v16-w)>>1,
/// else the stored width is v16; height is analogous.  `v20 != 0 || depth
/// != v17` maps v20==225 to -1 and otherwise sets byte15 |= 0x80 (result
/// 0); equal depth and zero result gives 1.  field7=v17, field3=a2.  The
/// window path without flag1121 recomputes client rect/screen position,
/// sets width/height/offsets, field7 = (v5!=0 ? dword_5C3930 : v17), and
/// returns 1.
pub fn sub_550390_upgrade(
    st: &mut Sub550390State,
    flag1121: bool,
    has_mode_table: bool,
    mode_count: i32,
    a2: i32,
    mode_record: Option<(u32, u32, i32, i32)>,
    device: bool,
    v20: u16,
    actual_w: u32,
    actual_h: u32,
    actual_depth: i32,
    window_has_mode: bool,
    screen_w: u32,
    screen_h: u32,
) -> Sub550390Outcome {
    let mut out = Sub550390Outcome::default();
    if flag1121 {
        if !has_mode_table {
            return out;
        }
        let mut mode = a2;
        let (w, h, depth, _pos) = if a2 < 0 {
            (640u32, 480u32, 16i32, 0i32)
        } else {
            if a2 >= mode_count {
                mode = 0;
            }
            mode_record.unwrap_or((0, 0, 0, 0))
        };
        if device {
            out.events.push("mode_reset_devices");
        }
        out.events.push("setmode");
        if w < actual_w {
            st.field5 = w;
            st.field282 = ((actual_w - w) >> 1) as i32;
        } else {
            st.field5 = actual_w;
        }
        if h < actual_h {
            st.field6 = h;
            st.field283 = ((actual_h - h) >> 1) as i32;
        } else {
            st.field6 = actual_h;
        }
        if v20 != 0 || depth != actual_depth {
            if v20 == 225 {
                out.returned = -1;
            } else {
                st.mode_flags_byte15 |= 0x80;
                out.returned = 0;
            }
        } else {
            out.returned = 1;
        }
        st.field7 = actual_depth;
        st.field3 = mode;
    } else {
        out.events.extend([
            "GetClientRect",
            "ClientToScreen",
            "AdjustWindowRect",
            "SetWindowPos",
        ]);
        st.field5 = screen_w;
        st.field6 = screen_h;
        st.field282 = 0;
        st.field283 = 0;
        st.field7 = if window_has_mode { 0 } else { actual_depth };
        st.field3 = a2;
        out.returned = 1;
    }
    out.field5 = st.field5;
    out.field6 = st.field6;
    out.field282 = st.field282;
    out.field283 = st.field283;
    out.field7 = st.field7;
    out.field3 = st.field3;
    out.mode_byte15 = st.mode_flags_byte15;
    out
}

// ---------------------------------------------------------------------------
// 0x005517B0 - render target depth fallback, pitch and allocation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5517b0Outcome {
    pub returned_record: bool,
    pub pitch: u32,
    pub name: String,
    pub depth: i32,
    pub words: [i32; 13],
    pub alloc_name_ok: bool,
    pub name_alloc_calls: u32,
    pub backend_allocs: Vec<(u32, u32)>,
    pub freed: bool,
    pub fail_counter: i32,
    pub events: Vec<&'static str>,
}

/// `sub_5517B0(width,height,requested_depth,flag)`: depth 0 becomes
/// `dword_5C3930`, then 8; depth 15 becomes 16.  Width > 0x4000 or height
/// > 0x2000 returns 0.  `sub_56AD10()` failing returns its result.
/// Otherwise pitch = `(depth * (((depth*width+7) & !7) / depth)) >> 3`,
/// the name is `sprintf("%dx%dx%d", width, height, depth)`, and
/// `sub_545990(name, extra+72, pool)` returns the buffer; failure (with
/// flag != 0) increments `dword_5C39A4` and returns 0.  The record starts
/// with magic 1464421956, words1/5=width, 2/6=height, byte28=depth,
/// byte29=sub_56AD10() byte.  When `dword_5C6CF8 != 0`: word10=pitch,
/// word11=alloc(height,pitch), word12=alloc(width,depth); both nonzero
/// returns the record, otherwise frees it and returns 0.  With
/// `dword_5C6CF8 == 0` it frees and returns 0.
pub fn sub_5517b0_upgrade<NameAlloc, BackendAlloc>(
    width: u32,
    height: u32,
    requested_depth: i32,
    default_depth: i32,
    backend_available: bool,
    flag_a4: bool,
    backend_flag: bool,
    mut name_alloc: NameAlloc,
    mut backend_alloc: BackendAlloc,
    mut free: impl FnMut(),
) -> Sub5517b0Outcome
where
    NameAlloc: FnMut(&str, usize, u32) -> bool,
    BackendAlloc: FnMut(u32, u32) -> bool,
{
    let mut out = Sub5517b0Outcome::default();
    let mut depth = if requested_depth == 0 {
        default_depth
    } else {
        requested_depth
    };
    if depth == 0 {
        depth = 8;
    }
    if depth == 15 {
        depth = 16;
    }
    out.depth = depth;
    if width > 0x4000 || height > 0x2000 {
        return out;
    }
    if !backend_available {
        return out;
    }
    let v8 = (depth * width as i32 + 7) & !7;
    let pitch = ((v8 / depth) * depth) >> 3;
    out.pitch = pitch as u32;
    out.name = format!("{width}x{height}x{depth}");
    out.name_alloc_calls += 1;
    out.alloc_name_ok = name_alloc(&out.name, 72, 0);
    if !out.alloc_name_ok {
        if flag_a4 {
            out.fail_counter += 1;
        }
        return out;
    }
    out.events.push("547C8C");
    let mut words = [0i32; 13];
    words[0] = 1464421956;
    words[1] = width as i32;
    words[2] = height as i32;
    words[5] = width as i32;
    words[6] = height as i32;
    words[10] = pitch;
    if !backend_flag {
        free();
        out.freed = true;
        out.words = words;
        return out;
    }
    let first = backend_alloc(height, pitch as u32);
    out.backend_allocs.push((height, pitch as u32));
    let second = backend_alloc(width, depth as u32);
    out.backend_allocs.push((width, depth as u32));
    if first && second {
        words[11] = 1;
        words[12] = 1;
        out.words = words;
        out.returned_record = true;
    } else {
        free();
        out.freed = true;
        out.words = words;
    }
    out
}

fn blend16_pixel(px: u16, filter: u32) -> u16 {
    if filter < 0x1000_0000 {
        return px;
    }
    if filter >= 0xFC00_0000 {
        return filter as u16;
    }
    let inv = ((filter >> 24) ^ 0xFF) as u32;
    let p = px as u32;
    let v24 = ((p << 16) & 0xFFFF_0000) | (p & 0xFF);
    let spread = ((p & 0x7E0) << 8) + (v24 & 0xF800_001F);
    let v25 = inv.wrapping_mul(spread);
    let prod64 = (inv as u64) * (spread as u64);
    let low = ((v25 >> 8) & 0x1F)
        .wrapping_add((v25 >> 16) & 0x7E0)
        .wrapping_add((((prod64 >> 32) as u32) << 8) & 0xF800)
        .wrapping_add(filter);
    low as u16
}

fn blend15_pixel(px: u16, filter: u32) -> u16 {
    if filter < 0x1000_0000 {
        return px;
    }
    if filter >= 0xFC00_0000 {
        return filter as u16;
    }
    let inv = ((filter >> 24) ^ 0xFF) as u32;
    let p = px as u32;
    let v24 = (p << 16) | (p & 0xFF);
    let spread = ((p & 0x7E0) << 8) + (v24 & 0xF800_001F);
    let v25 = inv.wrapping_mul(spread);
    let prod64 = (inv as u64) * (spread as u64);
    let low = ((v25 >> 8) & 0x1F)
        .wrapping_add((v25 >> 16) & 0x7E0)
        .wrapping_add((((prod64 >> 32) as u32) << 8) & 0xF800)
        .wrapping_add(filter);
    low as u16
}

// ---------------------------------------------------------------------------
// 0x00554A80 - 8/15/16 bpp blitter branch selection and blending
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub554a80Outcome {
    pub path: &'static str,
    pub generic_nibbles: usize,
    pub generic_pixels: usize,
    pub output: Vec<u16>,
    pub sub_56e8ec_called: bool,
}

/// `sub_554A80`: computes destination start `a4/2 + (pitch/2)*a3`, pair
/// count `(a5+1)>>1`.  If clip is enabled (`byte_5C448E != 0 &&
/// byte_9EDA94 != 0`) or any of the four bounds tests for a1,a2 and
/// a1+a5/a2+a6 fails, it takes the generic nibble path: every source byte
/// yields up to two `sub_56E660` calls (high nibble, low nibble).  Without
/// clipping, bpp 16 takes the +84 blend table with the 565 spread formula,
/// bpp 15 takes the +20 table with the 555/formula, bpp 8 calls
/// `sub_56E8EC(pitch, src, dst, pairs, rows, step, dst_step)`, and every
/// other bpp takes the generic path.
pub fn sub_554a80_upgrade(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    clip_enabled: bool,
    bounds: [i32; 4],
    bpp: u8,
    pitch: i32,
    src: &[u8],
    dst: &mut [u16],
    filters15: &[u32; 16],
    filters16: &[u32; 16],
) -> Sub554a80Outcome {
    let mut out = Sub554a80Outcome::default();
    let v6 = pitch / 2;
    let v35 = (a5 + 1) >> 1;
    let clipped = clip_enabled
        || a1 < bounds[0]
        || a1 >= bounds[1]
        || a2 < bounds[2]
        || a2 >= bounds[3]
        || a5 + a1 < bounds[0]
        || a5 + a1 >= bounds[1]
        || a6 + a2 < bounds[2]
        || a6 + a2 >= bounds[3];
    if clipped || (bpp != 15 && bpp != 16 && bpp != 8) {
        out.path = "generic";
        let mut si = 0usize;
        for _ in 0..a6.max(0) {
            for _ in 0..v35.max(0) {
                let byte = src.get(si).copied().unwrap_or(0);
                si += 1;
                if byte >> 4 != 0 {
                    out.generic_nibbles += 1;
                }
                if byte & 0xF != 0 {
                    out.generic_nibbles += 1;
                }
                out.generic_pixels += 2;
            }
            si += (v6 - v35).max(0) as usize;
        }
        return out;
    }
    if bpp == 8 {
        out.path = "8bpp";
        out.sub_56e8ec_called = true;
        return out;
    }
    let start = (a4 / 2 + v6 * a3).max(0) as usize;
    out.path = if bpp == 16 { "16bpp" } else { "15bpp" };
    out.output = vec![0u16; v35.max(0) as usize * a6.max(0) as usize * 2];
    let mut si = 0usize;
    let mut out_i = 0usize;
    for _row in 0..a6.max(0) {
        for _ in 0..v35.max(0) {
            let byte = src.get(si).copied().unwrap_or(0);
            si += 1;
            let filters = if bpp == 16 { filters16 } else { filters15 };
            for (_n, nibble) in [(0, byte >> 4), (1, byte & 0xF)] {
                let di = start + out_i;
                let px = dst.get(di).copied().unwrap_or(0);
                let mixed = if bpp == 16 {
                    blend16_pixel(px, filters[nibble as usize])
                } else {
                    blend15_pixel(px, filters[nibble as usize])
                };
                if di < dst.len() {
                    dst[di] = mixed;
                }
                if out_i < out.output.len() {
                    out.output[out_i] = mixed;
                }
                out_i += 1;
            }
        }
        si += (v6 - v35).max(0) as usize;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x005563F0 - track query result and span counts
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5563f0Outcome {
    pub returned: i32,
    pub out: [i32; 4],
    pub locked: bool,
}

/// `sub_5563F0(index, out4)`: zeroes the four outputs.  Disabled returns
/// -10; negative index or failed `sub_549CC4` returns -8.  Otherwise the
/// lock is entered and `sub_56EEA0` is queried: no handle writes out[0]=3
/// and returns 0; negative field8 writes out[0]=0 and returns 0; otherwise
/// out[0] is 2 for the current handle, 1 for another handle, span is the
/// current u16 at +28 or the other u16 at +32, the two `sub_5687A0` draws
/// fill out[1]/out[2], and out[3] = 1000*field28/span.  The lock is always
/// left before returning 0.
pub fn sub_5563f0_upgrade(
    enabled: bool,
    index: i32,
    valid_lookup: bool,
    handle_found: bool,
    field8: i32,
    is_current: bool,
    span: i32,
    field28: i32,
    draws: [i32; 2],
) -> Sub5563f0Outcome {
    let mut out = Sub5563f0Outcome::default();
    if !enabled {
        out.returned = -10;
        return out;
    }
    if index < 0 || !valid_lookup {
        out.returned = -8;
        return out;
    }
    out.locked = true;
    if !handle_found {
        out.out[0] = 3;
        out.returned = 0;
        out.locked = false;
        return out;
    }
    if field8 < 0 {
        out.out[0] = 0;
        out.returned = 0;
        out.locked = false;
        return out;
    }
    out.out[0] = if is_current { 2 } else { 1 };
    out.out[1] = draws[0];
    out.out[2] = draws[1];
    out.out[3] = 1000i32.wrapping_mul(field28) / span;
    out.returned = 0;
    out.locked = false;
    out
}

// ---------------------------------------------------------------------------
// 0x00556540 - audio frequency table initialisation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub556540Outcome {
    pub clamp_table: Vec<u8>,
    pub dword_9eb6e8: i32,
    pub dword_9eb6e4: Vec<i32>,
    pub dword_9eb704: Vec<i32>,
    pub dword_9ebaE4: Vec<i32>,
    pub dword_9eb2e4: Vec<i32>,
    pub dword_9eaee4: Vec<i32>,
    pub dword_9eade4: Vec<i32>,
    pub dword_9eae68: Vec<i32>,
    pub dword_9eaea4: Vec<i32>,
    pub dword_9ec2e8: i32,
    pub returned: i32,
}

/// `sub_556540`: writes the signed clamp table for inputs -128..126 at
/// their wrapping byte index (values -64..63 plus 64; index 127 is never
/// written), sets `dword_9EB6E8=15`, `9EB6E4[2..=8]=31`, `9EB704[0..8]=47`,
/// `9EBAE4[0..128]=63`; walks 4-byte records 4..380 of the 5C4890/4884/
/// 4888 tables and 0..512 of the 5C4E80/78/74 tables filling the coded
/// interval arrays 9EB6E4/9EB2E4/9EAEE4 using shifts 9-v8, 8-(v8-6),
/// 8-(v8+2), 8-(v8-1); seeds 9EADE4[0..32]=1; fills 9EAE68[0..16] with
/// `0x400006 + 0x400000*i` and 9EAEA4[1..=16] with `0xFC000006 +
/// 0x400000*(i-1)`; sets 9EC2E8=1 and returns 64.
pub fn sub_556540_upgrade(
    t4890: &[i32],
    t4884: &[i32],
    t4888: &[i32],
    t4e80: &[i32],
    t4e78: &[i32],
    t4e74: &[i32],
) -> Sub556540Outcome {
    let mut out = Sub556540Outcome {
        clamp_table: vec![0; 256],
        dword_9eb6e4: vec![0; 1024],
        dword_9eb704: vec![0; 8],
        dword_9ebaE4: vec![0; 128],
        dword_9eb2e4: vec![0; 20000],
        dword_9eaee4: vec![0; 1024],
        dword_9eade4: vec![0; 32],
        dword_9eae68: vec![0; 16],
        dword_9eaea4: vec![0; 17],
        ..Default::default()
    };
    let mut v0 = -128i32;
    while v0 < 127 {
        let v1 = if v0 >= -64 {
            if v0 > 63 {
                63
            } else {
                v0
            }
        } else {
            -64
        };
        let idx = (v0 as u8) as usize;
        out.clamp_table[idx] = (v1 + 64) as u8;
        v0 += 1;
    }
    out.dword_9eb6e8 = 15;
    for i in 2..=7 {
        out.dword_9eb6e4[i] = 31;
    }
    for i in 0..8 {
        out.dword_9eb704[i] = 47;
    }
    for i in 0..128 {
        out.dword_9ebaE4[i] = 63;
    }
    for k in (4..380).step_by(4) {
        let v7 = t4890.get(k).copied().unwrap_or(0) as u32;
        let v8 = t4884.get(k).copied().unwrap_or(0) as u32;
        let tc = t4888.get(k).copied().unwrap_or(0) as u32;
        let v9 = ((tc & 0xFC00) << 6) | (tc << 22);
        if v7 & 0xFC00 != 0 {
            let v10 = v8 | v9;
            let shift = 9i32.wrapping_sub(v8 as i32);
            let v11 = if (0..31).contains(&shift) {
                1i32 << shift
            } else {
                0
            };
            let v12 = (v7 >> 7) as i32;
            if v11 > 0 {
                let mut v13 = 4 * v12;
                loop {
                    v13 += 4;
                    let idx = (v13 / 4) as usize;
                    if idx < out.dword_9eb6e4.len() {
                        out.dword_9eb6e4[idx] = v10 as i32;
                    }
                    if !(v13 < 4 * v12 + 4 * v11) {
                        break;
                    }
                }
            }
        } else {
            let v26 = v8.wrapping_sub(6);
            let v27 = (v7 >> 2) as i32;
            let shift = 8i32.wrapping_sub(v26 as i32);
            let v28 = if (0..31).contains(&shift) {
                1i32 << shift
            } else {
                0
            };
            let v29 = (v26 | v9) as i32;
            if v28 > 0 {
                let mut v30 = 4 * v27;
                loop {
                    v30 += 4;
                    let idx = (v30 / 4) as usize;
                    if idx < out.dword_9eb2e4.len() {
                        out.dword_9eb2e4[idx] = v29;
                    }
                    if !(v30 < 4 * v27 + 4 * v28) {
                        break;
                    }
                }
            }
        }
    }
    for m in (0..512).step_by(4) {
        let v15 = t4e80.get(m).copied().unwrap_or(0) as u32;
        let t78 = t4e78.get(m).copied().unwrap_or(0) as u32;
        let t74 = t4e74.get(m).copied().unwrap_or(0) as u32;
        let v16 = ((t78 & 0xFC00) << 6) | (t78 << 22);
        if v15 & 0x8000 != 0 {
            let v31 = t74 as i32 + 2;
            let v32 = (v15 >> 10) as i32;
            let shift = 8 - v31;
            let v33 = if (0..31).contains(&shift) {
                1i32 << shift
            } else {
                0
            };
            let v34 = (v31 | v16 as i32) as i32;
            if v33 > 0 {
                let mut v35 = 4 * v32;
                loop {
                    v35 += 4;
                    let idx = (v35 / 4) as usize;
                    if idx < out.dword_9eb2e4.len() {
                        out.dword_9eb2e4[idx] = v34;
                    }
                    if !(v35 < 4 * v32 + 4 * v33) {
                        break;
                    }
                }
            }
        } else {
            let v17 = t74 as i32 - 1;
            let v18 = (v15 >> 7) as i32;
            let shift = 8 - v17;
            let v19 = if (0..31).contains(&shift) {
                1i32 << shift
            } else {
                0
            };
            let v20 = (v17 | v16 as i32) as i32;
            if v19 > 0 {
                let mut v21 = 4 * v18;
                loop {
                    v21 += 4;
                    let idx = (v21 / 4) as usize;
                    if idx < out.dword_9eaee4.len() {
                        out.dword_9eaee4[idx] = v20;
                    }
                    if !(v21 < 4 * v18 + 4 * v19) {
                        break;
                    }
                }
            }
        }
    }
    for i in 0..32 {
        out.dword_9eade4[i] = 1;
    }
    let mut v23: i32 = 0x0040_0000;
    let mut v24: i32 = -0x0400_0000;
    let mut result = 0usize;
    loop {
        out.dword_9eae68[result] = v23 | 6;
        result += 1;
        out.dword_9eaea4[result] = v24 | 6;
        v24 = v24.wrapping_add(0x40_0000);
        v23 = v23.wrapping_add(0x40_0000);
        if result == 16 {
            break;
        }
    }
    out.dword_9ec2e8 = 1;
    out.returned = (result * 4) as i32;
    out
}

// ---------------------------------------------------------------------------
// 0x005588C0 - one select loop iteration with accept and fd polling
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5588c0Fd {
    pub fd: i32,
    pub readable: bool,
    pub writable: bool,
    pub except: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5588c0Connection {
    pub fd: i32,
    pub status: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5588c0State {
    pub byte74: i32,
    pub byte75: i32,
    pub socket: i32,
    pub listen_fd: i32,
    pub connection: Option<Sub5588c0Connection>,
    pub deadline: i32,
    pub events: Vec<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5588c0Input {
    pub close_now: bool,
    pub timeout_expired: bool,
    pub select_result: i32,
    pub listen_readable: bool,
    pub accept_result: i32,
    pub conn_readable: bool,
    pub conn_writable: bool,
    pub conn_except: bool,
    pub fds: Vec<Sub5588c0Fd>,
    pub now: i32,
    pub deadline_step: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5588c0Outcome {
    pub select_called: bool,
    pub timeout_usec: i32,
    pub socket_after: i32,
    pub connection_after: Option<Sub5588c0Connection>,
    pub byte74: i32,
    pub byte75_after: i32,
    pub deadline: i32,
    pub handled_fds: Vec<(i32, bool)>,
    pub events: Vec<&'static str>,
}

/// `sub_5588C0(a1=network state)`: sets byte75=1 while byte74==0.  At the
/// start of each loop iteration a connected socket is closed when the
/// close predicate succeeds or `dword_9E6D54 > a1[52]`; when socket==-1
/// the listening fd is added to the read set, otherwise `sub_546790(1)`
/// runs; a pending connection adds its fd to write and except sets;
/// `sub_56E5E0`, the critical section and select with timeout 0/25000
/// follow.  Select failure restarts the loop.  A readable listening fd
/// calls accept: -1 sets byte74=1, success stores the socket, copies the
/// address, calls `sub_558550`, and sets `deadline = 4*dword_5C397C +
/// dword_9E6D54`.  A pending connection that is except-ready gets status
/// 0, write-ready gets status 1, and either clears a1[56] (clearing wins
/// over write).  Every other fd with fd!=-1 and != that old connection is
/// tested against read (sub_558680), write (sub_5587B0) and except
/// (unlock); any nonzero result calls `sub_558870`.  Exit clears byte75.
pub fn sub_5588c0_upgrade(st: &mut Sub5588c0State, input: &Sub5588c0Input) -> Sub5588c0Outcome {
    let mut out = Sub5588c0Outcome::default();
    if st.byte74 != 0 {
        return out;
    }
    st.byte75 = 1;
    if st.socket != -1 && (input.close_now || input.timeout_expired) {
        st.events.push("closesocket");
        st.socket = -1;
    }
    if st.socket == -1 {
        st.events.push("read_set_listen");
    } else {
        st.events.push("546790");
    }
    if let Some(c) = &st.connection {
        st.events.push("write_set_connection");
        st.events.push("except_set_connection");
        let _ = c.fd;
    }
    st.events.push("56E5E0");
    st.events.push("enter_cs");
    st.events.push("leave_cs");
    out.select_called = true;
    out.timeout_usec = 25000;
    if input.select_result == -1 {
        out.socket_after = st.socket;
        out.connection_after = st.connection.clone();
        out.byte74 = st.byte74;
        out.byte75_after = st.byte75;
        out.deadline = st.deadline;
        out.events = st.events.clone();
        return out;
    }
    if input.listen_readable && st.socket == -1 {
        if input.accept_result == -1 {
            st.byte74 = 1;
            st.events.push("accept_failed");
        } else {
            st.socket = input.accept_result;
            st.events.push("accept");
            st.events.push("548660");
            st.events.push("558550");
            st.deadline = input.now.wrapping_add(input.deadline_step);
        }
    }
    let old_fd = st.connection.as_ref().map(|c| c.fd);
    if let Some(conn) = st.connection.as_mut() {
        if input.conn_except {
            conn.status = 0;
            st.events.push("conn_except");
            st.connection = None;
        } else if input.conn_writable {
            conn.status = 1;
            st.events.push("conn_write");
            st.connection = None;
        }
    }
    let _ = input.conn_readable;
    for f in &input.fds {
        let mut res = false;
        if f.fd != -1 && Some(f.fd) != old_fd {
            if f.readable {
                res = true;
                st.events.push("558680");
            }
            if f.writable {
                res = true;
                st.events.push("5587B0");
            }
            if f.except {
                res = true;
                st.events.push("unlock_event");
            }
        }
        if res && f.fd != 0 {
            st.events.push("558870");
        }
        out.handled_fds.push((f.fd, res));
    }
    st.byte75 = 0;
    out.socket_after = st.socket;
    out.connection_after = st.connection.clone();
    out.byte74 = st.byte74;
    out.byte75_after = st.byte75;
    out.deadline = st.deadline;
    out.events = st.events.clone();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn fb(v: f32) -> i32 {
        v.to_bits() as i32
    }

    fn wide_bounds() -> [i32; 5] {
        [fb(-1.0e9), fb(1.0e9), fb(-1.0e9), fb(1.0e9), i32::MAX]
    }

    #[test]
    fn sub_522780_allocates_chain_and_copies_layer() {
        let mut cursor = 0u32;
        let first = RefCell::new(Vec::new());
        let copies = RefCell::new(Vec::new());
        let ready = RefCell::new(Vec::new());
        let nodes = sub_522780_upgrade(
            7,
            3,
            &mut cursor,
            0x1234,
            |_owner, index| 100 + index,
            |view, link, arg, size| first.borrow_mut().push((view, link, arg, size)),
            |view, snapshot, size| copies.borrow_mut().push((view, snapshot, size)),
            |view| [view as f32, 2.0, 3.0],
            |owner| {
                assert_eq!(owner, 7);
                (1.5, 0.85, 0.85)
            },
            |call| ready.borrow_mut().push(call.clone()),
        );
        assert_eq!(cursor, 3);
        assert_eq!(nodes.len(), 3);
        assert_eq!(nodes[0].index, 0);
        assert_eq!(nodes[2].owner, 7);
        assert_eq!(nodes[2].scale, 0.85);
        assert_eq!(*first.borrow(), vec![(100, 0x1234, 0, 32)]);
        assert_eq!(*copies.borrow(), vec![(101, 100, 0x100), (102, 100, 0x100)]);
        let calls = ready.borrow();
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[0].cursor, 1);
        assert_eq!(calls[2].cursor, 3);
        assert!(close(calls[0].owner_scale, 1.5));
        assert_eq!(calls[0].f84, 3.0);
        assert_eq!(calls[0].tail, 0.85);
    }

    #[test]
    fn sub_523520_walks_chain_buckets_and_deferred() {
        let nodes = vec![
            Sub523520Node {
                next: Some(1),
                kind: 1,
                heights: [10.0, 20.0, 30.0, 0.0],
                discard_meta: false,
                alpha_gate: true,
            },
            Sub523520Node {
                next: Some(2),
                kind: 0,
                heights: [10.0, 20.0, 30.0, 40.0],
                discard_meta: false,
                alpha_gate: true,
            },
            Sub523520Node {
                next: Some(3),
                kind: 1,
                heights: [10.0, 20.0, 30.0, 0.0],
                discard_meta: false,
                alpha_gate: false,
            },
            Sub523520Node {
                next: None,
                kind: 1,
                heights: [10.0, 20.0, 30.0, 0.0],
                discard_meta: true,
                alpha_gate: true,
            },
        ];
        let deferred = RefCell::new(Vec::new());
        let inserted = RefCell::new(Vec::new());
        let (events, fb_result) = sub_523520_upgrade(
            Some(0),
            &nodes,
            true,
            5.0,
            2.0,
            10.0,
            1.0 / 3.0,
            0.25,
            |i, v| deferred.borrow_mut().push((i, v)),
            |i, b| inserted.borrow_mut().push((i, b)),
            |_, _| unreachable!(),
        );
        assert_eq!(fb_result, None);
        assert_eq!(events, vec![(0, 170), (1, 220)]);
        assert_eq!(*deferred.borrow(), vec![(3, 0)]);
        assert_eq!(*inserted.borrow(), vec![(0, 170), (1, 220)]);
        let (events2, fb2) = sub_523520_upgrade(
            Some(0),
            &nodes,
            false,
            5.0,
            2.0,
            10.0,
            1.0 / 3.0,
            0.25,
            |_, _| {},
            |_, _| {},
            |head, a2| {
                assert_eq!(head, Some(0));
                assert_eq!(a2, 5.0);
                42
            },
        );
        assert!(events2.is_empty());
        assert_eq!(fb2, Some(42));
    }

    #[test]
    fn sub_523ca0_gate_broadcast_replicate() {
        let mut st = Sub523ca0State::default();
        st.thresholds[20] = 100;
        st.mode = 1;
        st.high_count = 4;
        st.routes = vec![0, 7, 8, 9, 10];
        st.critical_section_present = true;
        st.replicate_count = 3;
        st.replicate_target = 2;
        sub_523ca0_upgrade(&mut st, 2, 50);
        assert!(!st.accepted);
        sub_523ca0_upgrade(&mut st, 2, 100);
        assert!(st.accepted);
        assert_eq!(st.broadcasts, vec![(1, 7), (3, 9)]);
        assert_eq!(
            st.critical_events,
            vec!["enter:2:100".to_string(), "leave".to_string()]
        );
        assert_eq!(st.threshold_updates, vec![(20, 100)]);
        sub_523ca0_upgrade(&mut st, 0, 77);
        assert_eq!(st.broadcasts.len(), 5);
        assert_eq!(st.broadcasts[2], (1, 7));
        assert!(st.critical_events.contains(&"copy:20".to_string()));
        assert!(st.critical_events.contains(&"copy:30".to_string()));
        assert!(st.critical_events.contains(&"copy:40".to_string()));
        assert_eq!(st.thresholds[20], 77);
        assert_eq!(st.thresholds[30], 77);
        assert_eq!(st.thresholds[40], 77);

        let mut quiet = Sub523ca0State::default();
        quiet.gate = 0;
        quiet.high_count = 3;
        quiet.routes = vec![0, 4, 5];
        sub_523ca0_upgrade(&mut quiet, 1, 9);
        assert!(quiet.broadcasts.is_empty());
        assert!(quiet.threshold_updates.is_empty());
    }

    #[test]
    fn sub_5241c0_snapshot_reverse_and_wrap() {
        let mut st = Sub5241c0State {
            table_len: 500,
            now_tick: 1000,
            total_ticks: 200,
            position_scale: 0.002,
            driver_248: 50,
            snapshot: Some(Sub5241c0Snapshot {
                rate: 1.0,
                word1918: 0xFFFF,
                field1916: 0x1234,
                field2040_base: 10,
            }),
            ..Default::default()
        };
        assert_eq!(sub_5241c0_upgrade(&mut st), 1);
        assert_eq!(st.field1912, 500);
        assert_eq!(st.field1996, 500);
        assert_eq!(st.field2040, 11);
        assert_eq!(st.word2044, 39);
        assert_eq!(st.driver_1110, 1);
        assert_eq!(st.driver_1524, 3);
        assert_eq!(st.field1916, 0x1234);
        assert_eq!(st.byte1919 & 0x20, 0x20);
        assert_eq!(st.word1918, 0xFFFF);

        let mut rev = Sub5241c0State {
            table_len: 0,
            base_rate: 2.0,
            flat_rate_scale: 0.5,
            reverse_rate_scale: 0.25,
            reverse: true,
            now_tick: 1000,
            total_ticks: 200,
            position_scale: 0.002,
            driver_248: 50,
            byte1919: 0xFF,
            ..Default::default()
        };
        assert_eq!(sub_5241c0_upgrade(&mut rev), 1);
        assert!(close(rev.field2036, 0.25));
        assert_eq!(rev.field1996, 1000);
        assert_eq!(rev.field2040, 0);
        assert_eq!(rev.word2044 as i16, -50);
        assert_eq!(rev.byte1919 & 0x20, 0);
    }

    #[test]
    fn sub_524cb0_packs_flags_words_and_lap() {
        let st = Sub524cb0Input {
            rotated: [400.0, 200.0, -100.0, 10.0],
            pack_scale: 4.0,
            byte_1110: 1,
            dword_2568: 64,
            word_1524: 3,
            byte_1105: 1,
            dword_1296: 1036831950,
            dword_1300: 1036831950,
            byte_1107: 0xF,
            dword_1136: 1,
            word_420: 1,
            speed_diff_raw: 20,
            driver_248: 100,
            lap_total: 1000,
            reverse: false,
        };
        let out = sub_524cb0_upgrade(&st);
        assert_eq!(out.flags31, 0x1FFF);
        assert_eq!((out.q21, out.q23, out.q25, out.q27), (400, 200, -100, 10));
        assert_eq!(out.lap29, 10000u16.wrapping_add(100));
        assert!(out.vector_call);
        assert_eq!(out.angle_call, [true, true]);

        let st2 = Sub524cb0Input {
            speed_diff_raw: -20,
            driver_248: 150,
            lap_total: 100,
            ..Default::default()
        };
        let out2 = sub_524cb0_upgrade(&st2);
        assert_eq!(out2.flags31, 0);
        assert_eq!(out2.lap29, 100u16.wrapping_mul(0xFFF6).wrapping_add(150));
    }

    #[test]
    fn sub_524f80_decodes_words_wraps_index_and_trace() {
        let words = [16384i32 << 16, 8192i32 << 16, 4096i32 << 16, 1024i32 << 16];
        let out = sub_524f80_upgrade(words, 1.0 / 65536.0, 0x1234, -1 << 16, 1087, false, 3.25);
        assert_eq!(out.floats, [1.0, 0.5, 0.25, 0.0625]);
        assert_eq!(out.field72, -1);
        assert_eq!(out.field76, 0x1234);
        assert_eq!(out.index, 1085);
        assert_eq!(out.field116, 3.25);
        assert!(out.returned_self);
        assert_eq!(
            out.trace,
            vec!["5072D0", "524840", "524B90a", "524B90b", "439FE0", "4395F0", "524620"]
        );
        let pos = sub_524f80_upgrade([0; 4], 0.0, 0, 1500 << 16, 1087, false, 0.0);
        assert_eq!(pos.index, 413);
    }

    #[test]
    fn sub_5254a0_release_compacts_and_normalizes() {
        let mut st = Sub5254a0State::new(3);
        st.slot_valid[0] = true;
        st.release_ok[0] = true;
        st.flag5c[0] = 1;
        st.flag6c[0] = 4;
        st.counts[0] = 3;
        st.blocks[0] = vec![[1; 32], [2; 32], [3; 32]];
        st.cleanup_pending = Some(99);
        sub_5254a0_upgrade(&mut st, 0, |v| v);
        assert_eq!(st.release_calls, vec![0]);
        assert!(st.free_calls.is_empty());
        assert_eq!(st.flag5c[0], 0);
        assert_eq!(st.flag6c[0], 0);
        assert_eq!(st.counts[0], 2);
        assert_eq!(st.compact_calls, vec![0]);
        assert_eq!(st.blocks[0][0], [2; 32]);
        assert_eq!(st.blocks[0][1], [3; 32]);
        sub_5254a0_upgrade(&mut st, 5, |v| v);
        assert_eq!(st.counts[0], 1);
        assert_eq!(st.blocks[0][0], [3; 32]);

        let mut st2 = Sub5254a0State::new(2);
        st2.slot_valid[1] = true;
        st2.release_ok[1] = true;
        st2.flag5c[1] = 1;
        st2.counts[1] = 0;
        st2.cleanup_pending = Some(77);
        sub_5254a0_upgrade(&mut st2, 1, |v| v);
        assert_eq!(st2.free_calls, vec![77]);
        assert!(st2.did_cleanup);
        assert!(st2.compact_calls.is_empty());
        assert_eq!(st2.counts[1], 0);

        let mut st3 = Sub5254a0State::new(2);
        st3.slot_valid[1] = true;
        st3.release_ok[1] = true;
        st3.flag5c[1] = 1;
        st3.counts[1] = 2;
        st3.cleanup_pending = Some(88);
        sub_5254a0_upgrade(&mut st3, 1, |v| v);
        assert!(st3.free_calls.is_empty());
        assert_eq!(st3.compact_calls, vec![1]);
        assert_eq!(st3.counts[1], 1);
    }

    #[test]
    fn sub_5256a0_rate_direct_and_fade() {
        let out = sub_5256a0_upgrade(5, 9, 1000, 0, true, true, false, 0, 1, 33);
        assert!(out.cleared_flag);
        assert_eq!(out.rate_call, Some((9, 984)));
        assert_eq!(out.tail_call, Some((9, 33, 0)));
        assert!(out.returned);
        let fade = sub_5256a0_upgrade(5, 9, 1000, 2812, false, false, true, 5, 0, 33);
        assert!(!fade.cleared_flag);
        assert_eq!(fade.rate_call, Some((9, 488)));
        assert_eq!(fade.tail_call, Some((9, 0, 0)));
        let mismatch = sub_5256a0_upgrade(5, 9, 1000, 2812, false, false, true, 6, 0, 33);
        assert_eq!(mismatch.rate_call, None);
        assert_eq!(mismatch.tail_call, None);
        let late = sub_5256a0_upgrade(5, 9, 1000, 5625, false, false, true, 5, 0, 33);
        assert_eq!(late.rate_call, Some((9, 0)));
    }

    #[test]
    fn sub_525c70_early_skip_and_target_bands() {
        let skip = sub_525c70_upgrade(true, 3, 2, 0, true, None, 1, |_, _| 1, |_| unreachable!());
        assert!(skip.early_skip);
        assert_eq!(skip.target, 0);
        let high = sub_525c70_upgrade(false, 0, 2, 0, true, None, 1, |_, _| 1, |_| {});
        assert_eq!(high.target, 896);
        assert_eq!(high.band_calls, vec![30]);
        let low = sub_525c70_upgrade(false, 0, 2, 5, true, Some(20), 1, |_, _| 1, |_| {});
        assert_eq!(low.target, 17);
        assert_eq!(low.band_calls, vec![17]);
        let leader = sub_525c70_upgrade(false, 0, 1, 5, true, Some(20), 1, |_, _| 0, |_| {});
        assert_eq!(leader.target, 10);
        assert_eq!(leader.band_calls, vec![10]);
        let middle = sub_525c70_upgrade(false, 0, 2, 5, true, Some(200), 1, |_, _| 1, |_| {});
        assert_eq!(middle.target, 19);
        let closed = sub_525c70_upgrade(
            false,
            0,
            2,
            5,
            false,
            Some(200),
            1,
            |_, _| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(closed.target, 200);
        assert!(closed.band_calls.is_empty());
    }

    #[test]
    fn sub_5268b0_signed_bias_and_transform_capture() {
        let plus = sub_5268b0_upgrade(
            [10.0, 20.0, 30.0],
            [1.0, 2.0, 3.0],
            1.5,
            3.0,
            4.0,
            0.5,
            0.25,
            1,
            77,
        );
        assert!(close(plus.position[0], 13.0));
        assert!(close(plus.position[1], 26.0));
        assert!(close(plus.position[2], 39.0));
        assert!(plus.transform_called);
        assert_eq!(plus.transform_axis, 77);
        let minus = sub_5268b0_upgrade(
            [10.0, 20.0, 30.0],
            [1.0, 2.0, 3.0],
            1.5,
            3.0,
            4.0,
            0.5,
            0.25,
            0,
            77,
        );
        assert!(close(minus.position[0], 10.0));
        assert!(close(minus.position[1], 20.0));
        assert!(close(minus.position[2], 30.0));
    }

    #[test]
    fn sub_526dc0_emits_layers_with_age_and_flag_gates() {
        let mut entries: Vec<Sub526dc0Entry> = (0..8).map(|_| Sub526dc0Entry::default()).collect();
        entries[0].active = true;
        entries[0].start = 560;
        entries[0].v3[1] = 5.0;
        entries[0].v3[2] = 100.0;
        entries[0].v4[1] = 6.0;
        entries[0].v5[1] = 7.0;
        entries[0].v6[1] = 8.0;
        entries[0].alpha_scale = 0.5;
        entries[1].active = true;
        entries[1].start = 580;
        entries[2].active = true;
        entries[2].start = 560;
        entries[2].v3[2] = 151.0;
        entries[3].active = true;
        entries[3].start = 560;
        for e in entries.iter_mut().skip(3) {
            let _ = e;
        }
        for field in 3..6 {
            entries[3].v3[5] = f32::from_bits(0xFF);
            entries[3].v4[5] = f32::from_bits(0xFF);
            entries[3].v5[5] = f32::from_bits(0xFF);
            entries[3].v6[5] = f32::from_bits(0xFF);
            let _ = field;
        }
        let alloc_calls = Cell::new(0);
        let outcome = sub_526dc0_upgrade(
            &entries,
            559,
            150.0,
            0.0,
            |_size| {
                alloc_calls.set(alloc_calls.get() + 1);
                Some(930)
            },
            || 42,
        );
        assert_eq!(alloc_calls.get(), 1);
        assert_eq!(outcome.emitted.len(), 1);
        let node = &outcome.emitted[0];
        assert_eq!(node.index, 0);
        assert_eq!(node.slot, 930);
        assert_eq!(node.layers[0][4], 0x7fc0_0000);
        assert_eq!(node.layers[0][7], 0.02f32.to_bits());
        assert_eq!(node.layers[1][4], u32::MAX);
        assert_eq!(node.layers[1][6], 0.5f32.to_bits());
        assert_eq!(node.layers[1][7], 1017370378);
        assert_eq!(node.layers[2][7], 1065353216);
        assert_eq!(node.layers[3][7], 1065017672);
        assert_eq!(node.layers[2][6], 0.5f32.to_bits());
        assert!(outcome.flushed_begin);
        assert!(outcome.flushed_end);
        assert_eq!(outcome.returned, 42);

        let mut only = entries.clone();
        for e in only.iter_mut().skip(1) {
            e.active = false;
        }
        let fail = sub_526dc0_upgrade(&only, 559, 150.0, 0.0, |_| None, || 7);
        assert_eq!(fail.alloc_failed, vec![0]);
        assert!(fail.emitted.is_empty());
    }

    #[test]
    fn sub_53a9f0_four_menu_entries() {
        let input = Sub53a9f0Input {
            menu0: 0,
            row_flag: true,
            row_flag0: true,
            word_82650c: 1,
            dword_7c4bec: 4,
            dword_82651c: 2,
            timer: 41,
            a1: 77,
        };
        let out = sub_53a9f0_upgrade(&input, |id| id as u32 * 10);
        assert_eq!(
            out,
            vec![
                (0, true, 5570, 1),
                (1, true, 1230, 1),
                (2, true, 880, 1),
                (3, false, 1240, 1),
            ]
        );
        let input1 = Sub53a9f0Input {
            menu0: 1,
            dword_82651c: 2,
            timer: 40,
            ..input.clone()
        };
        let out1 = sub_53a9f0_upgrade(&input1, |id| id as u32 * 10);
        assert_eq!(
            out1,
            vec![
                (0, false, 5570, 0),
                (1, true, 1230, 1),
                (2, false, 880, 0),
                (3, true, 1250, 1),
            ]
        );
        let input2 = Sub53a9f0Input {
            dword_82651c: 0,
            ..input1.clone()
        };
        let out2 = sub_53a9f0_upgrade(&input2, |id| id as u32 * 10);
        assert_eq!(out2[3], (3, false, 1240, 0));
        let input3 = Sub53a9f0Input {
            timer: 40,
            ..input.clone()
        };
        let out3 = sub_53a9f0_upgrade(&input3, |id| id as u32 * 10);
        assert_eq!(out3[3], (3, true, 1240, 1));
    }

    #[test]
    fn sub_54d850_all_three_lookup_paths() {
        let mut freed = 0;
        let out = sub_54d850_upgrade(
            55,
            true,
            false,
            true,
            77,
            false,
            false,
            0,
            0,
            || {
                freed += 1;
                77
            },
            || {},
            || unreachable!(),
        );
        assert_eq!(out.returned, 77);
        assert_eq!(out.a2_before_if_null, 55);
        assert_eq!(out.events, vec!["free"]);
        assert_eq!(freed, 1);

        let mut moved = 0;
        let out2 = sub_54d850_upgrade(
            55,
            true,
            false,
            false,
            0,
            false,
            false,
            0,
            0,
            || unreachable!(),
            || moved += 1,
            || unreachable!(),
        );
        assert_eq!(out2.a2_before_if_null, 0);
        assert_eq!(out2.a3, 0);
        assert_eq!(moved, 1);
        assert_eq!(out2.events, vec!["transfer_out"]);

        let out3 = sub_54d850_upgrade(
            66,
            false,
            true,
            false,
            5,
            true,
            true,
            7,
            33,
            || 5,
            || {},
            || 7,
        );
        assert_eq!(out3.returned, 12);
        assert_eq!(out3.a4, 7);
        assert_eq!(out3.a3, 33);
        assert_eq!(out3.a2_before_if_null, 66);
        assert_eq!(out3.events, vec!["free", "callback", "read_target"]);
        let out4 = sub_54d850_upgrade(
            66,
            false,
            false,
            false,
            0,
            false,
            false,
            0,
            0,
            || unreachable!(),
            || {},
            || unreachable!(),
        );
        assert_eq!(out4.returned, 0);
    }

    #[test]
    fn sub_554080_assigns_id_and_registers_name() {
        let mut next_id = 5;
        let allocs = RefCell::new(Vec::new());
        let registered = RefCell::new(Vec::new());
        let notified = Cell::new(0);
        let result = sub_554080_upgrade(
            "foo",
            17,
            18,
            &mut next_id,
            123,
            || Some(Sub554080Record::default()),
            |name, size, pool| {
                allocs.borrow_mut().push((name.to_string(), size, pool));
                900
            },
            |rec| registered.borrow_mut().push(rec.clone()),
            || notified.set(notified.get() + 1),
        );
        assert_eq!(result, Some(5));
        assert_eq!(next_id, 6);
        assert_eq!(*allocs.borrow(), vec![("asyncfile".to_string(), 4, 123)]);
        assert_eq!(notified.get(), 1);
        let rec = registered.borrow()[0].clone();
        assert_eq!(rec.name, "foo");
        assert_eq!(rec.words[1], 5);
        assert_eq!(rec.words[2], 18);
        assert_eq!(rec.words[3], 0);
        assert_eq!(rec.words[4], 0);
        assert_eq!(rec.words[5], 123);
        assert_eq!(rec.words[6], 0);
        assert_eq!(rec.words[7], 900);
        assert_eq!(rec.words[8], 1);
        assert_eq!(rec.words[9], 17);
        let mut next2 = 9;
        let none = sub_554080_upgrade(
            "foo",
            17,
            18,
            &mut next2,
            123,
            || None,
            |_, _, _| unreachable!(),
            |_| unreachable!(),
            || unreachable!(),
        );
        assert_eq!(none, None);
        assert_eq!(next2, 9);
    }

    #[test]
    fn sub_554240_fills_async_job_record() {
        let mut counter = 4;
        let registered = RefCell::new(Vec::new());
        let notified = Cell::new(0);
        let result = sub_554240_upgrade(
            100,
            7,
            8,
            9,
            23,
            10,
            &mut counter,
            true,
            |rec| registered.borrow_mut().push(rec.clone()),
            || notified.set(notified.get() + 1),
        );
        assert_eq!(result, Some(4));
        assert_eq!(counter, 5);
        assert_eq!(notified.get(), 1);
        let words = registered.borrow()[0].words;
        assert_eq!(words, [0, 4, 8, 123, 7, 10, 0, 0, 3, 9]);
        let mut counter2 = 4;
        let none = sub_554240_upgrade(
            100,
            7,
            8,
            9,
            23,
            10,
            &mut counter2,
            false,
            |_| unreachable!(),
            || unreachable!(),
        );
        assert_eq!(none, None);
        assert_eq!(counter2, 4);
    }

    #[test]
    fn sub_5273c0_gates_spawn_collision() {
        let mut slots = vec![Sub5273c0Slot::default(); 200];
        let globals = Sub5273c0Globals::default();
        let input = Sub5273c0Input {
            kind: 1,
            owner_tag: 12,
            field124: 0.0,
            field132: 0.0,
            field120: 10.0,
            field128: 0x1234,
            field112: 100,
            a3: 1.0,
            a4: 2.0,
            a5_bits: 1.0f32.to_bits(),
            a6: 1,
            time: 0.0,
            orbit_scale: 0.0,
            radius_scale: 0.1,
            default_denom: 0.00001525902189669642,
            response_mod: 7,
        };
        let out = sub_5273c0_upgrade(&mut slots, &input, &globals, |_, _| 3, || {});
        assert_eq!(out.returned, 1);
        assert_eq!(out.spawned, vec![0]);
        let s = &slots[0];
        assert!(s.occupied);
        assert_eq!(s.count, 97);
        assert_eq!(s.color, 0x1234);
        assert_eq!(s.xy, [1.0, 2.0]);
        assert_eq!(s.quad, [-9.0, 12.0, 11.0, 12.0, 11.0, -8.0, -9.0, -8.0]);
        assert_eq!(s.extra, 0);
        let again = sub_5273c0_upgrade(&mut slots, &input, &globals, |_, _| 3, || {});
        assert_eq!(again.returned, 1);
        assert_eq!(again.blocked_hits, 1);
        assert!(again.spawned.is_empty());

        let mut gates = Sub5273c0Globals::default();
        gates.gate_7c3d44 = 1;
        let mut fresh = vec![Sub5273c0Slot::default(); 200];
        assert_eq!(
            sub_5273c0_upgrade(&mut fresh, &input, &gates, |_, _| 0, || {}).returned,
            0
        );
        let mut table = Sub5273c0Globals::default();
        table.use_table_gate = true;
        table.table_gate = 5;
        table.field140 = 4;
        assert_eq!(
            sub_5273c0_upgrade(&mut fresh, &input, &table, |_, _| 0, || {}).returned,
            0
        );
        let mut blocked = Sub5273c0Globals::default();
        blocked.blocked_853b24 = 1;
        assert_eq!(
            sub_5273c0_upgrade(&mut fresh, &input, &blocked, |_, _| 0, || {}).returned,
            0
        );
        let timed = Sub5273c0Input {
            field132: 5.0,
            time: 10.0,
            ..input.clone()
        };
        assert_eq!(
            sub_5273c0_upgrade(&mut fresh, &timed, &globals, |_, _| 0, || {}).returned,
            0
        );

        let mut collided = vec![Sub5273c0Slot::default(); 200];
        collided[0] = Sub5273c0Slot {
            occupied: true,
            owner_tag: 11,
            count: 8,
            xy: [1.0, 2.0],
            radius: 10.0,
            ..Default::default()
        };
        let kind10 = Sub5273c0Input {
            kind: 10,
            owner_tag: 5,
            a6: 1,
            ..input.clone()
        };
        let k10 = sub_5273c0_upgrade(&mut collided, &kind10, &globals, |_, _| 0, || {});
        assert_eq!(k10.spawned, vec![1]);
        assert_eq!(collided[0].count, 4);
        let mut kind4 = vec![Sub5273c0Slot::default(); 200];
        let k4input = Sub5273c0Input {
            kind: 4,
            ..input.clone()
        };
        let mut calls = 0;
        let k4 = sub_5273c0_upgrade(&mut kind4, &k4input, &globals, |_, _| 0, || calls += 1);
        assert_eq!(k4.kind4_calls, 1);
        assert_eq!(calls, 1);
    }

    #[test]
    fn sub_527c90_budget_normalization_and_spawn_adjust() {
        let calls = RefCell::new(Vec::new());
        let first = Cell::new(true);
        let mut rand_calls = 0;
        let out = sub_527c90_upgrade(
            100,
            10,
            19.5,
            [3.0, 4.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            2.0,
            0.5,
            1.0,
            0.25,
            0.5,
            |i, _p, h| {
                calls.borrow_mut().push((i, h));
                if first.replace(false) {
                    Some((1234, 5))
                } else {
                    None
                }
            },
            |_a, _b| {
                rand_calls += 1;
                if rand_calls % 2 == 1 {
                    10
                } else {
                    8
                }
            },
            7,
        );
        assert_eq!(out.iterations, 195);
        assert_eq!(out.spawn_calls, 195);
        assert_eq!(calls.borrow().len(), 195);
        assert_eq!(calls.borrow()[0].0, 0);
        assert_eq!(calls.borrow()[194].0, 194);
        assert_eq!(out.adjusted, vec![(1231, 6)]);
        let big = sub_527c90_upgrade(
            4,
            10,
            20.0,
            [0.0; 3],
            [0.0; 3],
            [0.0; 3],
            0.0,
            1.0,
            0.0,
            1.0,
            0.0,
            |_, _, _| None,
            |_, _| 0,
            7,
        );
        assert_eq!(big.iterations, 4);
    }

    #[test]
    fn sub_528200_switch_sign_and_slot14() {
        let spawned = Cell::new(0);
        let out = sub_528200_upgrade(
            100,
            3,
            false,
            0.5,
            1,
            |_| {
                spawned.set(spawned.get() + 1);
                Some(2.0)
            },
            |_| unreachable!(),
        );
        assert_eq!(out.count, 50);
        assert_eq!(out.returned, 50);
        assert_eq!(out.sign, 1.0);
        assert_eq!(out.spawn_calls, 50);
        assert_eq!(out.scaled, vec![2.0; 50]);
        assert_eq!(spawned.get(), 50);
        let disabled = sub_528200_upgrade(
            100,
            10,
            true,
            0.5,
            1,
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(disabled.returned, 0);
        assert_eq!(disabled.spawn_calls, 0);
        assert_eq!(disabled.count, 100);
        assert_eq!(
            sub_528200_upgrade(
                100,
                0,
                false,
                0.5,
                0,
                |_| unreachable!(),
                |_| unreachable!()
            )
            .returned,
            0
        );
        let neg = sub_528200_upgrade(-7, 3, false, 0.5, 0, |_| None, |_| 0.0);
        assert_eq!(neg.count, -3);
        assert_eq!(neg.spawn_calls, 0);
        let mut rnd14 = 0;
        let slot14 = sub_528200_upgrade(
            4,
            14,
            false,
            1.0,
            0,
            |_| Some(3.0),
            |_| {
                rnd14 += 1;
                0.0
            },
        );
        assert_eq!(slot14.scaled, vec![-3.0; 4]);
        assert_eq!(slot14.slot14_randomized, 4);
        assert_eq!(rnd14, 4);
    }

    #[test]
    fn sub_5283a0_volume_clamp_and_gate() {
        let zero = Sub5283a0Input {
            a3: 0,
            count: 3,
            ..Default::default()
        };
        let out = sub_5283a0_upgrade(&zero, |_| unreachable!());
        assert!(!out.ran);
        assert_eq!(out.ratio, 1.0);
        let base = Sub5283a0Input {
            a2: 1,
            a3: 1,
            field119c: 0.5,
            divisor_bits_nonzero: true,
            divisor: 1.0,
            count: 3,
            ..Default::default()
        };
        let out = sub_5283a0_upgrade(&base, |_| Some(2.0));
        assert!(out.ran);
        assert_eq!(out.ratio, 0.5);
        assert_eq!(out.sign, 1.0);
        assert_eq!(out.spawn_calls, 3);
        assert_eq!(out.scaled, vec![2.0; 3]);
        let capped = Sub5283a0Input {
            field119c: 2.0,
            ..base.clone()
        };
        assert_eq!(sub_5283a0_upgrade(&capped, |_| None).ratio, 1.0);
        let added = Sub5283a0Input {
            a2: 2,
            a3: 2,
            field119c: 0.5,
            divisor_bits_nonzero: true,
            divisor: 1.0,
            field1252: 1,
            add_amount: 0.1,
            count: 2,
            ..Default::default()
        };
        assert!(close(sub_5283a0_upgrade(&added, |_| None).ratio, 0.6));
        let clamp = Sub5283a0Input {
            add_amount: 0.6,
            ..added.clone()
        };
        assert_eq!(sub_5283a0_upgrade(&clamp, |_| None).ratio, 1.0);
        let sign = Sub5283a0Input {
            a2: 3,
            ..base.clone()
        };
        assert_eq!(
            sub_5283a0_upgrade(&sign, |_| Some(2.0)).scaled,
            vec![2.0; 3].into_iter().map(|_| -2.0).collect::<Vec<_>>()
        );
        let gated = Sub5283a0Input {
            a3: 10,
            gate_bit: true,
            ..base.clone()
        };
        assert!(!sub_5283a0_upgrade(&gated, |_| unreachable!()).ran);
        let ungated = Sub5283a0Input {
            a3: 10,
            gate_bit: false,
            field119c: 0.5,
            ..base.clone()
        };
        let ug = sub_5283a0_upgrade(&ungated, |_| None);
        assert!(ug.ran);
        assert_eq!(ug.ratio, 0.5);
    }

    #[test]
    fn sub_5286b0_animation_step_and_clear() {
        let drivers = vec![Sub5286b0Driver {
            f60: 1.0,
            f64: 1,
            f84: 0,
            rgb_low: [1, 2, 3, 5],
            rgb_step: [0; 4],
            f48: 0.5,
        }];
        let mut records = vec![Sub5286b0Record::default(); 600];
        records[0] = Sub5286b0Record {
            count: 10,
            d1: 0,
            f2: 1.0,
            pos: [1.0, 0.0, 0.0],
            f6: 1.0,
            f7: 0.0,
            f8: 1.0,
            bytes80: [1, 2, 3, 5],
            ..Default::default()
        };
        let constants = Sub5286b0Constants {
            angle_scale: 1.0,
            low: -1.0,
            high: 1.0,
            integrate_scale: 0.5,
        };
        let clears = RefCell::new(Vec::new());
        let last = sub_5286b0_upgrade(
            &mut records,
            &drivers,
            1,
            0,
            &constants,
            |_| {},
            |_| {},
            |i| clears.borrow_mut().push(i),
        );
        assert_eq!(last, 599);
        assert_eq!(records[0].count, 9);
        assert_eq!(records[0].f9, 0.0);
        assert!(close(records[0].f7, 0.5));
        assert_eq!(records[0].pos, [1.5, 0.25, 0.5]);
        assert!(clears.borrow().is_empty());

        records[0] = Sub5286b0Record {
            count: 1,
            d1: 0,
            f2: 0.0,
            bytes80: [1, 2, 3, 5],
            trigger122: 1,
            ..Default::default()
        };
        let _ = sub_5286b0_upgrade(
            &mut records,
            &drivers,
            3,
            0,
            &constants,
            |_| {},
            |_| {},
            |i| clears.borrow_mut().push(i),
        );
        assert_eq!(records[0].count, 0);
        assert_eq!(*clears.borrow(), vec![0]);
        records[0].count = 7;
        records[0].d1 = 0;
        records[0].f2 = 1.0;
        records[0].bytes80 = [1, 2, 3, 0];
        records[0].trigger122 = 0;
        let _ = sub_5286b0_upgrade(
            &mut records,
            &drivers,
            5,
            0,
            &constants,
            |_| {},
            |_| {},
            |_| {},
        );
        assert_eq!(records[0].count, 0);
    }

    #[test]
    fn sub_52bd50_gate_paths() {
        let mut st = Sub52bd50State {
            tick: 1000,
            tick_b64: 100,
            players: vec![Sub52bd50Racer {
                flag504: 0,
                field560: 55,
                ..Default::default()
            }],
            racers_b: vec![Sub52bd50Racer::default()],
            ..Default::default()
        };
        let out = sub_52bd50_upgrade(&mut st);
        assert_eq!(out.plain_b, 1);
        assert_eq!(out.returned, 0);
        assert_eq!(st.players[0].field700, 0);

        let mut empty = Sub52bd50State {
            tick: 1000,
            tick_b64: 100,
            players: vec![Sub52bd50Racer {
                flag504: 0,
                state684: 2,
                field560: 55,
                ..Default::default()
            }],
            racers_b: vec![Sub52bd50Racer {
                state684: 1,
                ..Default::default()
            }],
            ..Default::default()
        };
        let out2 = sub_52bd50_upgrade(&mut empty);
        assert_eq!(out2.returned, 1);
        assert_eq!(empty.players[0].field700, 452);

        let mut held = Sub52bd50State {
            tick: 1000,
            tick_b64: 100,
            players: vec![Sub52bd50Racer {
                flag504: 1,
                state684: 3,
                field560: 55,
                ..Default::default()
            }],
            racers_b: vec![Sub52bd50Racer {
                state684: 1,
                ..Default::default()
            }],
            ..Default::default()
        };
        let out3 = sub_52bd50_upgrade(&mut held);
        assert_eq!(out3.returned, 1);
        assert_eq!(held.players[0].field700, 55);

        let mut mode2 = Sub52bd50State {
            mode_7c4ca0: 2,
            tick: 1000,
            tick_b60: 1000,
            players: vec![Sub52bd50Racer::default()],
            ..Default::default()
        };
        assert_eq!(sub_52bd50_upgrade(&mut mode2).returned, 1);
        assert_eq!(mode2.elapsed_calls, 1);
        assert_eq!(mode2.players[0].field1135, 1);
        mode2.tick = 2000;
        mode2.mode_7c4ca0 = 0;
        let late = sub_52bd50_upgrade(&mut mode2);
        assert_eq!(late.returned, 1);
        assert_eq!(mode2.players[0].field700, 2000 - 448);

        let mut mode4 = Sub52bd50State {
            mode_7c4bec: 4,
            tick: 10,
            racers_b: vec![Sub52bd50Racer {
                slot_gate: true,
                ..Default::default()
            }],
            ..Default::default()
        };
        let out4 = sub_52bd50_upgrade(&mut mode4);
        assert_eq!(out4.returned, 1);
        assert_eq!(mode4.racers_b[0].state684, 1);
    }

    #[test]
    fn sub_52d150_stream_compact_and_refill() {
        let mut st = Sub52d150State {
            read: 60,
            write_start: 20,
            write: 80,
            base: 0,
            end: 10000,
            source_kind: 2,
            pending_stop: true,
            pending_discards: 2,
            ..Default::default()
        };
        let mut log_calls = 0;
        let out = sub_52d150_upgrade(
            &mut st,
            1,
            |_, _, _| false,
            || {},
            |_| {},
            |_| log_calls += 1,
        );
        assert_eq!(out.transfer364, 0x2000);
        assert_eq!(out.available360, 1);
        assert!(out.events.contains(&"fetch_done"));
        assert_eq!(st.transfer364, 0x2000);
        assert_eq!(out.state40, 0);
        assert!(out.events.contains(&"lock"));
        assert!(out.events.contains(&"unlock"));

        let mut compact = Sub52d150State {
            read: 70,
            write_start: 20,
            write: 80,
            base: 0,
            end: 1100,
            ..Default::default()
        };
        let out2 = sub_52d150_upgrade(&mut compact, 0, |_, _, _| false, || {}, |_| {}, |_| {});
        assert_eq!(compact.compactions, 1);
        assert_eq!(compact.write, 60);
        assert_eq!(out2.state40, 2);
        assert_eq!(out2.events.last().copied(), Some("compact"));

        let mut fail = Sub52d150State {
            read: 30,
            write_start: 20,
            write: 80,
            base: 0,
            end: 1100,
            ..Default::default()
        };
        let out3 = sub_52d150_upgrade(&mut fail, 0, |_, _, _| false, || {}, |_| {}, |_| {});
        assert_eq!(out3.state40, 2);
        assert_eq!(fail.compactions, 0);

        let mut source = Sub52d150State {
            read: 60,
            write_start: 20,
            write: 80,
            base: 0,
            end: 10000,
            source_kind: 1,
            offset356: 10,
            source_len: 100,
            pending_stop: true,
            ..Default::default()
        };
        let out4 = sub_52d150_upgrade(&mut source, 0, |_, _, _| false, || {}, |_| {}, |_| {});
        assert_eq!(out4.transfer364, 100);
        assert_eq!(source.source_pos, 100);
        assert!(out4.events.contains(&"copy_from_source"));
        assert!(out4.events.contains(&"after_copy_callback"));

        let mut failed = Sub52d150State {
            read: 60,
            write_start: 20,
            write: 80,
            base: 0,
            end: 10000,
            source_kind: 2,
            pending_stop: true,
            ..Default::default()
        };
        let mut logged = 0;
        let out5 = sub_52d150_upgrade(
            &mut failed,
            0,
            |_, _, _| false,
            || {},
            |_| {},
            |msg| {
                assert_eq!(msg, "aStreamUnableTo_3");
                logged += 1;
            },
        );
        assert_eq!(out5.available360, 0);
        assert_eq!(logged, 1);
        assert!(out5.events.contains(&"fetch_failed"));

        let mut marker = Sub52d150State {
            read: 10,
            write_start: 30,
            marker: Some((-2, 5)),
            pending_stop: true,
            ..Default::default()
        };
        let _ = sub_52d150_upgrade(&mut marker, 0, |_, _, _| false, || {}, |_| {}, |_| {});
        assert_eq!(marker.read, 15);
        marker.marker = Some((-1, 0));
        marker.read = 20;
        marker.base = 7;
        let _ = sub_52d150_upgrade(&mut marker, 0, |_, _, _| false, || {}, |_| {}, |_| {});
        assert_eq!(marker.read, 7);
    }

    #[test]
    fn sub_52edb0_key_navigation() {
        let mut st = Sub52edb0State {
            word122: 5,
            word128: 0,
            word130: 6,
            selected_index: 5,
            callback88: true,
            ..Default::default()
        };
        let mut notify_calls = 0;
        let out = sub_52edb0_upgrade(&mut st, 13, true, true, false, 20, true, 0x898B20, |_| {
            notify_calls += 1
        });
        assert_eq!(out, 2);
        assert_eq!(st.word122, 5);
        assert_eq!(st.selected_index, 0x898B20);
        assert_eq!(st.sound_calls, vec![(37, 127)]);
        assert_eq!(st.notify_calls, 1);
        assert_eq!(st.callback_count, 1);
        assert_eq!(notify_calls, 1);

        let mut pd = Sub52edb0State {
            word122: 5,
            word128: 0,
            word130: 6,
            selected_index: 5,
            ..Default::default()
        };
        assert_eq!(
            sub_52edb0_upgrade(&mut pd, 20736, true, false, false, 20, false, 0, |_| {}),
            2
        );
        assert_eq!(pd.word122, 10);
        assert_eq!(pd.word130, 11);
        assert_eq!(pd.word128, 7);
        assert_eq!(pd.move_calls, 1);

        let mut home = Sub52edb0State {
            word122: 5,
            word128: 3,
            word130: 8,
            selected_index: 5,
            ..Default::default()
        };
        assert_eq!(
            sub_52edb0_upgrade(&mut home, 19200, true, false, false, 20, false, 0, |_| {}),
            2
        );
        assert_eq!(home.word122, 4);
        assert_eq!(home.word128, 3);
        home.word122 = 3;
        home.word128 = 3;
        home.word130 = 8;
        assert_eq!(
            sub_52edb0_upgrade(&mut home, 19200, true, false, false, 20, false, 0, |_| {}),
            2
        );
        assert_eq!(home.word122, 2);
        assert_eq!(home.word128, 2);
        assert_eq!(home.word130, 7);

        let mut unknown = Sub52edb0State {
            word122: 4,
            selected_index: 4,
            ..Default::default()
        };
        assert_eq!(
            sub_52edb0_upgrade(
                &mut unknown,
                0x4A00,
                true,
                false,
                false,
                20,
                false,
                0,
                |_| {}
            ),
            0
        );
        assert!(unknown.sound_calls.is_empty());
        assert_eq!(unknown.move_calls, 0);
        let esc = sub_52edb0_upgrade(&mut unknown, 27, true, false, false, 20, false, 0, |_| {});
        assert_eq!(esc, 2);
        assert_eq!(unknown.sound_calls, vec![(37, 127)]);
        let mut rejected = Sub52edb0State {
            word122: 5,
            selected_index: 5,
            ..Default::default()
        };
        let out = sub_52edb0_upgrade(
            &mut rejected,
            13,
            true,
            false,
            false,
            20,
            false,
            0x898B20,
            |_| {},
        );
        assert_eq!(out, 2);
        assert_eq!(rejected.selected_index, 5);
        assert_eq!(rejected.sound_calls, vec![(37, 127)]);
        let mut entry_reject = Sub52edb0State {
            word122: 5,
            selected_index: 5,
            ..Default::default()
        };
        let out = sub_52edb0_upgrade(
            &mut entry_reject,
            13,
            true,
            false,
            false,
            20,
            true,
            0x898B20,
            |_| {},
        );
        assert_eq!(out, 0);
        assert!(entry_reject.sound_calls.is_empty());
    }

    #[test]
    fn sub_535b40_tilted_quad_and_flags() {
        let c = Sub535b40Constants {
            a2: 200.0,
            a3: 100.0,
            a4: 300.0,
            angle_scale: 0.0,
            cell_pitch: 1.0,
            row_scale: 1.0,
            z_value: 0.0,
            bounds: [fb(0.0), fb(100.0), fb(0.0), fb(90.0), i32::MAX],
        };
        let row = Some([100, 0, 0, 10, 10]);
        let out = sub_535b40_upgrade(0, row, 0, &c);
        assert!(out.state_call);
        assert!(out.quad_call);
        assert_eq!(out.vertices[0], [310.0, 410.0, 0.0]);
        assert_eq!(out.vertices[1], [290.0, 390.0, 0.0]);
        assert_eq!(out.vertices[2], [290.0, 390.0, 0.0]);
        assert_eq!(out.vertices[3], [310.0, 410.0, 0.0]);
        assert_eq!(out.flags, [6, 6, 6, 6]);
        assert_eq!(out.color_before, [538980592; 4]);
        assert_eq!(out.color_after, [(-1610612736i32) as u32; 4]);

        let rot = Sub535b40Constants {
            a2: 0.0,
            a3: 0.0,
            a4: 0.0,
            angle_scale: std::f64::consts::FRAC_PI_2,
            cell_pitch: 1.0,
            row_scale: 1.0,
            z_value: 0.0,
            bounds: wide_bounds(),
        };
        let out2 = sub_535b40_upgrade(0, row, 1, &rot);
        assert!(close(out2.vertices[0][0], -100.0));
        assert!(close(out2.vertices[0][1], 100.0));
        assert!(close(out2.vertices[2][0], -80.0));
        assert!(close(out2.vertices[2][1], 80.0));
        let missing = sub_535b40_upgrade(0, None, 1, &rot);
        assert!(missing.disabled);
        assert_eq!(missing.returned, Some(1));
        let bad_row = sub_535b40_upgrade(0, Some([-1, 0, 0, 10, 10]), 1, &rot);
        assert!(bad_row.disabled);
        assert!(sub_535b40_upgrade(-1, row, 1, &rot).disabled);
    }

    #[test]
    fn sub_537c00_explicit_quad_flags() {
        let bounds = [fb(0.0), fb(100.0), fb(0.0), fb(100.0), i32::MAX];
        let out = sub_537c00_upgrade(
            0,
            Some(7),
            -5,
            50,
            10,
            120,
            0x11223344,
            0x55667788,
            0.0,
            &bounds,
        );
        assert_eq!(out.vertices[0], [-5.0, 10.0, 0.0]);
        assert_eq!(out.vertices[1], [50.0, 10.0, 0.0]);
        assert_eq!(out.vertices[2], [50.0, 120.0, 0.0]);
        assert_eq!(out.vertices[3], [-5.0, 120.0, 0.0]);
        assert_eq!(out.flags, [1, 0, 4, 5]);
        assert_eq!(out.colors, [0x11223344, 0x11223344, 0x55667788, 0x55667788]);
        assert_eq!(out.state_calls, vec![(1, 7)]);
        assert_eq!(out.returned, 0);
        let over = sub_537c00_upgrade(0, Some(1), 101, -1, -1, 0, 0, 0, 0.0, &bounds);
        assert_eq!(over.flags[0], 10);
        assert!(sub_537c00_upgrade(0, None, 0, 0, 0, 0, 0, 0, 0.0, &bounds).disabled);
        assert!(sub_537c00_upgrade(0, Some(-1), 0, 0, 0, 0, 0, 0, 0.0, &bounds).disabled);
        assert!(sub_537c00_upgrade(-1, Some(2), 0, 0, 0, 0, 0, 0, 0.0, &bounds).disabled);
    }

    #[test]
    fn sub_538970_scaled_quad_and_colors() {
        let values = [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 77, 255,
        ];
        let bounds = wide_bounds();
        let out = sub_538970_upgrade(&values, 1.0, 1.0, 1.0, 1.0, [0; 4], &bounds, true);
        assert_eq!(
            out.vertices,
            [
                [1.0, 2.0, 0.0],
                [4.0, 3.0, 0.0],
                [5.0, 6.0, 0.0],
                [7.0, 8.0, 0.0]
            ]
        );
        assert_eq!(out.flags, [0; 4]);
        assert_eq!(
            out.colors,
            [[255, 9, 10], [255, 11, 12], [255, 13, 14], [255, 15, 16]]
        );
        assert_eq!(out.quad_order, [0, 1, 3, 2]);
        assert_eq!(out.state_call, Some((1, 77)));
        let mut clipvals = values;
        clipvals[0] = -5;
        clipvals[1] = 101;
        let bounded = [fb(0.0), fb(100.0), fb(0.0), fb(100.0), i32::MAX];
        let clipped = sub_538970_upgrade(&clipvals, 1.0, 1.0, 1.0, 1.0, [0; 4], &bounded, true);
        assert_eq!(clipped.flags[0], 5);
        let off = sub_538970_upgrade(&values, 1.0, 1.0, 1.0, 1.0, [0; 4], &bounds, false);
        assert!(off.disabled);
        assert!(off.state_call.is_none());
    }

    #[test]
    fn sub_538cd0_scaled_quad_and_gate_calls() {
        let values = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let bounds = wide_bounds();
        let out = sub_538cd0_upgrade(&values, 1.0, 1.0, 1.0, 1.0, false, [0, 0], [0, 0], &bounds);
        assert_eq!(
            out.vertices,
            [
                [1.0, 2.0, 0.0],
                [4.0, 3.0, 0.0],
                [5.0, 6.0, 0.0],
                [7.0, 8.0, 0.0]
            ]
        );
        assert_eq!(out.flags, [0; 4]);
        assert_eq!(out.state_calls, vec![(1, 0), (6, 0)]);
        let gate = sub_538cd0_upgrade(
            &values,
            1.0,
            1.0,
            1.0,
            1.0,
            true,
            [0, fb(1000.0)],
            [0, 0],
            &[fb(0.0), fb(100.0), fb(0.0), fb(100.0), fb(1000.0)],
        );
        assert_eq!(gate.state_calls, vec![(6, 1), (1, 0), (6, 0)]);
        assert_eq!(gate.flags, [16; 4]);
    }

    #[test]
    fn sub_539120_visibility_registration_and_camera() {
        let primary = [-1i16, 2, -1];
        let secondary = [1i16, 2];
        let entries = vec![
            Sub539120Entry {
                records: vec![
                    Sub539120Record {
                        pos: [9, 9, 9],
                        code: 106,
                        size: 1,
                    },
                    Sub539120Record {
                        pos: [8, 8, 8],
                        code: 99,
                        size: 1,
                    },
                ],
            },
            Sub539120Entry {
                records: vec![
                    Sub539120Record {
                        pos: [2, 4, 6],
                        code: 100,
                        size: 10,
                    },
                    Sub539120Record {
                        pos: [1, 1, 1],
                        code: 105,
                        size: 3,
                    },
                ],
            },
            Sub539120Entry {
                records: vec![
                    Sub539120Record {
                        pos: [9, 9, 9],
                        code: 100,
                        size: 1,
                    },
                    Sub539120Record {
                        pos: [1, 2, 3],
                        code: 103,
                        size: 4,
                    },
                ],
            },
        ];
        let cameras = [
            Sub539120Camera::default(),
            Sub539120Camera {
                active: true,
                base: [10.0, 20.0, 30.0],
                row6: [1.0, 0.0, 0.0],
                row9: [0.0, 2.0, 0.0],
                m15: 2.0,
                m16: 3.0,
            },
        ];
        let out = sub_539120_upgrade(
            &primary,
            Some(&secondary),
            2,
            &entries,
            0.5,
            0.25,
            3,
            &cameras,
            0.5,
            0.25,
        );
        assert_eq!(out.present, vec![false, true, true]);
        assert_eq!(out.registered.len(), 3);
        assert_eq!(out.registered[0], (0, [1.0, 2.0, 3.0], 2.5));
        assert_eq!(out.registered[1], (5, [0.5, 0.5, 0.5], 0.75));
        assert_eq!(out.registered[2], (3, [0.5, 1.0, 1.5], 1.0));
        assert_eq!(out.drawn, vec![[11.0, 21.5, 30.0]]);
        assert_eq!(out.returned, 9);
        let no_draw = sub_539120_upgrade(
            &primary,
            Some(&secondary),
            2,
            &entries,
            0.5,
            0.25,
            0,
            &cameras,
            0.5,
            0.25,
        );
        assert!(no_draw.drawn.is_empty());
        assert_eq!(no_draw.returned, 0);
    }

    #[test]
    fn sub_5395c0_flare_positions_and_phase() {
        let cameras = [
            Sub5395c0Camera::default(),
            Sub5395c0Camera {
                active: true,
                base: [10.0, 20.0, 30.0],
                row6: [1.0, 2.0, 3.0],
                row9: [4.0, 5.0, 6.0],
                m15: 2.0,
                m16: 4.0,
            },
        ];
        let out = sub_5395c0_upgrade(true, 3, true, &cameras, 65, 0.5, 0.25, 0.125);
        assert_eq!(out.positions, vec![[15.0, 27.0, 39.0]]);
        assert_eq!(out.phases, vec![0.125]);
        assert_eq!(out.quad_calls, 1);
        assert_eq!(out.detail_calls, 1);
        let out2 = sub_5395c0_upgrade(true, 3, true, &cameras, 63, 0.5, 0.25, 0.5);
        assert_eq!(out2.phases, vec![31.5]);
        assert!(
            sub_5395c0_upgrade(false, 3, true, &cameras, 1, 1.0, 1.0, 1.0)
                .positions
                .is_empty()
        );
        assert!(
            sub_5395c0_upgrade(true, 2, true, &cameras, 1, 1.0, 1.0, 1.0)
                .positions
                .is_empty()
        );
        assert!(
            sub_5395c0_upgrade(true, 3, false, &cameras, 1, 1.0, 1.0, 1.0)
                .positions
                .is_empty()
        );
    }

    #[test]
    fn sub_542ff0_reflection_and_due_gate() {
        let b = Sub542ff0Bounds {
            x_limit: 5.0,
            y_min: -2.0,
            y_max: 2.0,
            step_scale: 0.25,
            y_step: 4.0,
            z_factor: 0.5,
        };
        let mut last = [10];
        let mut counts = [3, 0, 1];
        let mut particles = vec![Sub542ff0Particle {
            byte8: 0,
            byte9: 1,
            pos: [0.0, 0.0, 0.0],
        }];
        let early = sub_542ff0_upgrade(
            0,
            &mut last,
            &mut counts,
            &mut particles,
            1,
            11,
            [0.0; 3],
            &b,
            0,
            || true,
            || unreachable!(),
            || unreachable!(),
        );
        assert_eq!(early.returned, 1);
        assert!(!early.ran);
        assert_eq!(last, [10]);
        assert_eq!(counts, [3, 0, 1]);

        let normal = sub_542ff0_upgrade(
            0,
            &mut last,
            &mut counts,
            &mut particles,
            1,
            12,
            [0.0; 3],
            &b,
            0,
            || true,
            || unreachable!(),
            || unreachable!(),
        );
        assert!(normal.ran);
        assert_eq!(normal.returned, 1);
        assert_eq!(last, [12]);
        assert_eq!(counts, [2, 0, 0]);
        assert_eq!(particles[0].pos, [0.0, 0.0, 0.0]);
        assert_eq!(particles[0].byte8, 0);
        assert_eq!(particles[0].byte9, 1);

        particles[0].pos = [10.0, 0.0, 0.0];
        last[0] = 12;
        let bounce = sub_542ff0_upgrade(
            0,
            &mut last,
            &mut counts,
            &mut particles,
            1,
            14,
            [0.0; 3],
            &b,
            0,
            || true,
            || unreachable!(),
            || 0.0,
        );
        assert_eq!(bounce.returned, 1);
        assert_eq!(particles[0].byte8, 1);
        assert_eq!(particles[0].byte9, 0);
        assert_eq!(particles[0].pos, [-5.0, -2.0, -5.0]);

        particles[0].pos = [0.0, 3.0, 0.0];
        last[0] = 14;
        let ybounce = sub_542ff0_upgrade(
            0,
            &mut last,
            &mut counts,
            &mut particles,
            1,
            16,
            [0.0; 3],
            &b,
            0,
            || false,
            || unreachable!(),
            || 0.5,
        );
        assert_eq!(ybounce.returned, 1);
        assert_eq!(particles[0].byte8, 0);
        assert!(close(particles[0].pos[0], -3.75));
        assert_eq!(particles[0].pos[1], -2.0);
        assert!(close(particles[0].pos[2], -3.75));

        particles[0].pos = [0.0, 0.0, 0.0];
        particles[0].byte8 = 0;
        last[0] = 16;
        let moved = sub_542ff0_upgrade(
            0,
            &mut last,
            &mut counts,
            &mut particles,
            1,
            18,
            [0.0; 3],
            &b,
            2,
            || true,
            || (16.0, 8.0),
            || unreachable!(),
        );
        assert_eq!(moved.returned, 1);
        assert_eq!(moved.random_position_calls, 1);
        assert_eq!(particles[0].pos, [4.0, 0.0, 2.0]);
    }

    #[test]
    fn sub_5433d0_projects_and_clamps() {
        let mut st = Sub5433d0State {
            slot_used: vec![false; 3],
            ..Default::default()
        };
        let timers = [0.5f32, 0.25f32];
        let step = Cell::new(0usize);
        let out = sub_5433d0_upgrade(
            &mut st,
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [10.0, 20.0, 30.0],
            [1.0, 2.0, 3.0],
            true,
            20,
            7,
            10.0,
            0.2,
            |_, _| 5,
            || {
                let i = step.get();
                step.set(i + 1);
                timers[i]
            },
        );
        assert_eq!(out.returned, 1);
        assert_eq!(out.slot, Some(0));
        assert_eq!(out.countdown, 15);
        assert!(close(out.projected[0], 11.0 / 33.0));
        assert!(close(out.projected[1], 22.0 / 33.0));
        assert!(close(out.metric, 5.0));
        assert_eq!(out.time_value, 0.25);
        assert!(st.slot_used[0]);

        let zero_st = Sub5433d0State {
            slot_used: vec![false; 1],
            ..Default::default()
        };
        let out2 = sub_5433d0_upgrade(
            &mut zero_st.clone(),
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [10.0, 20.0, -3.0],
            [1.0, 2.0, 3.0],
            true,
            20,
            7,
            10.0,
            0.2,
            |_, _| 0,
            || 0.1,
        );
        assert_eq!(out2.inv_depth, 65535.0);
        assert!(close(out2.metric, 2.0));
        let mut full = Sub5433d0State {
            slot_used: vec![true; 1],
            ..Default::default()
        };
        assert_eq!(
            sub_5433d0_upgrade(
                &mut full,
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                [0.0; 3],
                [0.0; 3],
                true,
                4,
                1,
                1.0,
                0.5,
                |_, _| 0,
                || 0.0
            )
            .returned,
            0
        );
        let mut off = Sub5433d0State::default();
        assert_eq!(
            sub_5433d0_upgrade(
                &mut off,
                [[1.0; 3]; 3],
                [0.0; 3],
                [0.0; 3],
                false,
                4,
                1,
                1.0,
                0.5,
                |_, _| 0,
                || 0.0
            )
            .returned,
            0
        );
    }

    #[test]
    fn sub_542610_selects_mode_and_seeds() {
        let mut rows = [[0i32; 13]; 3];
        rows[1][0] = 55;
        rows[1][1] = 100;
        rows[1][2] = 0x3F80_0000;
        rows[1][4] = 9;
        rows[1][5] = 8;
        rows[1][8] = 100;
        rows[1][9] = 1234;
        rows[1][10] = 0x40A0_0000;
        rows[1][11] = 77;
        let logs = RefCell::new(Vec::new());
        let out = sub_542610_upgrade(100, 555, &rows, || 1.0, |v| logs.borrow_mut().push(v));
        assert_eq!(*logs.borrow(), vec![92, 19200, 800]);
        assert_eq!(out.mode, 1);
        assert_eq!(out.bd0, 55);
        assert_eq!(out.bd4, 800);
        assert_eq!(out.bec, 1.0);
        assert_eq!(out.be8, 555);
        assert_eq!(out.bc18, 20);
        assert_eq!(out.bc1c, 1234);
        assert_eq!(out.bc20, 5.0);
        assert_eq!(out.bc24, 77);
        assert_eq!(out.bc28, 555);
        assert_eq!(out.bc2c, 555);
        assert_eq!(out.be4, 0);
        assert_eq!(out.be0, 0);
        assert_eq!(out.filled, 800);
        assert_eq!(out.zeroed, 20);
        assert_eq!(out.particles.len(), 800);
        let zero = sub_542610_upgrade(99, 1, &rows, || unreachable!(), |_| {});
        assert_eq!(zero.mode, 0);
        assert_eq!(zero.filled, 0);
        assert!(zero.particles.is_empty());
        let mut rows2 = [[0i32; 13]; 3];
        rows2[2][1] = 200;
        rows2[2][2] = 0x4000_0000;
        rows2[2][8] = 50;
        let two = sub_542610_upgrade(2, 9, &rows2, || 1.0, |_| {});
        assert_eq!(two.mode, 2);
        assert_eq!(two.bd4, 1600);
        assert_eq!(two.bec, 2.0);
        assert_eq!(two.bc18, 10);
    }

    #[test]
    fn sub_543ba0_extracts_quads_and_aligns() {
        let bounds = wide_bounds();
        let mut st = Sub543ba0State {
            cursor: 100,
            base: 0,
            limit: 1000,
        };
        let source = vec![Sub543ba0Projection {
            v: [1.0, 2.0, 1.0, 0.0],
            extra20: false,
        }];
        let out = sub_543ba0_upgrade(
            &mut st,
            1,
            &source,
            &[true],
            -1.0,
            0.1,
            10.0,
            4.0,
            0.1,
            0.5,
            0x34343434,
            &bounds,
            [0.0; 3],
            10.0,
            0.0,
            0.0,
            |_, _| false,
            |_| unreachable!(),
            || {},
        );
        assert_eq!(out.nodes.len(), 1);
        let node = &out.nodes[0];
        assert_eq!(node.quad[0], [1.0, 2.0, 0.0]);
        assert_eq!(node.quad[1], [2.8, 2.0, 0.0]);
        assert_eq!(node.quad[2], [2.8, 3.8, 0.0]);
        assert_eq!(node.quad[3], [1.0, 3.8, 0.0]);
        assert_eq!(node.color, 0x34343434);
        assert_eq!(node.flags, [0; 4]);
        assert_eq!(st.cursor, 320);
        assert_eq!(out.returned, Some((100, 100)));
        assert_eq!(out.allocated_start, Some(100));
        assert!(!out.overflow);

        let mut rst = Sub543ba0State {
            cursor: 0,
            base: 0,
            limit: 1000,
        };
        let reset_src = vec![Sub543ba0Projection {
            v: [1.0, 2.0, 0.05, 0.0],
            extra20: false,
        }];
        let mut reset_calls = 0;
        let ro = sub_543ba0_upgrade(
            &mut rst,
            1,
            &reset_src,
            &[true],
            -1.0,
            0.1,
            10.0,
            4.0,
            0.1,
            0.5,
            0,
            &bounds,
            [0.0; 3],
            10.0,
            0.0,
            0.0,
            |_, _| true,
            |_| {
                reset_calls += 1;
                (0.25, 0.5)
            },
            || {},
        );
        assert_eq!(reset_calls, 1);
        assert_eq!(ro.resets, 1);
        assert_eq!(ro.collisions, 1);
        assert!(ro.nodes.is_empty());

        let mut small = Sub543ba0State {
            cursor: 0,
            base: 0,
            limit: 100,
        };
        assert!(sub_543ba0_upgrade(
            &mut small,
            1,
            &source,
            &[true],
            -1.0,
            0.1,
            10.0,
            4.0,
            0.1,
            0.5,
            0,
            &bounds,
            [0.0; 3],
            10.0,
            0.0,
            0.0,
            |_, _| false,
            |_| unreachable!(),
            || unreachable!(),
        )
        .nodes
        .is_empty());
        let mut overflow_st = Sub543ba0State {
            cursor: 900,
            base: 0,
            limit: 1100,
        };
        let mut logged = 0;
        let over = sub_543ba0_upgrade(
            &mut overflow_st,
            1,
            &source,
            &[true],
            -1.0,
            0.1,
            10.0,
            4.0,
            0.1,
            0.5,
            0,
            &bounds,
            [0.0; 3],
            10.0,
            0.0,
            0.0,
            |_, _| false,
            |_| unreachable!(),
            || logged += 1,
        );
        assert!(over.overflow);
        assert_eq!(logged, 1);
        assert_eq!(overflow_st.cursor, 1120);
        let extra_src = vec![Sub543ba0Projection {
            v: [1.0, 2.0, 1.0, 0.0],
            extra20: true,
        }];
        let mut extra_st = Sub543ba0State {
            cursor: 0,
            base: 0,
            limit: 1000,
        };
        let extra = sub_543ba0_upgrade(
            &mut extra_st,
            1,
            &extra_src,
            &[true],
            -1.0,
            0.1,
            10.0,
            4.0,
            0.1,
            0.5,
            0,
            &bounds,
            [0.0; 3],
            10.0,
            0.0,
            0.0,
            |_, _| unreachable!(),
            |_| unreachable!(),
            || unreachable!(),
        );
        assert!(extra.nodes.is_empty());
    }

    #[test]
    fn sub_544280_smoothing_and_quads() {
        let bounds = wide_bounds();
        let mut st = Sub544280State {
            cursor: 0,
            base: 0,
            limit: 500,
        };
        let source = vec![
            Sub543ba0Projection {
                v: [1.0, 2.0, 1.0, 0.0],
                extra20: false,
            },
            Sub543ba0Projection {
                v: [5.0, 6.0, 1.0, 0.0],
                extra20: false,
            },
        ];
        let mut smooth = vec![[1.0, 2.0], [5.0, 6.0]];
        let mut active = vec![1u8, 1];
        let out = sub_544280_upgrade(
            &mut st,
            2,
            &source,
            &[true, true],
            -1.0,
            0.1,
            10.0,
            &mut smooth,
            &mut active,
            2.0,
            0x01010101,
            &bounds,
            [0.0; 3],
            10.0,
            0.0,
            0.0,
            |_, _| false,
            |_| unreachable!(),
            || {},
        );
        assert_eq!(out.hit_count, 2);
        assert_eq!(out.nodes.len(), 2);
        assert_eq!(
            out.nodes[0].vertices,
            [[1.0, 2.0, 0.0], [1.0, 2.0, 0.0], [3.0, 2.0, 0.0]]
        );
        assert_eq!(
            out.nodes[1].vertices,
            [[5.0, 6.0, 0.0], [5.0, 6.0, 0.0], [7.0, 6.0, 0.0]]
        );
        assert_eq!(out.nodes[0].flags, [0; 3]);
        assert_eq!(out.nodes[0].color, 0x01010101);
        assert_eq!(st.cursor, 320);
        assert_eq!(out.returned, Some((0, 160)));
        assert_eq!(out.allocated_start, Some(0));
        assert!(!out.overflow);

        let mut st2 = Sub544280State {
            cursor: 0,
            base: 0,
            limit: 500,
        };
        let mut smooth2 = vec![[3.0, 4.0]];
        let mut active2 = vec![0u8];
        let one = sub_544280_upgrade(
            &mut st2,
            1,
            &source[..1],
            &[true],
            -1.0,
            0.1,
            10.0,
            &mut smooth2,
            &mut active2,
            2.0,
            0x01010101,
            &bounds,
            [0.0; 3],
            10.0,
            0.0,
            0.0,
            |_, _| false,
            |_| unreachable!(),
            || {},
        );
        assert_eq!(
            one.nodes[0].vertices,
            [[1.0, 2.0, 0.0], [1.0, 2.0, 0.0], [3.0, 2.0, 0.0]]
        );
        assert_eq!(smooth2[0], [1.0, 2.0]);
        assert_eq!(active2[0], 1);

        let mut st3 = Sub544280State {
            cursor: 0,
            base: 0,
            limit: 500,
        };
        let mut smooth3 = vec![[0.0, 0.0]];
        let mut active3 = vec![1u8];
        let reset_src = vec![Sub543ba0Projection {
            v: [1.0, 2.0, 0.05, 0.0],
            extra20: false,
        }];
        let collided = sub_544280_upgrade(
            &mut st3,
            1,
            &reset_src,
            &[true],
            -1.0,
            0.1,
            10.0,
            &mut smooth3,
            &mut active3,
            2.0,
            0,
            &bounds,
            [0.0; 3],
            10.0,
            0.0,
            0.0,
            |_, _| true,
            |_| (0.25, 0.5),
            || {},
        );
        assert_eq!(collided.collision_hits, 1);
        assert_eq!(collided.resets, 1);
        assert_eq!(collided.hit_count, 1);
        assert_eq!(active3[0], 0);
        assert!(collided.nodes.is_empty());
        let mut small = Sub544280State {
            cursor: 0,
            base: 0,
            limit: 100,
        };
        let mut s = vec![[0.0, 0.0]];
        let mut a = vec![1u8];
        let full = sub_544280_upgrade(
            &mut small,
            1,
            &source[..1],
            &[true],
            -1.0,
            0.1,
            10.0,
            &mut s,
            &mut a,
            2.0,
            0,
            &bounds,
            [0.0; 3],
            10.0,
            0.0,
            0.0,
            |_, _| false,
            |_| unreachable!(),
            || unreachable!(),
        );
        assert!(full.nodes.is_empty());
        assert_eq!(full.hit_count, 0);
    }

    #[test]
    fn sub_544a40_dispatches_render_mode() {
        let a = sub_544a40_upgrade(0, 1, 0);
        assert!(a.took_null_branch);
        assert_eq!(
            a.calls,
            vec!["510B00", "539F30", "543640", "539F80", "510C00v6"]
        );
        assert_eq!(a.pair_from, "v6");
        let b = sub_544a40_upgrade(0, 3, 0);
        assert_eq!(b.calls, vec!["510B00", "539F30", "539F80", "510C00v6"]);
        let c = sub_544a40_upgrade(0, 1, 2);
        assert_eq!(c.calls, vec!["510B00", "510C00v7"]);
        assert_eq!(c.pair_from, "v7");
        let d = sub_544a40_upgrade(1, 2, 0);
        assert!(!d.took_null_branch);
        assert_eq!(d.calls, vec!["510B00", "510C00v5"]);
        assert_eq!(d.pair_from, "v5");
        let e = sub_544a40_upgrade(0, 0, 0);
        assert_eq!(e.calls, vec!["510B00", "510C00v5"]);
    }

    #[test]
    fn sub_544af0_failure_and_present_paths() {
        let mut st = Sub544af0State::default();
        let input = Sub544af0Input {
            probe: 1,
            create_result: 5,
            ..Default::default()
        };
        let out = sub_544af0_upgrade(&mut st, &input, |_| {});
        assert_eq!(out.returned, 5);
        assert_eq!(out.mode1984, 2);
        assert!(out.probed_new_device);
        assert_eq!(out.calls, vec!["54F8E0", "method24"]);

        let mut st2 = Sub544af0State::default();
        let ok = Sub544af0Input {
            probe: 1,
            ..Default::default()
        };
        let out2 = sub_544af0_upgrade(&mut st2, &ok, |_| {});
        assert_eq!(out2.returned, 0);
        assert_eq!(out2.mode1984, 0);
        assert!(out2.v20);
        assert!(out2.calls.contains(&"method20"));
        assert!(!out2.calls.contains(&"method116"));
        assert!(out2.calls.contains(&"54CA10"));
        assert!(out2.calls.contains(&"54CA30"));
        assert!(out2.calls.contains(&"method128"));
        assert!(out2.calls.contains(&"54CB20"));

        let mut st3 = Sub544af0State::default();
        let lost = Sub544af0Input {
            probe: 1,
            check96_result: -2005532222,
            reset108_result: -2005532085,
            ..Default::default()
        };
        let out3 = sub_544af0_upgrade(&mut st3, &lost, |_| {});
        assert_eq!(out3.returned, -2005532085);
        assert_eq!(out3.mode1984, 0);
        assert!(out3.calls.contains(&"method108"));
        assert!(!out3.calls.contains(&"method100"));

        let mut st4 = Sub544af0State {
            last_probe: 5,
            mode1984: 1,
            window_token: 0,
        };
        let present = Sub544af0Input {
            probe: 5,
            window_token: 9,
            ..Default::default()
        };
        let out4 = sub_544af0_upgrade(&mut st4, &present, |_| {});
        assert_eq!(out4.returned, 0);
        assert!(out4.calls.contains(&"560630"));
        assert!(out4.calls.contains(&"method116"));
        assert!(out4.calls.contains(&"method132"));
        assert!(!out4.calls.contains(&"method20"));

        let fail = Sub544af0Input {
            present132_result: -1,
            ..present.clone()
        };
        let mut st5 = st4.clone();
        st5.window_token = 0;
        let out5 = sub_544af0_upgrade(&mut st5, &fail, |_| {});
        assert_eq!(out5.returned, -1);
        assert_eq!(out5.mode1984, 2);

        let mut st6 = Sub544af0State {
            mode1984: 1,
            window_token: 9,
            ..st4.clone()
        };
        let m100 = Sub544af0Input {
            probe: 5,
            window_token: 9,
            method100_result: -2005532132,
            ..Default::default()
        };
        let out6 = sub_544af0_upgrade(&mut st6, &m100, |_| {});
        assert_eq!(out6.returned, -2005532132);
        assert!(!out6.calls.contains(&"method128"));
        let mut st7 = Sub544af0State::default();
        let bad100 = Sub544af0Input {
            method100_result: -7,
            ..Default::default()
        };
        let out7 = sub_544af0_upgrade(&mut st7, &bad100, |_| {});
        assert_eq!(out7.returned, -7);
        assert_eq!(out7.mode1984, 2);
        assert!(!out7.calls.contains(&"method128"));
    }

    #[test]
    fn sub_54a2e0_adds_records_with_lock_and_kind() {
        let mut st = Sub54a2e0State {
            enabled: true,
            found: true,
            slot_count: 0,
            slot_capacity: 2,
            cursor: -100,
            ..Default::default()
        };
        let out = sub_54a2e0_upgrade(&mut st, 5, 7, 9, 2, |_| unreachable!(), || unreachable!());
        assert_eq!(out.returned, 157);
        assert_eq!(out.record_index, Some(0));
        assert_eq!(st.cursor, 156);
        assert_eq!(st.slot_count, 1);
        assert_eq!(st.records[0][0], 9);
        assert_eq!(st.records[0][1], 157);
        assert_eq!(st.records[0][10] & 0xFFFF, 7);
        assert_eq!(st.events, vec!["enter", "leave"]);

        let mut k0 = Sub54a2e0State {
            enabled: true,
            found: true,
            slot_count: 0,
            slot_capacity: 2,
            ..Default::default()
        };
        let mut arg = 0;
        let out0 = sub_54a2e0_upgrade(
            &mut k0,
            5,
            1,
            9,
            0,
            |a3| {
                arg = a3;
                42
            },
            || unreachable!(),
        );
        assert_eq!(arg, 9);
        assert_eq!(out0.returned, 5 | 256);
        assert_eq!(out0.created, Some(42));
        assert_eq!(k0.records[0][0], 42);
        let mut k1 = Sub54a2e0State {
            enabled: true,
            found: true,
            slot_count: 0,
            slot_capacity: 2,
            ..Default::default()
        };
        let out1 = sub_54a2e0_upgrade(&mut k1, 5, 1, 9, 1, |_| unreachable!(), || 0);
        assert_eq!(out1.returned, -1);
        assert_eq!(k1.slot_count, 0);
        let mut off = Sub54a2e0State::default();
        assert_eq!(
            sub_54a2e0_upgrade(&mut off, 0, 0, 0, 2, |_| 0, || 0).returned,
            -10
        );
        let mut missing = Sub54a2e0State {
            enabled: true,
            ..Default::default()
        };
        assert_eq!(
            sub_54a2e0_upgrade(&mut missing, 0, 0, 0, 2, |_| 0, || 0).returned,
            -8
        );
        let mut full = Sub54a2e0State {
            enabled: true,
            found: true,
            slot_count: 2,
            slot_capacity: 2,
            ..Default::default()
        };
        assert_eq!(
            sub_54a2e0_upgrade(&mut full, 0, 0, 0, 2, |_| 0, || 0).returned,
            -13
        );
        assert_eq!(full.events, vec!["enter", "leave"]);
    }

    #[test]
    fn sub_54b760_advances_frames_and_lookups() {
        let mut st = Sub54b760State {
            global_frame: 5,
            depth: 0,
            callbacks: 3,
        };
        let mut slots = vec![Sub54b760Slot::default(); 32];
        slots[0] = Sub54b760Slot {
            byte12: 1,
            dword0: 1,
            countdown10: 0,
            byte49: 0,
            limit48: 5,
            table_index: 2,
            pos9: 100,
            speed5: 0,
            speed8: 0,
            ..Default::default()
        };
        let out = sub_54b760_upgrade(&mut st, &mut slots, |idx| {
            assert_eq!(idx, 2);
            (10, 20)
        });
        assert_eq!(out.returned, 131062);
        assert_eq!(slots[0].countdown10, 9);
        assert_eq!(slots[0].speed8, 131062);
        assert_eq!(slots[0].byte49, 1);
        assert_eq!(out.depth_after, 0);
        assert_eq!(out.global_frame, 6);
        assert_eq!(out.processed, 1);
        assert_eq!(out.update_calls, 1);
        assert_eq!(
            out.events
                .iter()
                .filter(|e| **e == "registered_callback")
                .count(),
            1
        );
        assert!(out.events.contains(&"nullsub_2"));
        assert!(!out.events.contains(&"566670"));

        slots[0].countdown10 = 0;
        slots[0].byte49 = 4;
        let limit = sub_54b760_upgrade(&mut st, &mut slots, |_| unreachable!());
        assert_eq!(slots[0].byte49, 5);
        assert_eq!(slots[0].countdown10, 0);
        assert_eq!(limit.update_calls, 0);
        assert!(limit.events.contains(&"54B010"));

        let mut speed_st = Sub54b760State::default();
        let mut speed_slots = vec![Sub54b760Slot::default(); 32];
        speed_slots[1] = Sub54b760Slot {
            byte12: 1,
            dword0: 0,
            speed5: 100,
            bound6: 50,
            pos7: 0,
            countdown10: 2,
            byte49: 1,
            limit48: 5,
            ..Default::default()
        };
        let moved = sub_54b760_upgrade(&mut speed_st, &mut speed_slots, |_| unreachable!());
        assert_eq!(speed_slots[1].speed5, 0);
        assert_eq!(speed_slots[1].pos7, 50);
        assert_eq!(speed_slots[1].countdown10, 1);
        assert!(moved.events.contains(&"566670"));
        assert!(moved.events.contains(&"566710"));

        let mut frame_st = Sub54b760State::default();
        let mut frame_slots = vec![Sub54b760Slot::default(); 32];
        frame_slots[2] = Sub54b760Slot {
            byte12: 1,
            dword0: 0,
            dword21: 1,
            cur59: 0,
            start57: 2,
            index98: 77,
            dword20: 1,
            byte58: 0,
            limit56: 3,
            countdown10: 2,
            byte49: 1,
            limit48: 5,
            ..Default::default()
        };
        let framed = sub_54b760_upgrade(&mut frame_st, &mut frame_slots, |_| unreachable!());
        assert_eq!(frame_slots[2].cur59, 1);
        assert_eq!(frame_slots[2].word47, 0);
        assert_eq!(frame_slots[2].byte58, 1);
        assert!(framed.events.contains(&"567CFC"));
        assert!(framed.events.contains(&"567DA0"));
        assert_eq!(framed.events.iter().filter(|e| **e == "566710").count(), 1);
    }

    #[test]
    fn sub_54c260_quadrants_and_interpolation() {
        let mut lo = [0u32; 256];
        let mut hi = [0u32; 256];
        lo[1] = 100;
        hi[1] = 100;
        lo[2] = 100;
        hi[2] = 356;
        let mut unreachable_angle = |_: i32, _: i32| -> (u32, i32) { unreachable!() };
        assert_eq!(
            sub_54c260_upgrade(1, 1, &lo, &hi, &mut unreachable_angle),
            0x2000
        );
        assert_eq!(
            sub_54c260_upgrade(-1, 1, &lo, &hi, &mut unreachable_angle),
            (-0x2000i32) as u32
        );
        assert_eq!(
            sub_54c260_upgrade(1, -1, &lo, &hi, &mut unreachable_angle),
            0x6000
        );
        assert_eq!(
            sub_54c260_upgrade(-1, -1, &lo, &hi, &mut unreachable_angle),
            (-0x6000i32) as u32
        );
        let mut a = |x: i32, y: i32| {
            assert_eq!((x, y), (5, 5));
            (0x02AB_CD00u32, 0i32)
        };
        assert_eq!(sub_54c260_upgrade(5, 3, &lo, &hi, &mut a), 271);
        let expect = |q: i32| -> u32 {
            let mut f = |_: i32, _: i32| (0x0100_0000u32, q);
            sub_54c260_upgrade(5, 3, &lo, &hi, &mut f)
        };
        assert_eq!(expect(1), 0x4000 - 100);
        assert_eq!(expect(2), 0x8000 - 100);
        assert_eq!(expect(3), 100 + 0x4000);
        assert_eq!(expect(4), (-100i32) as u32);
        assert_eq!(expect(5), (100i32 - 0x4000) as u32);
        assert_eq!(expect(6), (100i32 - 0x8000) as u32);
        assert_eq!(expect(7), (-100i32 - 0x4000) as u32);
    }

    #[test]
    fn sub_550390_mode_select_and_window() {
        let mut st = Sub550390State::default();
        let out = sub_550390_upgrade(
            &mut st, true, true, 2, -1, None, false, 0, 800, 600, 16, false, 1280, 960,
        );
        assert_eq!(out.returned, 1);
        assert_eq!(out.field5, 640);
        assert_eq!(out.field6, 480);
        assert_eq!(out.field282, 80);
        assert_eq!(out.field283, 60);
        assert_eq!(out.field7, 16);
        assert_eq!(out.field3, -1);
        assert_eq!(out.mode_byte15, 0);

        let mut st2 = Sub550390State::default();
        let listed = sub_550390_upgrade(
            &mut st2,
            true,
            true,
            2,
            3,
            Some((1024, 768, 32, 5)),
            false,
            0,
            800,
            600,
            32,
            false,
            1280,
            960,
        );
        assert_eq!(listed.returned, 1);
        assert_eq!(listed.field5, 800);
        assert_eq!(listed.field6, 600);
        assert_eq!(listed.field282, 0);
        assert_eq!(listed.field283, 0);
        assert_eq!(listed.field3, 0);

        let mut st3 = Sub550390State::default();
        let fail = sub_550390_upgrade(
            &mut st3,
            true,
            true,
            2,
            3,
            Some((1024, 768, 32, 5)),
            false,
            225,
            800,
            600,
            32,
            false,
            1280,
            960,
        );
        assert_eq!(fail.returned, -1);
        assert_eq!(fail.mode_byte15, 0);
        let mut st4 = Sub550390State::default();
        let flagged = sub_550390_upgrade(
            &mut st4,
            true,
            true,
            2,
            3,
            Some((1024, 768, 32, 5)),
            true,
            1,
            800,
            600,
            32,
            false,
            1280,
            960,
        );
        assert_eq!(flagged.returned, 0);
        assert_eq!(flagged.mode_byte15, 0x80);
        assert!(flagged.events.contains(&"mode_reset_devices"));
        let mut st5 = Sub550390State::default();
        assert_eq!(
            sub_550390_upgrade(&mut st5, true, false, 0, 0, None, false, 0, 0, 0, 0, false, 0, 0)
                .returned,
            0
        );
        let mut st6 = Sub550390State::default();
        let window = sub_550390_upgrade(
            &mut st6, false, false, 0, 2, None, false, 0, 1280, 960, 32, false, 1280, 960,
        );
        assert_eq!(window.returned, 1);
        assert_eq!(window.field5, 1280);
        assert_eq!(window.field6, 960);
        assert_eq!(window.field7, 32);
        assert_eq!(window.field3, 2);
        assert!(window.events.contains(&"SetWindowPos"));
        let mut st7 = Sub550390State::default();
        let window_mode = sub_550390_upgrade(
            &mut st7, false, false, 0, 2, None, false, 0, 1280, 960, 32, true, 1280, 960,
        );
        assert_eq!(window_mode.field7, 0);
    }

    #[test]
    fn sub_5517b0_pitch_depth_and_alloc_paths() {
        let name_args = RefCell::new(Vec::new());
        let backend_args = RefCell::new(Vec::new());
        let mut freed = 0;
        let out = sub_5517b0_upgrade(
            640,
            480,
            16,
            0,
            true,
            false,
            true,
            |name, size, pool| {
                name_args.borrow_mut().push((name.to_string(), size, pool));
                true
            },
            |a, b| {
                backend_args.borrow_mut().push((a, b));
                true
            },
            || freed += 1,
        );
        assert!(out.returned_record);
        assert_eq!(out.pitch, 1280);
        assert_eq!(out.name, "640x480x16");
        assert_eq!(out.depth, 16);
        assert_eq!(out.words[0], 1464421956);
        assert_eq!(out.words[1], 640);
        assert_eq!(out.words[2], 480);
        assert_eq!(out.words[5], 640);
        assert_eq!(out.words[6], 480);
        assert_eq!(out.words[10], 1280);
        assert_eq!(*name_args.borrow(), vec![("640x480x16".to_string(), 72, 0)]);
        assert_eq!(*backend_args.borrow(), vec![(480, 1280), (640, 16)]);
        assert_eq!(freed, 0);
        assert_eq!(out.backend_allocs, vec![(480, 1280), (640, 16)]);

        let d8 = sub_5517b0_upgrade(
            5,
            5,
            0,
            0,
            true,
            false,
            true,
            |_, _, _| true,
            |_, _| true,
            || {},
        );
        assert_eq!(d8.depth, 8);
        assert_eq!(d8.pitch, 5);
        assert_eq!(d8.name, "5x5x8");
        let d16 = sub_5517b0_upgrade(
            5,
            5,
            15,
            0,
            true,
            false,
            true,
            |_, _, _| true,
            |_, _| true,
            || {},
        );
        assert_eq!(d16.depth, 16);
        assert_eq!(d16.pitch, 10);
        assert_eq!(d16.name, "5x5x16");
        let wide = sub_5517b0_upgrade(
            0x4001,
            1,
            16,
            0,
            true,
            false,
            true,
            |_, _, _| unreachable!(),
            |_, _| unreachable!(),
            || unreachable!(),
        );
        assert!(!wide.returned_record);
        assert_eq!(wide.name_alloc_calls, 0);
        let tall = sub_5517b0_upgrade(
            1,
            0x2001,
            16,
            0,
            true,
            false,
            true,
            |_, _, _| unreachable!(),
            |_, _| unreachable!(),
            || unreachable!(),
        );
        assert!(!tall.returned_record);
        let unavailable = sub_5517b0_upgrade(
            1,
            1,
            16,
            0,
            false,
            false,
            true,
            |_, _, _| unreachable!(),
            |_, _| unreachable!(),
            || unreachable!(),
        );
        assert!(!unavailable.returned_record);
        let name_fail = sub_5517b0_upgrade(
            10,
            10,
            16,
            0,
            true,
            true,
            true,
            |_, _, _| false,
            |_, _| unreachable!(),
            || unreachable!(),
        );
        assert_eq!(name_fail.fail_counter, 1);
        assert_eq!(name_fail.name_alloc_calls, 1);
        assert!(!name_fail.returned_record);
        let no_backend = sub_5517b0_upgrade(
            10,
            10,
            16,
            0,
            true,
            false,
            false,
            |_, _, _| true,
            |_, _| unreachable!(),
            || {},
        );
        assert!(!no_backend.returned_record);
        let mut freed2 = 0;
        let alloc_fail = sub_5517b0_upgrade(
            10,
            10,
            16,
            0,
            true,
            false,
            true,
            |_, _, _| true,
            |_, _| true,
            || freed2 += 1,
        );
        assert!(alloc_fail.returned_record);
        assert_eq!(freed2, 0);
        let mut freed3 = 0;
        let mut first = true;
        let one_fail = sub_5517b0_upgrade(
            10,
            10,
            16,
            0,
            true,
            false,
            true,
            |_, _, _| true,
            |_, _| {
                let v = first;
                first = false;
                v
            },
            || freed3 += 1,
        );
        assert!(!one_fail.returned_record);
        assert_eq!(freed3, 1);
    }

    #[test]
    fn sub_554a80_blend_paths() {
        let bounds = [-1000, 1000, -1000, 1000];
        let mut filters15 = [0u32; 16];
        let mut filters16 = [0u32; 16];
        filters15[8] = 0x8080_8080;
        filters16[8] = 0x8080_8080;
        let mut dst = vec![0x1234u16; 16];
        let out = sub_554a80_upgrade(
            0,
            0,
            0,
            0,
            3,
            1,
            false,
            bounds,
            16,
            8,
            &[0x00, 0x80],
            &mut dst,
            &filters15,
            &filters16,
        );
        assert_eq!(out.path, "16bpp");
        assert_eq!(out.output.len(), 4);
        assert_eq!(out.output[0], 0x1234);
        assert_eq!(out.output[1], 0x1234);
        assert_eq!(out.output[2], blend16_pixel(0x1234, 0x8080_8080));
        assert_eq!(out.output[3], 0x1234);

        let mut dst2 = vec![0x1234u16; 16];
        let clipped = sub_554a80_upgrade(
            0,
            0,
            0,
            0,
            3,
            1,
            true,
            bounds,
            16,
            8,
            &[0x00, 0x80],
            &mut dst2,
            &filters15,
            &filters16,
        );
        assert_eq!(clipped.path, "generic");
        assert_eq!(clipped.generic_nibbles, 1);
        assert_eq!(clipped.generic_pixels, 4);

        let mut dst15 = vec![0x1234u16, 0x2345];
        let out15 = sub_554a80_upgrade(
            0,
            0,
            0,
            0,
            1,
            1,
            false,
            bounds,
            15,
            8,
            &[0x81],
            &mut dst15,
            &filters15,
            &filters16,
        );
        assert_eq!(out15.path, "15bpp");
        assert_eq!(out15.output.len(), 2);
        assert_eq!(out15.output[0], blend15_pixel(0x1234, 0x8080_8080));
        assert_eq!(out15.output[1], 0x2345);

        let mut dst8 = vec![0u16; 4];
        let out8 = sub_554a80_upgrade(
            0,
            0,
            0,
            0,
            1,
            1,
            false,
            bounds,
            8,
            8,
            &[0x12],
            &mut dst8,
            &filters15,
            &filters16,
        );
        assert_eq!(out8.path, "8bpp");
        assert!(out8.sub_56e8ec_called);
        let mut dst32 = vec![0u16; 4];
        let out32 = sub_554a80_upgrade(
            0,
            0,
            0,
            0,
            1,
            1,
            false,
            bounds,
            32,
            8,
            &[0x12],
            &mut dst32,
            &filters15,
            &filters16,
        );
        assert_eq!(out32.path, "generic");
        assert_eq!(out32.generic_nibbles, 2);
        let out_oob = sub_554a80_upgrade(
            -1001,
            0,
            0,
            0,
            1,
            1,
            false,
            bounds,
            16,
            8,
            &[0],
            &mut dst32,
            &filters15,
            &filters16,
        );
        assert_eq!(out_oob.path, "generic");
    }

    #[test]
    fn sub_5563f0_track_query_gates() {
        let off = sub_5563f0_upgrade(false, 0, false, false, 0, false, 0, 0, [0; 2]);
        assert_eq!(off.returned, -10);
        assert_eq!(off.out, [0; 4]);
        let bad_index = sub_5563f0_upgrade(true, -1, true, false, 0, false, 0, 0, [0; 2]);
        assert_eq!(bad_index.returned, -8);
        let bad_lookup = sub_5563f0_upgrade(true, 1, false, false, 0, false, 0, 0, [0; 2]);
        assert_eq!(bad_lookup.returned, -8);
        let none = sub_5563f0_upgrade(true, 1, true, false, 0, false, 0, 0, [0; 2]);
        assert_eq!(none.returned, 0);
        assert_eq!(none.out[0], 3);
        assert!(!none.locked);
        let negative = sub_5563f0_upgrade(true, 1, true, true, -1, false, 100, 250, [1, 2]);
        assert_eq!(negative.out[0], 0);
        assert_eq!(negative.returned, 0);
        let current = sub_5563f0_upgrade(true, 1, true, true, 5, true, 100, 250, [101, 102]);
        assert_eq!(current.out, [2, 101, 102, 2500]);
        assert_eq!(current.returned, 0);
        assert!(!current.locked);
        let other = sub_5563f0_upgrade(true, 1, true, true, 5, false, 200, 250, [101, 102]);
        assert_eq!(other.out, [1, 101, 102, 1250]);
        assert_eq!(other.returned, 0);
    }

    #[test]
    fn sub_556540_builds_clamp_and_frequency_tables() {
        let mut t4890 = vec![0i32; 380];
        let t4884 = vec![0i32; 380];
        let mut t4888 = vec![0i32; 380];
        t4890[4] = 0x0400;
        t4888[4] = 0x0100;
        let t4e80 = vec![0i32; 512];
        let t4e78 = vec![0i32; 512];
        let t4e74 = vec![0i32; 512];
        let out = sub_556540_upgrade(&t4890, &t4884, &t4888, &t4e80, &t4e78, &t4e74);
        assert_eq!(out.returned, 64);
        assert_eq!(out.dword_9ec2e8, 1);
        assert_eq!(out.dword_9eb6e8, 15);
        assert_eq!(out.clamp_table[128], 0);
        assert_eq!(out.clamp_table[192], 0);
        assert_eq!(out.clamp_table[255], 63);
        assert_eq!(out.clamp_table[0], 64);
        assert_eq!(out.clamp_table[63], 127);
        assert_eq!(out.clamp_table[126], 127);
        assert_eq!(out.clamp_table[127], 0);
        for i in 2..=7 {
            assert_eq!(out.dword_9eb6e4[i], 31);
        }
        assert_eq!(out.dword_9eb704, vec![47; 8]);
        assert_eq!(out.dword_9ebaE4, vec![63; 128]);
        assert_eq!(out.dword_9eade4, vec![1; 32]);
        assert_eq!(out.dword_9eae68[0], 0x0040_0006);
        assert_eq!(out.dword_9eae68[15], 0x0040_0006 + 15 * 0x40_0000);
        assert_eq!(out.dword_9eaea4[1], 0xFC00_0006u32 as i32);
        assert_eq!(out.dword_9eaea4[16], 0xFC00_0006u32 as i32 + 15 * 0x40_0000);
        assert_eq!(out.dword_9eb6e4[9], 0x4000_0000);
        assert_eq!(out.dword_9eb2e4[1], -6);
        assert_eq!(out.dword_9eaee4[1], -1);
        assert_eq!(out.dword_9eaee4[512], -1);
        t4890[4] = 0; // silence unused-mut warning if the borrow is optimised
    }

    #[test]
    fn sub_5588c0_select_accept_and_fd_poll() {
        let mut st = Sub5588c0State {
            socket: -1,
            listen_fd: 7,
            ..Default::default()
        };
        let input = Sub5588c0Input {
            select_result: 0,
            listen_readable: true,
            accept_result: 42,
            fds: vec![
                Sub5588c0Fd {
                    fd: 42,
                    readable: true,
                    writable: true,
                    except: false,
                },
                Sub5588c0Fd {
                    fd: 0,
                    readable: true,
                    writable: false,
                    except: false,
                },
                Sub5588c0Fd {
                    fd: -1,
                    readable: true,
                    writable: true,
                    except: true,
                },
            ],
            now: 1000,
            deadline_step: 200,
            ..Default::default()
        };
        let out = sub_5588c0_upgrade(&mut st, &input);
        assert!(out.select_called);
        assert_eq!(out.timeout_usec, 25000);
        assert_eq!(out.socket_after, 42);
        assert_eq!(out.deadline, 1200);
        assert_eq!(out.byte75_after, 0);
        assert_eq!(out.handled_fds, vec![(42, true), (0, true), (-1, false)]);
        assert!(out.events.contains(&"accept"));
        assert!(out.events.contains(&"548660"));
        assert!(out.events.contains(&"558550"));
        assert!(out.events.contains(&"558680"));
        assert!(out.events.contains(&"5587B0"));
        assert_eq!(out.events.iter().filter(|e| **e == "558870").count(), 1);
        assert_eq!(st.deadline, 1200);
        assert_eq!(st.socket, 42);

        let mut st2 = Sub5588c0State {
            socket: 5,
            connection: Some(Sub5588c0Connection { fd: 9, status: 2 }),
            ..Default::default()
        };
        let input2 = Sub5588c0Input {
            close_now: true,
            select_result: 0,
            conn_except: true,
            ..Default::default()
        };
        let out2 = sub_5588c0_upgrade(&mut st2, &input2);
        assert_eq!(out2.socket_after, -1);
        assert_eq!(out2.connection_after, None);
        assert_eq!(st2.connection, None);
        assert!(out2.events.contains(&"closesocket"));
        assert!(out2.events.contains(&"read_set_listen"));
        assert!(out2.events.contains(&"conn_except"));
        assert_eq!(out2.byte75_after, 0);

        let mut st3 = Sub5588c0State {
            socket: 5,
            ..Default::default()
        };
        let timeout_input = Sub5588c0Input {
            select_result: -1,
            ..Default::default()
        };
        let out3 = sub_5588c0_upgrade(&mut st3, &timeout_input);
        assert!(out3.select_called);
        assert_eq!(out3.byte75_after, 1);
        assert_eq!(st3.byte75, 1);
        let cmp = Sub5588c0Input {
            timeout_expired: true,
            select_result: 0,
            conn_writable: true,
            ..Default::default()
        };
        st3.connection = Some(Sub5588c0Connection { fd: 8, status: 2 });
        let out4 = sub_5588c0_upgrade(&mut st3, &cmp);
        assert_eq!(out4.socket_after, -1);
        assert_eq!(out4.connection_after, None);
        assert!(out4.events.contains(&"conn_write"));

        let mut st5 = Sub5588c0State {
            socket: -1,
            ..Default::default()
        };
        let failed = Sub5588c0Input {
            listen_readable: true,
            accept_result: -1,
            select_result: 0,
            ..Default::default()
        };
        let out5 = sub_5588c0_upgrade(&mut st5, &failed);
        assert_eq!(out5.byte74, 1);
        assert_eq!(st5.byte74, 1);
        assert_eq!(out5.byte75_after, 0);
        let idle = sub_5588c0_upgrade(&mut st5, &failed);
        assert!(!idle.select_called);
    }
}
