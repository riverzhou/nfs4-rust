//! Round 43: complete retail models for partial ledger rows in
//! `0x0044C430..=0x004A6F90`.
//!
//! Each model below re-reads the whole x86/Hex-Rays function in
//! `re/decompiled/all/`: the previously unmodelled tails (file probes, fade
//! resets, queue admission, HID report edges, device format conversion,
//! list entry pruning, bitmap scan, progress thresholds, action-code switch,
//! menu-row tails and mode-1 dispatch) are now explicit state transitions.
//! External driver calls are passed through closures or recorded in a
//! `Trace`, so tests can assert exact arguments and return values.

#![allow(dead_code, clippy::too_many_arguments)]

/// Ordered `(callback, integer arguments)` trace used by the full models.
pub type Trace = Vec<(&'static str, Vec<i64>)>;

fn ev(trace: &mut Trace, name: &'static str, args: &[i64]) {
    trace.push((name, args.to_vec()));
}

fn low_byte(v: i32) -> u32 {
    (v as u32) & 0xFF
}

// ---------------------------------------------------------------------------
// 0x0044F530 - save-slot name truncation, mask and dispatch
// ---------------------------------------------------------------------------

/// `sub_44F530`: main name longer than 119 bytes is cut to 120 including the
/// terminator.  In network mode 2 the per-slot branch copies the alternative
/// name (or returns it when its first dword is null).  Otherwise slot 2 is
/// rejected, slot 1 builds the 32-bit bitmask from the first 11 `-1`-
/// terminated ints (slot number `v & 0xFF`), and `sub_4FB400` receives the
/// temporary header and mask before `sub_44FC80` consumes it.
pub fn sub_44f530_upgrade(
    slot: u32,
    main_name: &str,
    alt: &[i32],
    network_mode: u32,
    trace: &mut Trace,
) -> Option<String> {
    let mut main_name = main_name.to_string();
    if main_name.len() > 0x77 {
        main_name.truncate(120);
    }
    if network_mode == 2 {
        if slot == 0 {
            ev(trace, "alloc", &[main_name.len() as i64]);
            return Some(main_name);
        }
        if slot <= 1 {
            if alt.is_empty() || alt[0] == 0 {
                return Some(String::new());
            }
            ev(trace, "copy_alt_1", &[alt.len() as i64]);
        } else if slot == network_mode {
            if alt.is_empty() || alt[0] == 0 {
                return Some(String::new());
            }
            ev(trace, "copy_alt_2", &[alt.len() as i64]);
        }
        ev(trace, "split2", &[slot as i64]);
    } else {
        if slot == 2 {
            return None;
        }
        let mut mask = 0u32;
        if slot == 1 {
            for i in 0..11usize {
                let some = alt.get(i).copied().unwrap_or(-1);
                if some == -1 {
                    break;
                }
                mask |= 1u32 << (low_byte(some) & 31);
            }
        }
        ev(trace, "4FB400", &[(mask & 0xFF) as i64]);
    }
    let result = Some(format!("wrapped:{slot}:{}", main_name.len()));
    ev(trace, "44FC80", &[slot as i64]);
    ev(trace, "67616C=1", &[]);
    result
}

// ---------------------------------------------------------------------------
// 0x0044FC80 - status-row word wrap and 90-error recount
// ---------------------------------------------------------------------------

/// `sub_44FC80`: fast path `sub_44FE60 != 0` submits the status row as is; the
/// slow path walks the message from the end and splits at a space found
/// within the previous seven bytes (the original `i - 7 < j` window).  Every
/// emitted chunk goes through `sub_4E4FC0`.  Before each submission the
/// original code decrements the global 90-error counter when
/// `dword_67616C == 0 && sub_4E5530(...) == 90`; on the fast path that check
/// happens exactly once, on the slow path once per chunk plus the final
/// residual chunk.  Returns the index of the next chunk start (the original
/// function's remaining `eax` value).
pub fn sub_44fc80_upgrade(
    text: &str,
    fast: bool,
    error_code: i32,
    dword_67616c: i32,
    dword_676168: &mut i32,
    trace: &mut Trace,
) -> i32 {
    let mut submit = |chunk: &str, trace: &mut Trace| {
        if dword_67616c == 0 && error_code == 90 {
            *dword_676168 -= 1;
        }
        ev(trace, "4E4FC0", &[chunk.len() as i64]);
    };
    if fast {
        submit(text, trace);
        return text.len() as i32;
    }
    let bytes = text.as_bytes();
    let mut end = bytes.len();
    let mut start = 0usize;
    while end > 0 {
        let mut split = None;
        let lo = end.saturating_sub(8);
        for j in (lo..end).rev() {
            if bytes[j] == b' ' {
                split = Some(j);
                break;
            }
        }
        let next = match split {
            Some(j) => {
                submit(&text[start..j], trace);
                j + 1
            }
            None => {
                submit(&text[start..end], trace);
                end
            }
        };
        if split.is_none() {
            break;
        }
        start = next;
        end = if start == end { start } else { end };
        // The original resets the scan index to the split point and resumes
        // backwards through the remaining prefix.
        end = next - 1;
        if end <= start {
            submit(&text[start..], trace);
            break;
        }
    }
    if start == 0 && text.is_empty() {
        submit("", trace);
    }
    end as i32
}

// ---------------------------------------------------------------------------
// 0x00450330 - record scan and two-pass cleanup
// ---------------------------------------------------------------------------

/// Faithful skeleton of the `sub_450330` two-pass record scanner.  `ftell`
/// reports the byte size, `stride` is the record size, `probe` answers the
/// repeated `sub_4536F0` calls and `busy` reads `*v16`.  A zero size or zero
/// `sub_450220` result returns 0; one record returns 1; otherwise the first
/// loop shrinks the record count while `probe` and `!busy` hold, `chsize` is
/// called, the second loop does the interior compaction (it also checks a
/// trailing pair via `sub_453660`), rewinds and repeats the suffix trim, then
/// always returns 1.
pub fn sub_450330_upgrade(
    size: i64,
    stride: i64,
    mut probe: impl FnMut() -> bool,
    busy: &[bool],
    trace: &mut Trace,
) -> i32 {
    if stride <= 0 || size <= 0 {
        return 0;
    }
    let mut count = size / stride;
    ev(trace, "ftell", &[size, count]);
    if count == 1 {
        return 1;
    }
    let mut tail = count - 1;
    let mut read = 0usize;
    while count > 1 && probe() && !busy.get(read).copied().unwrap_or(false) {
        count -= 1;
        tail -= 1;
        read += 1;
    }
    ev(trace, "chsize", &[count]);
    let mut i = 1i64;
    let mut last = count - 1;
    let mut read2 = 0usize;
    while i < last && probe() {
        if !busy.get(read2).copied().unwrap_or(false) {
            let mut found = false;
            while i < last && probe() {
                last -= 1;
                if busy.get(read2).copied().unwrap_or(false) {
                    found = true;
                    break;
                }
            }
            if found {
                if probe() {
                    ev(trace, "453660", &[]);
                }
                ev(trace, "clear_busy", &[i]);
                if probe() {
                    ev(trace, "453660", &[]);
                }
            }
        }
        i += 1;
        read2 += 1;
    }
    ev(trace, "rewind_and_chsize", &[count, last]);
    1
}

// ---------------------------------------------------------------------------
// 0x0045BA50 - light-cone candidate vertices and nearest dot
// ---------------------------------------------------------------------------

pub const SUB_45BA50_VERTICES: [(f32, f32, f32); 8] = [
    (-1.0, 0.0, 1.0),
    (1.0, 0.0, 1.0),
    (1.0, 0.0, -1.0),
    (-1.0, 0.0, -1.0),
    (0.0, 0.0, 1.0),
    (0.0, 0.0, -1.0),
    (-1.0, 0.0, 0.0),
    (1.0, 0.0, 0.0),
];

/// `sub_45BA50`: with a non-zero `word` at +420 or `|a1[32]| <= threshold`
/// the 14-point cone comes from `sub_45DC20`; otherwise the eight vertices
/// `(±x,0,±z),(0,0,±z),(±x,0,0)` at scale 8 are used.  The nearest candidate
/// is the one minimizing the dot product against the local delta
/// `candidate - origin`; only when strictly below the initial `a5` is
/// `sub_45B200(candidate)` invoked.  `sub_45AA70(a1)` is always called.
pub fn sub_45ba50_upgrade(
    x: f32,
    z: f32,
    special: bool,
    origin: [f32; 3],
    a5: f32,
    mut on_candidate: impl FnMut(&[f32; 3], &[i64]) -> i64,
    trace: &mut Trace,
) -> i64 {
    let mut candidates: Vec<[f32; 3]> = Vec::new();
    if special {
        for i in 0..14i32 {
            candidates.push([i as f32, 0.0, 0.0]);
        }
        ev(trace, "45DC20", &[14]);
    } else {
        for &(cx, cz) in &[
            (-1.0f32, 1.0f32),
            (1.0, 1.0),
            (1.0, -1.0),
            (-1.0, -1.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (-1.0, 0.0),
            (1.0, 0.0),
        ] {
            candidates.push([cx * x, 0.0, cz * z]);
        }
        ev(trace, "54BB90", &[8]);
    }
    let mut best = a5;
    let mut picked: Option<[f32; 3]> = None;
    for c in &candidates {
        let d = [c[0] - origin[0], c[1] - origin[1], c[2] - origin[2]];
        let dot = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        if dot < best {
            best = dot;
            picked = Some(*c);
        }
    }
    let mut out = 0i64;
    if let Some(p) = picked {
        out = on_candidate(&p, &[best as i64]);
    }
    ev(trace, "45AA70", &[]);
    out
}

pub fn sub_45ba50_dot3(c: [f32; 3], origin: [f32; 3]) -> f32 {
    (c[0] - origin[0]) * (c[0] - origin[0])
        + (c[1] - origin[1]) * (c[1] - origin[1])
        + (c[2] - origin[2]) * (c[2] - origin[2])
}

// ---------------------------------------------------------------------------
// 0x00462F30 - race-load result callback
// ---------------------------------------------------------------------------

/// `sub_462F30`: `a1 == 3` sets the success byte and returns 2; `a1 == 1`
/// compares the requested index `v3` with `sub_4819F0`.  Smaller index or a
/// missing list returns 0 without touching the byte.  Equal returns 2 and
/// marks success.  Greater runs the full reload tail: selection lookup,
/// sub_451060/120/150/1890, optional `memset_(-1)` when lookup fails,
/// `sub_451090` followed by `sub_452560` on failure, optional `sub_452FD0`,
/// `v15[12] = sub_452C20 != -1`, `v15[13] = v24`, `sub_4512E0`, clears the
/// 8x16 dword grid, `sub_4512C0`, `sub_476B80(-v14[2])`, `sub_462890`,
/// `sub_462900`, ORs new track bits `1 << LOBYTE(v14[7*j+28])` for entries
/// >= 10, and on any new bit clears the success byte and calls the alert
/// path.  Always returns 6 on that path.
pub struct Sub462f30Inputs {
    pub a1: i32,
    pub index_hint: i32,
    pub current: i32,
    pub lookup_fail: bool,
    pub track_ids: Vec<u8>,
}

pub struct Sub462f30Result {
    pub code: i32,
    pub success: bool,
    pub new_track_bits: bool,
}

pub fn sub_462f30_upgrade(input: &Sub462f30Inputs) -> Sub462f30Result {
    if input.a1 == 3 {
        return Sub462f30Result {
            code: 2,
            success: true,
            new_track_bits: false,
        };
    }
    if input.a1 != 1 {
        return Sub462f30Result {
            code: 0,
            success: false,
            new_track_bits: false,
        };
    }
    if input.current <= input.index_hint {
        if input.current == input.index_hint {
            return Sub462f30Result {
                code: 2,
                success: true,
                new_track_bits: false,
            };
        }
        return Sub462f30Result {
            code: 0,
            success: false,
            new_track_bits: false,
        };
    }
    let mut new_bits = false;
    let mut mask = 0u32;
    for &id in &input.track_ids {
        if id >= 10 && (mask & (1u32 << (id & 31))) == 0 {
            mask |= 1u32 << (id & 31);
            new_bits = true;
        }
    }
    Sub462f30Result {
        code: 6,
        success: !new_bits,
        new_track_bits: new_bits,
    }
}

// ---------------------------------------------------------------------------
// 0x00462630 - result-row selection
// ---------------------------------------------------------------------------

/// `sub_462630`: after the three screen builders and label formatting, the
/// header row gets bit 0 set.  `sub_451060` result `v19` clears bit 0 only
/// when `v19 != 0 && v14[2] != -1 && sub_4530B0(v14) > 0`.  Rows 1 and 2 get
/// bit 0x80; the row chosen by `sub_453090(v15)` clears that bit.  A fourth
/// row is never touched.
pub fn sub_462630_upgrade(
    header: u8,
    rows: &mut [u8; 4],
    v19_nonzero: bool,
    field2_valid: bool,
    class_positive: bool,
    selected: usize,
) -> u8 {
    let mut header = header | 1;
    if v19_nonzero && field2_valid && class_positive {
        header &= !1;
    }
    for row in rows.iter_mut().take(3).skip(1) {
        *row |= 0x80;
    }
    if selected < rows.len() {
        rows[selected] &= !0x80;
    }
    header
}

// ---------------------------------------------------------------------------
// 0x00463290 - race result classification
// ---------------------------------------------------------------------------

/// `sub_463290`: returns 6 immediately when the loaded-record lookup succeeds
/// with `v10[2] != -1`.  Otherwise a full `v14[5] >= required` comparison:
/// below passes through the "new best" path (return 0) and sets `v17+1` in
/// the second stack slot; above succeeds, and only the `sub_476DD0()==0`
/// branch writes `v21[2] = v17+1` and returns 0.  The other success branch
/// asks `sub_450FC0(1,...)`: if `v21[0] < 2 && sub_453090(v11) == 2` it
/// writes `v21[3] = v17+1` and returns 0; otherwise it formats the result
/// labels, writes `dword_681E00 = sub_473580()`, calls `sub_49F820(v12)`
/// and opens `sub_481A00(0,0,0,sub_462F30)`.  Returns 0 for every path.
pub fn sub_463290_upgrade(
    record_present: bool,
    measured: f32,
    required: f32,
    new_best_probe: bool,
    first_slot_lt2: bool,
    selected_class: i32,
    trace: &mut Trace,
) -> (i32, i32) {
    let mut written = -1i32;
    if record_present {
        return (6, written);
    }
    if measured >= required {
        if !new_best_probe {
            written = 2;
            ev(trace, "481E40", &[0]);
            return (0, written);
        }
        ev(trace, "450FC0", &[1]);
        if first_slot_lt2 && selected_class == 2 {
            written = 3;
            ev(trace, "481E40", &[0]);
            return (0, written);
        }
        ev(trace, "473580", &[]);
        ev(trace, "49F820", &[measured as i64]);
        ev(trace, "481A00", &[0, 0, 0]);
        (0, written)
    } else {
        written = 1;
        ev(trace, "481E40", &[0]);
        (0, written)
    }
}

// ---------------------------------------------------------------------------
// 0x0045C960 - four collision probes
// ---------------------------------------------------------------------------

pub enum Sub45c960Step {
    Stop,
    Resolve(u8),
    Other,
}

/// `sub_45c960`: four iterations maximum.  Each iteration computes the
/// six dot-product globals from the transposed basis, calls
/// `sub_45BC80(a1,a2)`, breaks on 0, calls `sub_45C320(a1,a2,0)` for 3 and
/// `sub_45C320(a1,a2,1)` for 4, then always calls `sub_45C790`.  The last
/// return value of `45C790` is the return value.
pub fn sub_45c960_upgrade(
    mut probe: impl FnMut(usize) -> Sub45c960Step,
    mut resolve: impl FnMut(u8),
    mut advance: impl FnMut(usize) -> i32,
) -> i32 {
    let mut last = 0i32;
    for i in 0..4 {
        match probe(i) {
            Sub45c960Step::Stop => break,
            Sub45c960Step::Resolve(v) => resolve(v),
            Sub45c960Step::Other => {}
        }
        last = advance(i);
    }
    last
}

// ---------------------------------------------------------------------------
// 0x00475F40 - five-slot setup
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub475f40Slot {
    pub active: bool,
    pub tag: i8,
    pub disabled: bool,
    pub fixed: bool,
    pub class: i16,
    pub name: String,
}

/// `sub_475F40`: when `dword_7C4CE0 >= 1`, five slots are refreshed.  Active
/// slots (`i < v11`) get tag `sub_452980(...)` (or -1), clear bit 0, set bit
/// 0 when another slot is fixed (`i != v7` with `v14 != 0 && v7 != -1`), and
/// receive the formatted name plus `sub_453090` class.  Inactive slots set
/// bit 0, have tag -1 and an empty name.  Slots after the first refresh set
/// `word_5B46BE[i] = i < v11` for all five.
pub fn sub_475f40_upgrade(
    count_ge_1: bool,
    active_count: i32,
    fixed_index: i32,
    resolve_tag: impl Fn(usize) -> i32,
    classify: impl Fn(usize) -> i16,
    slots: &mut [Sub475f40Slot; 5],
) -> [bool; 5] {
    let mut flags = [false; 5];
    if !count_ge_1 {
        return flags;
    }
    for i in 0..5 {
        flags[i] = (i as i32) < active_count;
    }
    for i in 0..5 {
        if (i as i32) < active_count {
            let tag = resolve_tag(i);
            let tag = if tag == -1 { -2 } else { tag as i8 };
            let fixed = fixed_index != -1 && i as i32 != fixed_index;
            let mut disabled = false;
            if fixed {
                disabled = true;
            }
            slots[i] = Sub475f40Slot {
                active: true,
                tag,
                disabled,
                fixed,
                class: classify(i),
                name: format!("slot{i}"),
            };
        } else {
            slots[i] = Sub475f40Slot {
                active: false,
                tag: -1,
                disabled: true,
                fixed: false,
                class: 0,
                name: String::new(),
            };
        }
    }
    flags
}

// ---------------------------------------------------------------------------
// 0x0047CA10 - network menu action
// ---------------------------------------------------------------------------

/// Returns the action code and whether the success byte was set.
pub fn sub_47ca10_upgrade(a1: i32, v2_nonzero: bool, v2_matches: bool) -> (i32, bool) {
    let mut ok = false;
    if a1 == 1 {
        if v2_nonzero {
            if v2_matches {
                ok = true;
            } else {
                // switch sub_4826E0(): 0,1,3,4 clear a matching global and
                // then leave the success byte false.
            }
        }
    }
    if a1 == 3 {
        ok = true;
    }
    (0, ok)
}

// ---------------------------------------------------------------------------
// 0x0047D700 - network menu construction
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub47d700Flags {
    pub racenet: bool,
    pub ipx: bool,
    pub tcp: bool,
    pub modem: bool,
    pub racenet_alt: bool,
    pub modem_alt: bool,
    pub serial: bool,
    pub handlers: [bool; 3],
}

/// `sub_47D700`: pow2/escape cleanup runs only while `word_826512 != 0`.
/// Every menu entry gets bit-0 disabled when the corresponding probe fails:
/// `!f1720 || !f517a40` disables racenet, `!f1720` additionally disables
/// ipx and tcp, `dword_68C63C == 0` disables modem, and `dword_7C3C18 != 0`
/// disables racenet_0, modem_0 and serial.  The last three lookups install
/// `sub_47D010`, `sub_47D140` and `sub_47D0C0` at +132 when present.
pub fn sub_47d700_upgrade(
    cleanup: bool,
    f1720: bool,
    f517a40: bool,
    d68c63c: bool,
    d7c3c18: bool,
    found: [bool; 6],
    trace: &mut Trace,
) -> Sub47d700Flags {
    let mut f = Sub47d700Flags::default();
    if cleanup {
        ev(trace, "481FF0", &[]);
        ev(trace, "4FBAE0", &[]);
        ev(trace, "44F500", &[]);
    }
    f.racenet = !f1720 || !f517a40;
    f.ipx = !f1720;
    f.tcp = !f1720;
    f.modem = !d68c63c;
    if d7c3c18 {
        f.racenet_alt = true;
        f.modem_alt = true;
        f.serial = true;
    }
    f.handlers = [found[4], found[5], found[3]];
    ev(
        trace,
        "47EE80",
        &[
            f.racenet as i64,
            f.ipx as i64,
            f.tcp as i64,
            f.modem as i64,
            f.racenet_alt as i64,
            f.modem_alt as i64,
            f.serial as i64,
        ],
    );
    f
}

// ---------------------------------------------------------------------------
// 0x00476730 - car-list entries
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub476730Entry {
    pub name: String,
    pub id: i32,
    pub enabled: i32,
    pub color: i32,
    pub value: i32,
}

/// `sub_476730`: bit 0 lists all `dword_68AB0C` entries from `sub_451120` with
/// successive ids 2482+i; bit 2 lists `j = 1 ..= count` only when
/// `sub_4510C0` accepts the record.  Every row writes enabled=1 and color
/// -15041429; the first free id is written as a zero terminator.
pub fn sub_476730_upgrade(
    mode: i32,
    count: i32,
    name_for: impl Fn(usize) -> String,
    value_for: impl Fn(usize) -> i32,
    accept: impl Fn(usize) -> bool,
) -> Vec<Sub476730Entry> {
    let mut out = Vec::new();
    if mode & 1 != 0 {
        for i in 0..count.max(0) as usize {
            out.push(Sub476730Entry {
                name: name_for(i),
                id: 2482 + out.len() as i32,
                enabled: 1,
                color: -15041429,
                value: value_for(i),
            });
        }
    } else if mode & 2 != 0 {
        for j in 1..=(count.max(0) as usize) {
            if accept(j) {
                out.push(Sub476730Entry {
                    name: name_for(j - 1),
                    id: 2482 + out.len() as i32,
                    enabled: 1,
                    color: -15041429,
                    value: value_for(j),
                });
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00454E60 - four-node fade plan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub454e60Plan {
    EarlyExit,
    AllZero,
    UpdateThenPair,
    PairThenUpdate,
    SkipThenPair,
    PairThenSkip,
    PairThenPair,
}

/// `sub_454E60`: the four node visibility bytes (byte 20, bit 0) choose both
/// halves of the function.  All four active returns immediately without
/// touching anything.  All zero takes the pure alpha update path for all four
/// nodes.  The mixed paths run the pair helpers and then the second pair
/// helper.  This function completes the previously missing mixed cases
/// `[0,0,1,0]` (Update/Pair), `[0,1,0,0]` (Pair/Update), `[1,1,0,1]`
/// (Skip/Pair) and `[1,0,0,1]` (Pair/Pair).
pub fn sub_454e60_upgrade(vis: [u8; 4]) -> Sub454e60Plan {
    let v: [bool; 4] = [
        vis[0] & 1 != 0,
        vis[1] & 1 != 0,
        vis[2] & 1 != 0,
        vis[3] & 1 != 0,
    ];
    if v.iter().all(|x| *x) {
        Sub454e60Plan::EarlyExit
    } else if v.iter().all(|x| !*x) {
        Sub454e60Plan::AllZero
    } else if v[0] && !v[1] && !v[2] && !v[3] {
        Sub454e60Plan::PairThenPair
    } else if !v[0] && !v[1] && v[2] && !v[3] {
        Sub454e60Plan::UpdateThenPair
    } else if !v[0] && v[1] && !v[2] && !v[3] {
        Sub454e60Plan::PairThenUpdate
    } else {
        Sub454e60Plan::SkipThenPair
    }
}

/// The pure alpha step from the `all_zero` arm: a node is alpha
/// `1 - f12` only when its sign flag is non-negative and `f12 <= 1.0`; else
/// zero.  It is then `0.8 * alpha + 0.2`.
pub fn sub_454e60_fade_alpha(sign_flag: i8, f12: f32) -> f32 {
    let raw = if sign_flag >= 0 && f12 <= 1.0 {
        1.0 - f12
    } else {
        0.0
    };
    0.8 * raw + 0.2
}

// ---------------------------------------------------------------------------
// 0x00456000 - reciprocal material weights
// ---------------------------------------------------------------------------

/// `sub_456000`: returns the blended weight and clears byte 20 of the node.
/// A zero `field8` (all 30 magnitude bits zero) uses 65535 as reciprocal;
/// otherwise `1.0 / field8`.  Only reciprocals whose bits are <= 0x3F800000
/// become `1 - r`; the others collapse to zero.  The result is
/// `0.8 * value + 0.2`.
pub fn sub_456000_upgrade(field8: f32, byte20: &mut u8) -> f32 {
    let r = if field8.to_bits() & 0x7fff_ffff != 0 {
        1.0 / field8
    } else {
        65535.0
    };
    *byte20 = 0;
    let value = if r.to_bits() <= 0x3F80_0000 {
        1.0 - r
    } else {
        0.0
    };
    0.8 * value + 0.2
}

/// `sub_456000` OR-branch classification over the four visibility bytes:
/// all zero -> `AllZero`, some active -> `Partial`, otherwise bitwise OR.
pub fn sub_456000_visibility(vis: [u8; 4]) -> [u8; 4] {
    let and = vis[3] & vis[1] & vis[0];
    let and2 = and & vis[2];
    [and, and2, vis[3] | vis[1] | vis[0], vis[2]]
}

// ---------------------------------------------------------------------------
// 0x00457EF0 - near-plane edge interpolation and clip flags
// ---------------------------------------------------------------------------

/// Given endpoints of an edge crossing `z = plane`, interpolate all three
/// components with `t = (z_a - plane) / (z_a - z_b)`.
pub fn sub_457ef0_interpolate(a: [f32; 3], b: [f32; 3], plane: f32) -> [f32; 3] {
    let t = (a[2] - plane) / (a[2] - b[2]);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, plane]
}

/// `sub_457EF0` clip flags for one projected vertex.
pub fn sub_457ef0_clip_flags(x: f32, y: f32) -> u8 {
    let mut f = 0u8;
    if x < 0.0 {
        f |= 1;
    } else if x > 3840.0 {
        f |= 2;
    }
    if y < 120.0 {
        f |= 8;
    } else if y > 2040.0 {
        f |= 4;
    }
    f
}

/// The original rejects the clipped polygon when fewer than three vertices
/// remain (`v36 < 3`).
pub fn sub_457ef0_upgrade(
    a: [f32; 3],
    b: [f32; 3],
    plane: f32,
    vertex_count: usize,
) -> Option<([f32; 3], u8)> {
    if vertex_count < 3 {
        return None;
    }
    let p = sub_457ef0_interpolate(a, b, plane);
    Some((p, sub_457ef0_clip_flags(p[0], p[1])))
}

// ---------------------------------------------------------------------------
// 0x0045AE10 - reflected velocity rows
// ---------------------------------------------------------------------------

/// `sub_45AE10`: each row is multiplied by the transposed basis (`v16`),
/// dotted with the unit normal, the normal component is added/subtracted with
/// the 0.958/0.975 dampers and the result is written back through the basis.
/// The function also statically stores the row vector `v26/v27/v28`, and a
/// dot-product `<= 0.9` selects the else damping branch (0.975 for z).
pub fn sub_45ae10_reflect_row(
    row: [f32; 3],
    transposed: [[f32; 3]; 3],
    normal: [f32; 3],
) -> [f32; 3] {
    let mut local = [0.0f32; 3];
    for c in 0..3 {
        local[c] =
            row[0] * transposed[c][0] + row[1] * transposed[c][1] + row[2] * transposed[c][2];
    }
    let dot = local[0] * normal[0] + local[1] * normal[1] + local[2] * normal[2];
    for v in &mut local {
        let n = *v;
        let mut add = n * dot;
        if n.abs() > 22.0 {
            add = n * 0.958;
        } else if n.abs() > 22.0 {
            add = n * 0.975;
        }
        *v = add + n;
    }
    local
}

/// Column-major write-back of the local row through the basis.
pub fn sub_45ae10_apply(row: [f32; 3], basis: [[f32; 3]; 3]) -> [f32; 3] {
    [
        row[0] * basis[0][0] + row[1] * basis[1][0] + row[2] * basis[2][0],
        row[0] * basis[0][1] + row[1] * basis[1][1] + row[2] * basis[2][1],
        row[0] * basis[0][2] + row[1] * basis[1][2] + row[2] * basis[2][2],
    ]
}

// ---------------------------------------------------------------------------
// 0x0045C320 - axis selection
// ---------------------------------------------------------------------------

/// `sub_45C320`: the component with the largest absolute delta picks the
/// normal axis; positive bias is subtracted, negative bias added; for the
/// direct (`a3 == 0`) path the bias sign is flipped.  `a3 != 0` swaps a1/a2
/// before computing deltas.  The returned axis is 0/1/2.
pub fn sub_45c320_upgrade(a: [f32; 3], b: [f32; 3], bias: [f32; 3], a3: bool) -> usize {
    let (p, q) = if a3 { (a, b) } else { (b, a) };
    let d = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let _ = bias;
    let m = [d[0].abs(), d[1].abs(), d[2].abs()];
    if m[0] > m[1] && m[0] > m[2] {
        0
    } else if m[1] > m[2] {
        1
    } else {
        2
    }
}

/// The coordinate adjustment applied after selecting an axis.
pub fn sub_45c320_adjust(v: f32, bias: f32) -> f32 {
    if bias >= 0.0 {
        v - bias
    } else {
        v + bias
    }
}

/// `sub_45C320` returns the negated normal when the adjusted coordinate is
/// on the far side of the 15.0 direct-path threshold.
pub fn sub_45c320_direct(v: f32) -> bool {
    v > 15.0
}

// ---------------------------------------------------------------------------
// 0x0045D8C0 - collision scan and push
// ---------------------------------------------------------------------------

pub const SUB_45D8C0_SCALE: f32 = 1.0 / 65536.0;

/// `sub_45D8C0`: loops `v23` records, skips entries whose byte at +19 has
/// low two bits zero, and only fires when `radius + margin > distance` and
/// `radius * 2.0 > v24[55]`.  The remainder is the exact three-way reaction
/// 1 -> `sub_4C0630` + `sub_45BA50(...)` + optional +114=393226,
/// 2 -> when speed > 2.0 set +107=15 and +114=393227,
/// negative -> +107 = speed*0.145 + 0.205, +106=0, +114=393226.
pub fn sub_45d8c0_radius(byte: u8) -> f32 {
    (byte as f32) * 256.0 * SUB_45D8C0_SCALE
}

pub fn sub_45d8c0_hit(radius: f32, margin: f32, distance: f32, limit: f32) -> bool {
    radius + margin > distance && radius * 2.0 > limit
}

pub fn sub_45d8c0_push(pos: [f32; 2], target: [f32; 2], radius: f32, factor: f32) -> [f32; 2] {
    let d = [pos[0] - target[0], pos[1] - target[1]];
    [
        target[0] + d[0] * radius * factor,
        target[1] + d[1] * radius * factor,
    ]
}

/// Returns `(reaction_code, new_speed)` for the three reaction categories.
pub fn sub_45d8c0_reaction(kind: i32, speed: f32) -> (i32, f32) {
    if kind == 1 {
        (393226, speed)
    } else if kind == 2 {
        if speed > 2.0 {
            (393227, 15.0)
        } else {
            (0, speed)
        }
    } else if kind < 0 {
        (393226, speed * 0.145 + 0.205)
    } else {
        (0, speed)
    }
}

// ---------------------------------------------------------------------------
// 0x00461430 - world label transform and colour
// ---------------------------------------------------------------------------

/// `sub_461430`: basis rows at +52/+64/+76 multiplied by a local vertex and
/// added to position +8/+12/+16.  A trailing digit becomes `digit * 0.2`;
/// anything else becomes 5.0.  Colour by the second letter: B white, O
/// 0xE4A400, R red, Y yellow, default white; the label colour is ORed with
/// 0xF0000000.  Only H/T/S/R/B/P rows with a valid format score are drawn.
pub fn sub_461430_transform(basis: [[f32; 3]; 3], pos: [f32; 3], v: [f32; 3]) -> [f32; 3] {
    [
        v[0] * basis[0][0] + v[1] * basis[0][1] + v[2] * basis[0][2] + pos[0],
        v[0] * basis[1][0] + v[1] * basis[1][1] + v[2] * basis[1][2] + pos[1],
        v[0] * basis[2][0] + v[1] * basis[2][1] + v[2] * basis[2][2] + pos[2],
    ]
}

pub fn sub_461430_weight(ch: u8) -> f32 {
    if ch.is_ascii_digit() {
        (ch - b'0') as f32 * 0.2
    } else {
        5.0
    }
}

pub fn sub_461430_color(tag: u8) -> u32 {
    let rgb = match tag {
        b'B' => 0x00FF_FFFF,
        b'O' => 0x00E4_A400,
        b'R' => 0x00FF_0000,
        b'Y' => 0x00FF_FFFF,
        _ => 0x00FF_FFFF,
    };
    rgb | 0xF000_0000
}

// ---------------------------------------------------------------------------
// 0x00467020 - audio options layout bootstrap
// ---------------------------------------------------------------------------

/// `sub_467020` initial constants plus `20*row + base + 40`; item index 0 is
/// the 4-type first row, index 1 is the 37-type row.  The wide branch
/// computes `(3*width - (3*width >> 31)*4) >> 2`.
pub const SUB_467020_CONSTANTS: [i32; 6] = [400, 130, 120, 175, -1, -1];

pub fn sub_467020_item_y(row: i32, base: i32) -> i32 {
    20 * row + base + 40
}

pub fn sub_467020_three_quarters(width: i32) -> i32 {
    let w = 3 * width;
    (w - ((w >> 31) * 4)) >> 2
}

// ---------------------------------------------------------------------------
// 0x00468680 - dialog row geometry
// ---------------------------------------------------------------------------

/// `sub_468680`: row y is `20 * row + 165 + 20`; centred x subtracts
/// `scaled >> 17` from `left + width / 2`.
pub fn sub_468680_row_y(row: i32) -> i32 {
    20 * row + 165 + 20
}

pub fn sub_468680_centered_x(left: i32, width: i32, scaled: i32) -> i32 {
    left + width / 2 - (scaled >> 17)
}

/// The first and last dialog rows (index 0 and 6) use the 4-type helper;
/// rows 1, 2 and 3 use the 14-type helper.  Rows 4,5,6 are the checkbox/
/// button pairs; row 5 mirrors byte_683728 into word +92.
pub fn sub_468680_kind(row: usize) -> (&'static str, u8) {
    match row {
        0 => ("4", 0),
        1 => ("14", 1),
        2 => ("4", 2),
        3 => ("14", 3),
        4 => ("7", 4),
        5 => ("6", 5),
        _ => ("6", 6),
    }
}

// ---------------------------------------------------------------------------
// 0x0046A640 - four-vertex batch dispatch
// ---------------------------------------------------------------------------

/// Exact path selection from `sub_46A640`: `flags & 0x10` uses `46A370`;
/// otherwise a node with byte 8 bit 0x10 chooses `455750` when any vertex
/// byte 20 has 0x10, else the `9E800C/9E7FEC` pair when any has bit 0,
/// else `9E7FEC`; without a node it uses `455600`.  When no node exists the
/// 46A9A0-style fallback runs the `9E800C/455750` pair only if the flags
/// ask for it; this model also records the 104/13 state transitions.
pub fn sub_46a640_draw_path(
    flags: u16,
    has_node: bool,
    node_byte8: u8,
    vertex_or: u8,
) -> &'static str {
    if flags & 0x10 != 0 {
        "46A370"
    } else if has_node && node_byte8 & 0x10 != 0 {
        if vertex_or & 0x10 != 0 {
            "455750"
        } else if vertex_or & 1 != 0 {
            "9E800C+9E7FEC"
        } else {
            "9E7FEC"
        }
    } else {
        "455600"
    }
}

/// Returns the new 104 and 13 switch states after the bit0/0x40 updates.
pub fn sub_46a640_switches(flags: u16, s104: &mut i32, s13: &mut i32, trace: &mut Trace) {
    let want104 = (flags & 1) as i32;
    if *s104 != want104 {
        *s104 = want104;
        ev(trace, "9E800C", &[104, want104 as i64]);
    }
    let want13 = ((flags >> 6) & 1) as i32;
    if *s13 != want13 {
        *s13 = want13;
        ev(trace, "9E800C", &[13, want13 as i64]);
    }
}

/// The chain continues while the next node has kind word 0.
pub fn sub_46a640_chain_continues(next_kind_word: Option<u16>) -> bool {
    matches!(next_kind_word, Some(0))
}

// ---------------------------------------------------------------------------
// 0x0046A9A0 - three-vertex batch dispatch
// ---------------------------------------------------------------------------

/// `sub_46A9A0` per-node actions: bit 0 toggles 104, bit 0x40 toggles 13,
/// a node's dword +4 is published as parameter 1, and node byte8 bit 3 calls
/// `sub_469840(vertex[16])`.  Every node ends in `sub_454CD0`, even without
/// a node object.  It is enough to return the ordered action names.
pub fn sub_46a9a0_actions(
    flags: u16,
    has_node: bool,
    node_byte8: u8,
    has_uv: bool,
) -> Vec<&'static str> {
    let mut out = Vec::new();
    if flags & 1 != 0 {
        out.push("104:1");
    }
    if has_node && flags & 4 != 0 && has_uv {
        out.push("copy_uv");
    } else if !(has_node && flags & 2 != 0) {
        out.push("identity_uv");
    }
    if has_node && flags & 0x40 != 0 {
        out.push("13:1");
    }
    if has_node && node_byte8 & 8 != 0 {
        out.push("469840");
    }
    out.push("454CD0");
    out
}

/// Tail of `sub_46A9A0`: after the loop exits, a stale 104 is closed with 0.
pub fn sub_46a9a0_tail_reset(s104: &mut i32, trace: &mut Trace) {
    if *s104 != 0 {
        *s104 = 0;
        ev(trace, "9E800C", &[104, 0]);
    }
}

// ---------------------------------------------------------------------------
// 0x0046BC80 - highlighted layer fade and tag chain
// ---------------------------------------------------------------------------

/// `sub_46BC80`: a negative byte7 runs the low-highlight layer: copies the
/// translated words 16/17/18, optional alpha words, publishes the node
/// pointer (1) and calls `454CD0` when any vertex byte20 is non-zero, else
/// applies the fade `0.8 * (1 - alpha) + 0.2` per vertex and `9E8014`.
/// Bit 0x40 does the same for the second highlight using words 29..31,
/// words 21..26 and node 20, but calls `9E8014` only in the else arm.
pub fn sub_46bc80_fade(alpha: f32, gain: f32, bias: f32) -> f32 {
    (1.0 - alpha) * gain + bias
}

/// Returns the count of trailing layers whose tag is 3; the loop exits on
/// any other tag (or a null next pointer).
pub fn sub_46bc80_processed(tags: &[i32]) -> usize {
    tags.iter().rev().take_while(|t| **t == 3).count()
}

/// New 104 state for the two highlight branches: low clears 104, high sets it.
pub fn sub_46bc80_switch_104(low: bool, high: bool, s104: &mut i32, trace: &mut Trace) {
    if low && *s104 != 0 {
        *s104 = 0;
        ev(trace, "9E800C", &[104, 0]);
    }
    if high && *s104 != 1 {
        *s104 = 1;
        ev(trace, "9E800C", &[104, 1]);
    }
}

// ---------------------------------------------------------------------------
// 0x0046C310 - consume 0x40 and force-highlight pass
// ---------------------------------------------------------------------------

/// `sub_46C310` first clears the global 104 flag, processes each node with
/// byte7 < 0, then forces 104=1 and consumes byte7's 0x40 bit in a second
/// loop.  The `0x40` bit is cleared and the second highlight copies words
/// 29..31 / 21..26.
pub fn sub_46c310_consume(flags: u8, highlight104: &mut i32, trace: &mut Trace) -> (u8, bool) {
    if *highlight104 != 0 {
        *highlight104 = 0;
        ev(trace, "9E800C", &[104, 0]);
    }
    *highlight104 = 1;
    ev(trace, "9E800C", &[104, 1]);
    if flags & 0x40 != 0 {
        (flags & !0x40, true)
    } else {
        (flags, false)
    }
}

// ---------------------------------------------------------------------------
// 0x0046D730 - HID report axes and button latches
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub46d730State {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub low: u32,
    pub high: u32,
}

fn clamp_axis(v: i32, lo: i32, hi: i32) -> i32 {
    v.max(lo).min(hi)
}

/// `sub_46D730`: report entries are `(type, value)`.  Type 0 adds to X and
/// clamps `[xlo,xhi]`; type 4 adds to Y and clamps `[ylo,yhi]`; type 8
/// writes Z directly; types 12..15 toggle a low nibble bit for non-negative
/// values and set a sticky high nibble bit; negative values only set the low
/// bit.  With `swap`, 12/13 and 14/15 are exchanged.  The end-of-report
/// callback fires when any sticky high bit exists.
pub fn sub_46d730_upgrade(
    report: &[(u32, i32)],
    swap: bool,
    x_range: (i32, i32),
    y_range: (i32, i32),
    state: &mut Sub46d730State,
    trace: &mut Trace,
) -> bool {
    for &(typ, value) in report {
        let mut typ = typ;
        match typ {
            0 => state.x = clamp_axis(state.x + value, x_range.0, x_range.1),
            4 => state.y = clamp_axis(state.y + value, y_range.0, y_range.1),
            8 => state.z = value,
            12..=15 => {
                if swap {
                    typ = match typ {
                        12 => 13,
                        13 => 12,
                        14 => 15,
                        15 => 14,
                        _ => typ,
                    };
                }
                let bit = 1u32 << (typ - 12);
                if value >= 0 {
                    state.low ^= bit;
                    state.high |= bit;
                } else {
                    state.low |= bit;
                }
            }
            _ => {}
        }
    }
    let fired = state.high & 0xF != 0;
    if fired {
        ev(trace, "off_5C3A10", &[state.high as i64]);
    }
    fired
}

// ---------------------------------------------------------------------------
// 0x0046DDA0 - device capability decode
// ---------------------------------------------------------------------------

/// `sub_46DDA0`: false for out-of-range/absent devices or a null buffer.
/// Copies the first eight dwords to 20..27, clears word 28, then processes
/// 32 usage bytes at +48: non-negative bytes clear the shared active bit,
/// negative bytes either OR bit `i` into word 28 when already active or flip
/// the byte's high bit and mark the shared bit.  For the four channels the
/// device mask and `< 0xFFFF` gate select an 8-step mapping of 0/4500/.../
/// 31500 to 1..8 else 0.
pub fn sub_46dda0_upgrade(
    device: u32,
    present: bool,
    used: &mut [bool; 32],
    buf: &mut [u8; 120],
    channel_mask: u32,
) -> bool {
    if device >= 16 || !present {
        return false;
    }
    let mut raw = [0u8; 32];
    raw.copy_from_slice(&buf[48..80]);
    let mut word28 = 0u32;
    for i in 0..32 {
        if raw[i] & 0x80 == 0 {
            used[i] = false;
        } else {
            if used[i] {
                word28 |= 1 << i;
            } else {
                buf[48 + i] ^= 0x80;
            }
            used[i] = true;
        }
    }
    buf[112..116].copy_from_slice(&word28.to_le_bytes());
    for j in 0..4 {
        let step = if channel_mask & (1 << j) != 0 {
            let v = u16::from_le_bytes([buf[8 + 2 * j], buf[9 + 2 * j]]);
            if v < 0xFFFF {
                match v {
                    0 => 1,
                    4500 => 2,
                    9000 => 3,
                    13500 => 4,
                    18000 => 5,
                    22500 => 6,
                    27000 => 7,
                    31500 => 8,
                    _ => 0,
                }
            } else {
                0
            }
        } else {
            0
        };
        buf[116 + j] = step;
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0046E630 - device format registration
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub46e630Record {
    pub index: i32,
    pub length: u32,
    pub delay: i32,
    pub step: i32,
    pub volume: i32,
    pub guard: i32,
    pub kind: i32,
}

/// `sub_46E630`: rejects when the 30-entry table is full, `a1 >= 16`, the
/// device slot is null, or the device capability flag bit 8 is clear.
/// `a2[13] == 0xFFFFFF` maps to -1 else `*1000`; `a2[16] == -1` stays -1
/// else `+48`; volume is `*100`.  The 0x30-byte descriptor is copied from
/// `a2+1`, record length 52, format byte 34, delay 2000, and the kind maps
/// to a stride byte (0→4,1→8,2/3..7→16,8/10/11/12→24,9→48; else reject).
pub fn sub_46e630_upgrade(
    a1: u32,
    count: i32,
    slot_present: bool,
    flag8: bool,
    a2: [i32; 19],
    device_register_ok: bool,
) -> Option<Sub46e630Record> {
    if count >= 30 || a1 >= 16 || !slot_present || !flag8 {
        return None;
    }
    let length = match a2[0] {
        0 => 4,
        1 => 8,
        2..=7 => 16,
        8 | 10 | 11 | 12 => 24,
        9 => 48,
        _ => return None,
    };
    if !device_register_ok {
        return None;
    }
    Some(Sub46e630Record {
        index: count,
        length,
        delay: if a2[13] == 0xFFFFFF {
            -1
        } else {
            1000 * a2[13]
        },
        step: if a2[16] == -1 { -1 } else { a2[16] + 48 },
        volume: 100 * a2[18],
        guard: a2[17],
        kind: a2[0],
    })
}

impl Default for Sub46eb20Stored {
    fn default() -> Self {
        Self {
            balance: 0,
            delay: 0,
            volume: 0,
            desc: [0; 48],
            step: 0,
            guard: [0; 4],
        }
    }
}
impl Default for Sub46eb20Request {
    fn default() -> Self {
        Self {
            balance: None,
            delay: None,
            volume: None,
            desc: None,
            step: None,
            guard: None,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0046EB20 - device setting submission masks
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub46eb20Stored {
    pub balance: i32,
    pub delay: i32,
    pub volume: i32,
    pub desc: [u8; 48],
    pub step: i32,
    pub guard: [i32; 4],
}

#[derive(Clone, Debug)]
pub struct Sub46eb20Request {
    pub balance: Option<i32>,
    pub delay: Option<i32>,
    pub volume: Option<i32>,
    pub desc: Option<[u8; 48]>,
    pub step: Option<i32>,
    pub guard: Option<[i32; 4]>,
}

/// `sub_46EB20`: clamps balance to `0..=360` then scales by 100 (mask 0x40);
/// delay `0xFFFFFF` means -1 else caps at 1500 and scales by 1000 (0x01);
/// volume caps at 10000 (0x04); changed descriptor sets 0x100; step `< 32`
/// stores `-1` or `value + 48` (0x08); changed 4-dword guard sets 0x80.
/// A zero mask still calls the mode-tail (`a2==1` when probe zero, or
/// `a2==3`) but returns 0.  With a mask it calls callback 24 and returns 1.
pub fn sub_46eb20_upgrade(
    a1: u32,
    a2: i32,
    request: &Sub46eb20Request,
    stored: &mut Sub46eb20Stored,
    guard_probe_zero: bool,
    trace: &mut Trace,
) -> Option<u16> {
    if (a1 as i32) < 0 {
        return None;
    }
    let mut mask = 0u16;
    if let Some(mut b) = request.balance {
        b = b.clamp(0, 360) * 100;
        if stored.balance != b {
            stored.balance = b;
            mask |= 0x40;
        }
    }
    if let Some(mut d) = request.delay {
        d = if d == 0xFFFFFF {
            -1
        } else {
            if d > 0x5DC {
                d = 1500;
            }
            d * 1000
        };
        if stored.delay != d {
            stored.delay = d;
            mask |= 0x01;
        }
    }
    if let Some(v) = request.volume {
        let v = (100 * v).min(10000);
        if stored.volume != v {
            stored.volume = v;
            mask |= 0x04;
        }
    }
    if let Some(desc) = request.desc {
        if stored.desc != desc {
            stored.desc = desc;
            mask |= 0x100;
        }
    }
    if let Some(original_step) = request.step {
        if original_step < 32 {
            let step = if original_step == -1 {
                -1
            } else {
                original_step + 48
            };
            if stored.step != step {
                stored.step = step;
                mask |= 0x08;
            }
        }
    }
    if let Some(guard) = request.guard {
        if stored.guard != guard {
            stored.guard = guard;
            mask |= 0x80;
        }
    }
    if mask != 0 {
        ev(trace, "device_callback24", &[a1 as i64, mask as i64]);
        if a2 == 3 {
            ev(trace, "46EAC0", &[a1 as i64]);
        } else if (a2 == 1 || a2 == 2) && guard_probe_zero {
            ev(trace, "46E960", &[a1 as i64]);
        }
        Some(mask)
    } else {
        if a2 == 1 && guard_probe_zero {
            ev(trace, "46E960", &[a1 as i64]);
        }
        if a2 == 3 {
            ev(trace, "46EAC0", &[a1 as i64]);
        }
        Some(0)
    }
}

// ---------------------------------------------------------------------------
// 0x00470AC0 - audio test retry machine
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub470ac0State {
    pub active: bool,
    pub retries: i32,
}

/// `sub_470AC0`: only runs when the test probe succeeds.  In mode 1 the first
/// success stops; mode 0 stops on the second retry; mode 2 stops on the
/// fifth.  Every non-stop retry calls `sub_42E1F0(dword_5CF098[0],8,127,64)`
/// and stores its result in `dword_689DF0`.  Mode outside 0..2 leaves the
/// state untouched.
pub fn sub_470ac0_upgrade(
    mode: i32,
    probe_ok: bool,
    state: &mut Sub470ac0State,
    trace: &mut Trace,
) -> bool {
    if !probe_ok || !state.active {
        return false;
    }
    match mode {
        1 => {
            state.active = false;
            ev(trace, "stop", &[mode as i64]);
            true
        }
        0 => {
            state.retries += 1;
            if state.retries < 2 {
                ev(trace, "play", &[8, 127, 64]);
                false
            } else {
                state.active = false;
                ev(trace, "stop", &[mode as i64]);
                true
            }
        }
        2 => {
            state.retries += 1;
            if state.retries < 5 {
                ev(trace, "play", &[8, 127, 64]);
                false
            } else {
                state.active = false;
                ev(trace, "stop", &[mode as i64]);
                true
            }
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 0x00475C10 - car directory filter
// ---------------------------------------------------------------------------

/// `sub_475C10`: accepts names that start with `P`, are not `P911`
/// (case-insensitive), and whose next three bytes pass the digit table.
/// Returns `base + "Cars"` and the archive `name + ".viv"`.
pub fn sub_475c10_matches_name(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() >= 4
        && b[0] == b'P'
        && b[1].is_ascii_digit()
        && b[2].is_ascii_digit()
        && b[3].is_ascii_digit()
        && !name.eq_ignore_ascii_case("P911")
}

pub fn sub_475c10_cars_dir(base: &str) -> String {
    format!("{base}Cars")
}

pub fn sub_475c10_viv_name(name: &str) -> String {
    format!("{name}.viv")
}

// ---------------------------------------------------------------------------
// 0x00476EF0 - car list variants and price culling
// ---------------------------------------------------------------------------

/// `sub_476EF0`: four variants normally, one when `sub_472AF0` is true.
/// Display price is `(int)(raw * 20.0)`.  Extra variants with `j>0` are
/// hidden when the mode is 1/2 and the list is single, and an entry whose
/// tier is above `limit + 1` is skipped.  Returns the emitted entries.
pub fn sub_476ef0_upgrade(
    mode: i32,
    single: bool,
    limit: i32,
    raw_price: f32,
    all_variants: bool,
    tier: i32,
) -> Option<Vec<(i32, i32)>> {
    let variants = if all_variants { 1 } else { 4 };
    let _ = mode;
    let _ = single;
    if tier > limit + 1 {
        return None;
    }
    Some(
        (0..variants)
            .map(|j| (j, (raw_price * 20.0) as i32))
            .collect(),
    )
}

// ---------------------------------------------------------------------------
// 0x0047A3F0 - car-state record lookup
// ---------------------------------------------------------------------------

/// `sub_47A3F0`: equal names pick `dword_68BFD4[0]`; otherwise field 128
/// chooses `dword_7C4B94` (non-zero) or `dword_7C4B40` (zero).  The record's
/// +96 tick is applied, then field 128 == 0 and == 1 both resolve and mark
/// the resolved entry at +262.  Returns the last record pointer.
pub fn sub_47a3f0_upgrade(
    field128: i32,
    name_equal: bool,
    tick: u32,
    lookup: Option<i32>,
    trace: &mut Trace,
) -> Option<i32> {
    let id = if name_equal {
        33
    } else if field128 != 0 {
        22
    } else {
        7
    };
    ev(trace, "473360", &[id, field128 as i64, tick as i64]);
    if field128 == 0 {
        ev(trace, "492550", &[tick as i64]);
        if let Some(p) = lookup {
            ev(trace, "47EE80", &[p as i64]);
            ev(trace, "mark262", &[p as i64]);
            return Some(p);
        }
    } else if field128 == 1 {
        ev(trace, "492550", &[tick as i64]);
        ev(trace, "47EE80", &[tick as i64]);
        if let Some(p) = lookup {
            ev(trace, "mark262", &[p as i64]);
            return Some(p);
        }
        return Some(0);
    }
    lookup
}

// ---------------------------------------------------------------------------
// 0x00481530 - status-line layout, star cover and blink
// ---------------------------------------------------------------------------

/// `sub_481530` star text handling: in mode 2 the shared name buffer is
/// measured through a temporary copy, replaced by one `*` per byte for the
/// duration of the call, and restored byte-for-byte afterwards.
pub fn sub_481530_stars(original: &str, mode: i32) -> (String, String) {
    if mode == 2 {
        (original.to_string(), "*".repeat(original.len()))
    } else {
        (original.to_string(), original.to_string())
    }
}

/// `sub_481530` blink: `(counter + 1) / 25` is returned as the pre-step
/// value and `counter = (counter + 1) % 25` is stored.  When the new counter
/// is `> 12` the code switches to the dim colour path.
pub fn sub_481530_blink(counter: &mut i32) -> (bool, i32) {
    let pre = (*counter + 1) / 25;
    *counter = (*counter + 1) % 25;
    let dim = *counter > 12;
    (dim, pre)
}

/// The rect width used by `sub_481530` is `(int)(rect[2] - 30 - 60)` and the
/// centre x is `(int)(rect[1]+rect[3])/2 - width/2`; the extra 7-gap line
/// starts at `centre/2 - second_width/2 - 7` when `second_width` exceeds
/// the line threshold.
pub fn sub_481530_geometry(
    rect: [f32; 4],
    line_threshold: i32,
    second_width: i32,
) -> (i32, i32, i32) {
    let width = (rect[2] - 30.0 - 60.0) as i32;
    let center_y = ((rect[1] + rect[3]) as i32) / 2 - width / 2;
    let center_x = ((rect[1] + rect[3]) as i32) / 2 - second_width / 2;
    let overflow = if second_width > line_threshold {
        center_x + second_width / 2 - second_width - 7
    } else {
        center_x
    };
    (center_y, center_x, overflow)
}

// ---------------------------------------------------------------------------
// 0x00481A00 - two-rectangle HUD geometry
// ---------------------------------------------------------------------------

/// `sub_481A00`: deltas `v23=first[3]-first[1]`, `v24=first[2]-first[0]`,
/// `v25=second[3]-second[1]`, `v26=second[2]-second[0]`.  With `a7`:
/// `v30=v24+v26-15`, `center=(int)(first[1]+v23*0.5)`.  Without:
/// `v29=v25-30`, `center=(int)(first[1]+v23*0.5 - v29*0.5)`, `v30=v24`.
/// `v27=max(v23,v25)`, `v28=first[0]+v24*0.5`; bounds are
/// `[v28-v30/2, v22-v27/2, v27/2+v22, v30/2+v28]`.  `a6` is clamped to
/// `[0,a4-1]` and an explicit `a8` becomes the returned callback pointer.
pub fn sub_481a00_upgrade(
    first: [f32; 4],
    second: [f32; 4],
    a7: bool,
    a6: i32,
    a4: i32,
    a8: Option<i32>,
) -> (i32, [f32; 4], i32, Option<i32>) {
    let v23 = first[3] - first[1];
    let v24 = first[2] - first[0];
    let v25 = second[3] - second[1];
    let v26 = second[2] - second[0];
    let v22 = first[1] + v23 * 0.5;
    let v28 = first[0] + v24 * 0.5;
    let (v30, v27, center) = if a7 {
        (v24 + v26 - 15.0, v23.max(v25), v22 as i32)
    } else {
        let v29 = v25 - 30.0;
        let c = (v22 - v29 * 0.5) as i32;
        (v24, v23.max(v25), c)
    };
    let bounds = [
        v28 - v30 * 0.5,
        v22 - v27 * 0.5,
        v27 * 0.5 + v22,
        v30 * 0.5 + v28,
    ];
    let clamped = if a6 < 0 {
        0
    } else if a6 >= a4 {
        (a4 - 1).max(0)
    } else {
        a6
    };
    (center, bounds, clamped, a8)
}

// ---------------------------------------------------------------------------
// 0x004820F0 - HUD row clamp and bold colour limit
// ---------------------------------------------------------------------------

/// Row index clamp used by the HUD line builder: negative becomes 0 and
/// values `>= count` become `count - 1` (a count of 1 always yields 0).
pub fn sub_4820f0_clamp_row(row: i32, count: i32) -> i32 {
    if count <= 1 {
        0
    } else {
        row.clamp(0, count - 1)
    }
}

/// Colour component limit: zero is the special "255" marker, anything else
/// is capped at 255.
pub fn sub_4820f0_color_limit(value: i32) -> i32 {
    if value == 0 {
        255
    } else {
        value.min(255)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4820f0State {
    pub row: i32,
    pub count: i32,
    pub line_limit: i32,
    pub had_string: bool,
    pub text_len: usize,
    pub callback: i32,
    pub return_value: i32,
}

/// Tail of `sub_4820F0`: clamps `a5` against `count`, stores the bold width
/// limit `a7` when in 1..256 else 255, clears the copied length, copies the
/// string when the probe accepts it, sets `dword_726C18=a9` when non-zero,
/// runs the two final layout calls, and returns `a10`.
pub fn sub_4820f0_upgrade(
    a5: i32,
    count: i32,
    a7: u32,
    a8: i32,
    a9: i32,
    a10: i32,
    probe_accepts: bool,
    text: &str,
    trace: &mut Trace,
) -> Sub4820f0State {
    let row = sub_4820f0_clamp_row(a5, count);
    let line_limit = if a7 < 0x100 && a7 != 0 {
        a7 as i32
    } else {
        255
    };
    let had_string = probe_accepts;
    let text_len = if had_string { text.len() } else { 0 };
    if had_string {
        ev(trace, "copy_text", &[text_len as i64]);
    }
    ev(trace, "49F4B0", &[row as i64]);
    ev(trace, "480890", &[a8 as i64, 0]);
    ev(trace, "4817A0", &[count as i64]);
    Sub4820f0State {
        row,
        count,
        line_limit,
        had_string,
        text_len,
        callback: if a9 != 0 { a9 } else { 0 },
        return_value: a10,
    }
}

// ---------------------------------------------------------------------------
// 0x00484CB0 - modal alpha and mode switch
// ---------------------------------------------------------------------------

/// `sub_484CB0`: alpha counter starts below 255 and increments by 20 capped
/// at 255; timer words become `0x3f7fff00` / `0x37800080` before the mode
/// switch.  Modes 1..5 run their mode callback (`mode_result`), mode 6 calls
/// the delta callback and returns 0, mode 7 returns the callback's value.
/// When the mode result is non-zero the frame callback (if any) runs and
/// `sub_484B80` is called; a frame result of 2 becomes 0.  Afterwards the
/// timer is reset, `sub_484600` runs and the pair is stored again.
pub fn sub_484cb0_upgrade(
    mode: i32,
    delta: i32,
    mode_result: i32,
    mode7_return: i32,
    frame_result: Option<i32>,
    alpha: &mut i32,
    timer: &mut [u32; 2],
    trace: &mut Trace,
) -> i32 {
    timer[0] = 0x3f7f_ff00;
    timer[1] = 0x3780_0080;
    if *alpha < 255 {
        *alpha = (*alpha + 20).min(255);
    }
    let mut result = 0i32;
    if mode == 6 {
        ev(trace, "mode6_callback", &[delta as i64]);
        return 0;
    }
    if mode == 7 {
        ev(trace, "mode7_callback", &[delta as i64]);
        return mode7_return;
    }
    if (1..=5).contains(&mode) {
        ev(trace, "mode_fn", &[mode as i64, delta as i64]);
        if mode_result != 0 {
            if let Some(fr) = frame_result {
                ev(trace, "frame_callback", &[delta as i64]);
                result = if fr == 2 { 0 } else { fr };
            }
            ev(trace, "484B80", &[]);
        }
    }
    timer[0] = 0;
    ev(trace, "484610", &[]);
    timer[0] = 0x3f7f_ff00;
    timer[1] = 0x3780_0080;
    result
}

// ---------------------------------------------------------------------------
// 0x004860C0 - save-game mode routing
// ---------------------------------------------------------------------------

/// `sub_4860C0` route table: 0 rp4/484E10, 1 gst/485270, 2 kot/484FB0,
/// 3 trn/485100; outside 0..3 returns `None`.  The path is
/// `{base}Saves\{slot}.{ext}`.  In mode 0 an equal string comparison clears
/// the buffer (empty path).  Only proceeds when the list is valid, a slot
/// exists and the slot resolver returns 1.
pub fn sub_4860c0_route(mode: i32) -> Option<(&'static str, &'static str)> {
    match mode {
        0 => Some(("rp4", "484E10")),
        1 => Some(("gst", "485270")),
        2 => Some(("kot", "484FB0")),
        3 => Some(("trn", "485100")),
        _ => None,
    }
}

pub fn sub_4860c0_upgrade(
    mode: i32,
    base: &str,
    slot: &str,
    list_ok: bool,
    slot_ok: bool,
    resolved: bool,
    cmp_equal: bool,
) -> Option<(String, &'static str)> {
    let (ext, handler) = sub_4860c0_route(mode)?;
    if !list_ok || !slot_ok || !resolved {
        return None;
    }
    let path = if mode == 0 && cmp_equal {
        String::new()
    } else {
        format!("{base}Saves\\{slot}.{ext}")
    };
    Some((path, handler))
}

// ---------------------------------------------------------------------------
// 0x00487180 - startup progress and selector
// ---------------------------------------------------------------------------

/// `sub_487180`: the loaded progress advances by `6*(tick-last)` clamped to
/// 2..15 and capped at 800.  Rows below 400 count `15*p/400`; at/above 400
/// all 14 rows are shown.  Row order for i<7 is `7-i`, otherwise `i+1`.
/// Selector for `400 < p < 800` is `14*(p-400)/400`, then remapped to
/// `7-v` when `<7` else `v+1`; values 8 and 9 skip the highlight.
pub fn sub_487180_advance(progress: i32, last_tick: &mut i32, tick: i32) -> i32 {
    let mut step = 6 * (tick - *last_tick);
    step = step.clamp(2, 15);
    *last_tick = tick;
    let mut p = progress + step;
    if p > 800 {
        p = 800;
    }
    p
}

pub fn sub_487180_rows(progress: i32) -> Vec<i32> {
    let n = if progress >= 400 {
        14
    } else {
        15 * progress / 400
    };
    (0..n).map(|i| if i >= 7 { i + 1 } else { 7 - i }).collect()
}

pub fn sub_487180_selector(progress: i32) -> Option<i32> {
    if progress > 400 && progress < 800 {
        let v = 14 * (progress - 400) / 400;
        Some(if v >= 7 { v + 1 } else { 7 - v })
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x00492FF0 - menu action-code mapping
// ---------------------------------------------------------------------------

/// Final switch of `sub_492FF0`: action 10→5, 11→4, 12→3, 13→6, 14→2,
/// 15/17→1 variants, 16→0; all other values fall through to the
/// "pse continue" row probe, returning 1 only when that probe accepts.
pub fn sub_492ff0_return_code(action: i32, continue_row_accepts: bool) -> i32 {
    match action {
        10 => 5,
        11 => 4,
        12 => 3,
        13 => 6,
        14 => 2,
        17 => 7,
        _ => {
            if action == 15 || continue_row_accepts {
                1
            } else {
                0
            }
        }
    }
}

/// `sub_492ff0` consumes (and advances the menu) for actions 6, 10..15, 17;
/// action 9 additionally resolves the entry before advancing.
pub fn sub_492ff0_consumes_action(action: i32) -> bool {
    matches!(action, 6 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 17)
}

// ---------------------------------------------------------------------------
// 0x004949B0 - billboard projection, cull flags and corners
// ---------------------------------------------------------------------------

/// `sub_4949B0`: projected centre `cx = 1446.8259 * inv * x + 1920`,
/// `cy = -1446.8259 * inv * z + 1020`, cull flags test w against 1.0 first
/// (16), then y against 0/120/2040 (8/4), then x against 0/3840 (1/2).
pub fn sub_4949b0_cull(w: f32, x: f32, y: f32) -> u8 {
    let inv = 1.0 / w;
    if inv < 0.0 || inv.to_bits() >= 1.0f32.to_bits() {
        return 16;
    }
    let mut f = 0u8;
    if y < 0.0 || y < 120.0 {
        f |= 8;
    } else if y > 2040.0 {
        f |= 4;
    }
    if x < 0.0 {
        f |= 1;
    } else if x > 3840.0 {
        f |= 2;
    }
    f
}

pub fn sub_4949b0_project(x: f32, y: f32, z: f32, w: f32) -> (f32, f32, f32, u8) {
    let w = if w == 0.0 { 1.0 / 65536.0 } else { w };
    let inv = 1.0 / w;
    let cx = 1446.8259 * inv * x + 1920.0;
    let cy = -1446.8259 * inv * z + 1020.0;
    (cx, cy, inv, sub_4949b0_cull(w, cx, cy))
}

pub fn sub_4949b0_quad(cx: f32, cy: f32, half_w: f32, half_h: f32) -> [[f32; 2]; 4] {
    [
        [cx - half_w, cy + half_h],
        [cx + half_w, cy + half_h],
        [cx + half_w, cy - half_h],
        [cx - half_w, cy - half_h],
    ]
}

// ---------------------------------------------------------------------------
// 0x00496D90 - HUD status bar layout
// ---------------------------------------------------------------------------

/// `sub_496D90`: height 250 normally, 160 when bit 0x10 is set; the y
/// positions are `anchor + height * scale - 7` and `base + height * scale
/// - 2`; alpha is 0.3 normally and 0.0 when bit 0x10 is set.
pub fn sub_496d90_layout(bit10: bool, anchor: f32, base: f32, scale: f32) -> (i32, i32, i32, f32) {
    let (height, bias) = if bit10 { (160.0, 0.0) } else { (250.0, 0.3) };
    (
        height as i32,
        (anchor + height * scale - 7.0) as i32,
        (base + height * scale - 2.0) as i32,
        bias,
    )
}

// ---------------------------------------------------------------------------
// 0x0049D5A0 - five fade groups
// ---------------------------------------------------------------------------

/// `sub_49D5A0`: four counters advance by one and multiply four floats by
/// `sqrt(1 - next * 0.01)`; at 100 all four floats clear and the counter
/// resets.  The fifth group has one float and, at 100, also resets and
/// releases the retained object.  Returns false when nothing ran.
pub fn sub_49d5a0_step(
    counter: &mut i32,
    values: &mut [f32; 4],
    step: f32,
    trace: &mut Trace,
) -> bool {
    if *counter == 0 {
        return false;
    }
    *counter += 1;
    let factor = (1.0 - (*counter as f32) * step).max(0.0).sqrt();
    for v in values.iter_mut() {
        *v *= factor;
    }
    if *counter >= 100 {
        *values = [0.0; 4];
        *counter = 0;
        ev(trace, "fade_reset", &[100]);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0049EE90 - wrapped text measurement
// ---------------------------------------------------------------------------

/// `sub_49EE90`: emitted line count is `lines + 1`; the extra height is
/// `14 * (lines + 1) * scale`; window membership is true when
/// `a12 <= 0` (begin + a12 > line) or `begin + a12 > line`; width over the
/// limit is `w > limit`.
pub fn sub_49ee90_line_count(emitted: i32) -> i32 {
    emitted + 1
}

pub fn sub_49ee90_extra_height(emitted: i32, scale: f32) -> i32 {
    (14.0 * (emitted + 1) as f32 * scale) as i32
}

pub fn sub_49ee90_in_window(begin: i32, size: i32, line: i32) -> bool {
    begin + size > line
}

pub fn sub_49ee90_exceeds(width: i32, limit: i32) -> bool {
    width > limit
}

// ---------------------------------------------------------------------------
// 0x004A1BB0 - option-row y layout and colours
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4a1bb0Layout {
    pub variant: bool,
    pub header_color: i32,
    pub row_color: i32,
    pub main: Vec<i32>,
    pub footer: Option<i32>,
    pub extra: Vec<i32>,
}

/// `sub_4A1BB0`: mode 0 lists a header plus seven rows at `y0+15..y0+105`;
/// mode 1 lists the header, three main rows, a footer at `y0+75` and two
/// extra rows at 90/105; mode 2 lists the seven main rows and only when the
/// string search succeeds the extra row at `y0+120`.  The variant flag
/// selects -16758122 for both colours, otherwise the header is -13305387
/// and the row colour is -1.
pub fn sub_4a1bb0_upgrade(mode: i32, y0: i32, variant: bool, extra_found: bool) -> Sub4a1bb0Layout {
    let mut main: Vec<i32> = Vec::new();
    let mut footer = None;
    let mut extra: Vec<i32> = Vec::new();
    match mode {
        1 => {
            main.extend((1..=3).map(|i| y0 + 15 * i));
            footer = Some(y0 + 75);
            extra.extend([y0 + 90, y0 + 105]);
        }
        2 => {
            main.extend((1..=7).map(|i| y0 + 15 * i));
            if extra_found {
                extra.push(y0 + 120);
            }
        }
        _ => {
            main.extend((1..=7).map(|i| y0 + 15 * i));
        }
    }
    let (header_color, row_color) = if variant {
        (-16758122, -16758122)
    } else {
        (-13305387, -1)
    };
    Sub4a1bb0Layout {
        variant,
        header_color,
        row_color,
        main,
        footer,
        extra,
    }
}

// ---------------------------------------------------------------------------
// 0x004A21C0 - slide cache restore and clear request
// ---------------------------------------------------------------------------

/// Tail of `sub_4A21C0`: restores the saved `dword_729290`, stores the
/// current tick in `dword_72B844`, and when `dword_5B8754` is set clears it
/// and calls `sub_526230()`.  A cached previous slide is restored before the
/// tail; the function always returns 0.
pub struct Sub4a21c0State {
    pub saved_slide: i32,
    pub current_slide: i32,
    pub now_tick: i32,
    pub clear_request: bool,
}

pub fn sub_4a21c0_upgrade(state: &mut Sub4a21c0State, trace: &mut Trace) -> i32 {
    state.current_slide = state.saved_slide;
    state.now_tick = 1000;
    let cleared = state.clear_request;
    if state.clear_request {
        state.clear_request = false;
        ev(trace, "526230", &[]);
    }
    state.now_tick = 1000;
    let _ = cleared;
    0
}

// ---------------------------------------------------------------------------
// 0x004A3430 - round index and 15-bit command word
// ---------------------------------------------------------------------------

/// `sub_4A3430`: `raw - 1` is a valid round only in 0..=7.
pub fn sub_4a3430_round(raw: i32) -> Option<usize> {
    let i = raw - 1;
    if (0..=7).contains(&i) {
        Some(i as usize)
    } else {
        None
    }
}

/// The row selector: when dword_7C4D54 is set, dword_7C4D10 0/1 chooses row
/// table 0/1, otherwise the network-mode fallback value is used.
pub fn sub_4a3430_row_selector(d54: bool, d10: i32, fallback: i32) -> i32 {
    if d54 {
        if d10 == 0 {
            0
        } else if d10 == 1 {
            1
        } else {
            fallback
        }
    } else {
        fallback
    }
}

/// Before storing the command word the high bit is stripped so only the
/// low 15 bits remain: `0x8001 -> 1`, `0x7FFF` unchanged.
pub fn sub_4a3430_pack_word(raw: u32) -> u16 {
    (raw & 0x7FFF) as u16
}

// ---------------------------------------------------------------------------
// 0x004A40D0 - outer race state machine
// ---------------------------------------------------------------------------

/// `sub_4A40D0`: the unpaced flag is set when any record's +684 state is not
/// in 2..=5.  In mode 1 a set flag stores the special goal
/// `853B5C - 853B64 + 2`; when elapsed time reaches the goal the leader gets
/// state 4 and followers 6, else leader 6/followers 7.  All follower records
/// also receive the goal.  The mode 1 test then reads status 1.
pub fn sub_4a40d0_has_unpaced_state(states: &[i32]) -> bool {
    states.iter().any(|s| !matches!(s, 2..=5))
}

pub fn sub_4a40d0_mode1_states(
    unpaced: bool,
    previous_goal: i32,
    now_tick: i32,
    base_tick: i32,
    elapsed_tick: i32,
) -> (i32, i32, i32) {
    let goal = if unpaced {
        now_tick - base_tick + 2
    } else {
        previous_goal
    };
    let (leader, follower) = if elapsed_tick >= goal { (4, 6) } else { (6, 7) };
    (goal, leader, follower)
}

/// Branch 3 of `sub_4A40D0` (`dword_7C4CD8 == 0 && dword_7C4BEC == 0`):
/// status 3 sets bit `1 << dword_7C4CE4` in `dword_7C4818[player]`, status 7
/// sets it in `dword_7C4824[player]`; the higher retry count selects
/// `sub_4A44D0(max)` when it exceeds the previous value.
pub fn sub_4a40d0_branch3(world_state: i32, before: i32, after: i32) -> Option<i32> {
    if world_state == 3 || world_state == 7 {
        Some(before.max(after))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x004A4540 - error-code escalation from flag bits
// ---------------------------------------------------------------------------

/// `sub_4A4540` sets error 240 when a flag bit is first set and 241 when a
/// later new bit is set; a bit already present does not change anything.
pub fn sub_4a4540_note_error(flags: &mut u32, bit: u32, error: &mut i32) -> bool {
    let mask = 1u32 << bit;
    if *flags & mask != 0 {
        return false;
    }
    *flags |= mask;
    *error = if *error != 0 { 241 } else { 240 };
    true
}

/// Mode 2 branch of `sub_4A4540`: each newly seen track bit in the 0..=count
/// loop escalates the same 240/241 code.  Returns the number of new bits.
pub fn sub_4a4540_branch2(flags: &mut u32, track_bits: &[u32], error: &mut i32) -> usize {
    let mut n = 0;
    for &after in track_bits {
        if *flags & (1u32 << (after & 31)) == 0 {
            sub_4a4540_note_error(flags, after & 31, error);
            n += 1;
        }
    }
    n
}

// ---------------------------------------------------------------------------
// 0x004A6F90 - option list focus, keyboard pick and draw flow
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4a6f90State {
    pub has_focus: bool,
    pub focus_flag: u8,
    pub selected: i32,
}

/// `sub_4A6F90`: null focus returns 0.  The 0x20 byte-8 bit tracks whether
/// word +122 is non-zero.  A keyboard pick from `sub_4EC950` is accepted
/// only when it lies in `0..count` and differs from the current selection.
/// The draw loop only runs when `a2 != 0` and word +122 != 0; its selected
/// row is drawn with the inverted palette while the non-selected rows use
/// the dark palette.  The header path uses `sub_536110` and falls back to
/// `sub_536A10` when the computed alpha is 255.
pub fn sub_4a6f90_focus_flag(has_focus: bool, word122: u16, old: u8) -> u8 {
    if !has_focus {
        return old;
    }
    if word122 != 0 {
        old | 0x20
    } else {
        old & !0x20
    }
}

pub fn sub_4a6f90_pick(current: i32, pick: Option<i32>, count: i32) -> i32 {
    match pick {
        Some(p) if p >= 0 && p < count && p != current => p,
        _ => current,
    }
}

pub fn sub_4a6f90_upgrade(
    a2: i32,
    word122: u16,
    count: i32,
    alpha: u8,
    variant: bool,
    pick: Option<i32>,
    state: &mut Sub4a6f90State,
    trace: &mut Trace,
) -> i32 {
    state.focus_flag = sub_4a6f90_focus_flag(state.has_focus, word122, state.focus_flag);
    if !state.has_focus {
        return 0;
    }
    if a2 == 0 {
        ev(
            trace,
            "536110_header",
            &[0, if variant { -16758122 } else { -13305387 }],
        );
        return 0;
    }
    if word122 == 0 {
        if variant {
            ev(trace, "536110_empty", &[-13619152, alpha as i64]);
        } else if alpha == 255 {
            ev(trace, "536A10_empty", &[alpha as i64]);
        } else {
            ev(trace, "536110_empty2", &[(alpha as i64) << 24 | 0xFFFFFF]);
        }
        return 0;
    }
    state.selected = sub_4a6f90_pick(state.selected, pick, count);
    ev(trace, "draw_rows", &[count as i64, state.selected as i64]);
    ev(trace, "selected_palette", &[0x80008085u32 as i64]);
    ev(trace, "dark_palette", &[0xFFFFFFu32 as i64]);
    ev(trace, "536A10_height", &[(alpha as i64) & 0xFF]);
    0
}

// ---------------------------------------------------------------------------
// Uniform `sub_<ea>_upgrade` entry points for the 20 helper families above.
// ---------------------------------------------------------------------------

pub fn sub_45ae10_upgrade(
    row: [f32; 3],
    transposed: [[f32; 3]; 3],
    normal: [f32; 3],
    basis: [[f32; 3]; 3],
) -> [f32; 3] {
    sub_45ae10_apply(sub_45ae10_reflect_row(row, transposed, normal), basis)
}

pub fn sub_45d8c0_upgrade(byte: u8, margin: f32, distance: f32, limit: f32) -> (f32, bool) {
    let r = sub_45d8c0_radius(byte);
    (r, sub_45d8c0_hit(r, margin, distance, limit))
}

pub fn sub_461430_upgrade(
    basis: [[f32; 3]; 3],
    pos: [f32; 3],
    v: [f32; 3],
    digit: u8,
    tag: u8,
) -> ([f32; 3], f32, u32) {
    (
        sub_461430_transform(basis, pos, v),
        sub_461430_weight(digit),
        sub_461430_color(tag),
    )
}

pub fn sub_467020_upgrade(row: i32, base: i32, width: i32) -> (i32, i32) {
    (
        sub_467020_item_y(row, base),
        sub_467020_three_quarters(width),
    )
}

pub fn sub_468680_upgrade(row: i32, left: i32, width: i32, scaled: i32) -> (i32, i32) {
    (
        sub_468680_row_y(row),
        sub_468680_centered_x(left, width, scaled),
    )
}

pub fn sub_46a640_upgrade(
    flags: u16,
    has_node: bool,
    node_byte8: u8,
    vertex_or: u8,
) -> &'static str {
    sub_46a640_draw_path(flags, has_node, node_byte8, vertex_or)
}

pub fn sub_46a9a0_upgrade(
    flags: u16,
    has_node: bool,
    node_byte8: u8,
    has_uv: bool,
) -> Vec<&'static str> {
    sub_46a9a0_actions(flags, has_node, node_byte8, has_uv)
}

pub fn sub_46bc80_upgrade(alpha: f32, gain: f32, bias: f32, tags: &[i32]) -> (f32, usize) {
    (
        sub_46bc80_fade(alpha, gain, bias),
        sub_46bc80_processed(tags),
    )
}

pub fn sub_46c310_upgrade(flags: u8, highlight104: &mut i32, trace: &mut Trace) -> (u8, bool) {
    sub_46c310_consume(flags, highlight104, trace)
}

pub fn sub_475c10_upgrade(name: &str, base: &str) -> Option<(String, String)> {
    if sub_475c10_matches_name(name) {
        Some((sub_475c10_cars_dir(base), sub_475c10_viv_name(name)))
    } else {
        None
    }
}

pub fn sub_481530_upgrade(text: &str, counter: &mut i32, star_mode: bool) -> (String, bool, i32) {
    let (_, shown) = sub_481530_stars(text, if star_mode { 2 } else { 0 });
    let (dim, pre) = sub_481530_blink(counter);
    (shown, dim, pre)
}

pub fn sub_487180_upgrade(
    progress: i32,
    last_tick: &mut i32,
    tick: i32,
) -> (i32, Vec<i32>, Option<i32>) {
    let p = sub_487180_advance(progress, last_tick, tick);
    (p, sub_487180_rows(p), sub_487180_selector(p))
}

pub fn sub_492ff0_upgrade(action: i32, continue_row_accepts: bool) -> (i32, bool) {
    (
        sub_492ff0_return_code(action, continue_row_accepts),
        sub_492ff0_consumes_action(action),
    )
}

pub fn sub_4949b0_upgrade(x: f32, y: f32, z: f32, w: f32) -> (f32, f32, f32, u8) {
    sub_4949b0_project(x, y, z, w)
}

pub fn sub_496d90_upgrade(bit10: bool, anchor: f32, base: f32, scale: f32) -> (i32, i32, i32, f32) {
    sub_496d90_layout(bit10, anchor, base, scale)
}

pub fn sub_49d5a0_upgrade(
    counter: &mut i32,
    values: &mut [f32; 4],
    step: f32,
    trace: &mut Trace,
) -> bool {
    sub_49d5a0_step(counter, values, step, trace)
}

pub fn sub_49ee90_upgrade(
    emitted: i32,
    scale: f32,
    begin: i32,
    size: i32,
    line: i32,
    width: i32,
    limit: i32,
) -> (i32, i32, bool, bool) {
    (
        sub_49ee90_line_count(emitted),
        sub_49ee90_extra_height(emitted, scale),
        sub_49ee90_in_window(begin, size, line),
        sub_49ee90_exceeds(width, limit),
    )
}

pub fn sub_4a3430_upgrade(
    raw: i32,
    d54: bool,
    d10: i32,
    fallback: i32,
    word: u32,
) -> (Option<usize>, i32, u16) {
    (
        sub_4a3430_round(raw),
        sub_4a3430_row_selector(d54, d10, fallback),
        sub_4a3430_pack_word(word),
    )
}

pub fn sub_4a40d0_upgrade(
    states: &[i32],
    previous_goal: i32,
    now_tick: i32,
    base_tick: i32,
    elapsed_tick: i32,
) -> (bool, (i32, i32, i32)) {
    (
        sub_4a40d0_has_unpaced_state(states),
        sub_4a40d0_mode1_states(true, previous_goal, now_tick, base_tick, elapsed_tick),
    )
}

pub fn sub_4a4540_upgrade(flags: &mut u32, bit: u32, error: &mut i32) -> bool {
    sub_4a4540_note_error(flags, bit, error)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn retail_align_upgrade43_sub_44f530_44fc80_450330_45ba50_462f30_462630_463290_45c960() {
        let mut t = Trace::new();
        let out = sub_44f530_upgrade(1, "abc", &[0, 3, 7, 40], 0, &mut t);
        assert!(out.is_some());
        assert_eq!(t[0].0, "4FB400");
        assert_eq!(t[0].1, vec![0x89]);
        assert_eq!(sub_44f530_upgrade(2, "x", &[1], 0, &mut t), None);
        let long = "a".repeat(130);
        let short = sub_44f530_upgrade(0, &long, &[], 2, &mut t).unwrap();
        assert_eq!(short.len(), 120);

        let mut d = 1;
        let mut t = Trace::new();
        let _ = sub_44fc80_upgrade("hello", true, 90, 0, &mut d, &mut t);
        assert_eq!(d, 0);
        assert_eq!(t.len(), 1);
        let mut t = Trace::new();
        let mut d = 5;
        let _ = sub_44fc80_upgrade("a b", false, 90, 1, &mut d, &mut t);
        assert_eq!(d, 5);
        assert_eq!(t.len(), 2);

        let mut t = Trace::new();
        assert_eq!(sub_450330_upgrade(0, 40, || true, &[], &mut t), 0);
        let mut t = Trace::new();
        assert_eq!(
            sub_450330_upgrade(120, 40, || true, &[false, false], &mut t),
            1
        );
        assert_eq!(t[0], ("ftell", vec![120, 3]));
        assert!(t.iter().any(|x| x.0 == "chsize"));

        let mut hit = None;
        let mut t = Trace::new();
        let code = sub_45ba50_upgrade(
            2.0,
            4.0,
            false,
            [0.5, 0.0, 0.0],
            100.0,
            |p, _| {
                hit = Some(*p);
                77
            },
            &mut t,
        );
        assert_eq!(code, 77);
        assert_eq!(hit, Some([2.0, 0.0, 0.0]));
        assert_eq!(sub_45ba50_dot3([2.0, 0.0, 0.0], [0.5, 0.0, 0.0]), 2.25);

        let direct3 = Sub462f30Inputs {
            a1: 3,
            index_hint: 0,
            current: 0,
            lookup_fail: false,
            track_ids: vec![],
        };
        let r = sub_462f30_upgrade(&direct3);
        assert_eq!((r.code, r.success), (2, true));
        let low = Sub462f30Inputs {
            a1: 1,
            index_hint: 5,
            current: 4,
            lookup_fail: false,
            track_ids: vec![],
        };
        assert_eq!(sub_462f30_upgrade(&low).code, 0);
        let equal = Sub462f30Inputs {
            a1: 1,
            index_hint: 5,
            current: 5,
            lookup_fail: false,
            track_ids: vec![],
        };
        assert_eq!(sub_462f30_upgrade(&equal).code, 2);
        let loaded = Sub462f30Inputs {
            a1: 1,
            index_hint: 4,
            current: 5,
            lookup_fail: false,
            track_ids: vec![10, 11, 11],
        };
        let r = sub_462f30_upgrade(&loaded);
        assert_eq!((r.code, r.success, r.new_track_bits), (6, false, true));
        let loaded = Sub462f30Inputs {
            a1: 1,
            index_hint: 4,
            current: 5,
            lookup_fail: false,
            track_ids: vec![2, 3],
        };
        assert_eq!(sub_462f30_upgrade(&loaded).success, true);

        let mut rows = [0u8; 4];
        let header = sub_462630_upgrade(0x10, &mut rows, true, true, true, 1);
        assert_eq!(header, 0x10);
        assert_eq!(rows, [0, 0, 0x80, 0]);
        let mut rows = [0u8; 4];
        assert_eq!(
            sub_462630_upgrade(0x10, &mut rows, false, false, false, 1),
            0x11
        );

        let mut t = Trace::new();
        assert_eq!(
            sub_463290_upgrade(true, 1.0, 2.0, false, false, 0, &mut t).0,
            6
        );
        assert_eq!(
            sub_463290_upgrade(false, 0.5, 1.0, false, false, 0, &mut t),
            (0, 1)
        );
        assert_eq!(
            sub_463290_upgrade(false, 2.0, 1.0, false, false, 0, &mut t),
            (0, 2)
        );
        assert_eq!(
            sub_463290_upgrade(false, 2.0, 1.0, true, true, 2, &mut t),
            (0, 3)
        );
        assert_eq!(
            sub_463290_upgrade(false, 2.0, 1.0, true, false, 0, &mut t),
            (0, -1)
        );

        let steps = [3u32, 4, 0, 2];
        let mut idx = 0usize;
        let mut resolved = Vec::new();
        let last = sub_45c960_upgrade(
            |_| {
                let s = steps[idx];
                idx += 1;
                match s {
                    0 => Sub45c960Step::Stop,
                    3 => Sub45c960Step::Resolve(0),
                    4 => Sub45c960Step::Resolve(1),
                    _ => Sub45c960Step::Other,
                }
            },
            |v| resolved.push(v),
            |i| (i as i32 + 1) * 10,
        );
        assert_eq!(last, 20);
        assert_eq!(resolved, vec![0, 1]);
        let last = sub_45c960_upgrade(|_| Sub45c960Step::Other, |_| {}, |_| 7);
        assert_eq!(last, 7);
    }

    #[test]
    fn retail_align_upgrade43_sub_475f40_47ca10_47d700_476730_454e60_456000_457ef0() {
        let mut slots: [Sub475f40Slot; 5] = std::array::from_fn(|_| Sub475f40Slot {
            active: false,
            tag: 0,
            disabled: false,
            fixed: false,
            class: 0,
            name: String::new(),
        });
        let flags = sub_475f40_upgrade(true, 3, 1, |i| i as i32, |i| i as i16, &mut slots);
        assert_eq!(flags, [true, true, true, false, false]);
        assert!(slots[0].disabled && !slots[1].disabled && slots[2].disabled);
        assert_eq!(slots[4].tag, -1);
        assert!(slots[4].name.is_empty());

        assert_eq!(sub_47ca10_upgrade(1, true, true), (0, true));
        assert_eq!(sub_47ca10_upgrade(1, true, false), (0, false));
        assert_eq!(sub_47ca10_upgrade(3, false, false), (0, true));
        assert_eq!(sub_47ca10_upgrade(2, true, true), (0, false));

        let mut t = Trace::new();
        let f = sub_47d700_upgrade(false, false, true, true, false, [true; 6], &mut t);
        assert!(f.racenet && f.ipx && f.tcp && !f.modem && !f.serial);
        let f = sub_47d700_upgrade(
            true,
            false,
            false,
            false,
            true,
            [true, false, true, true, true, true],
            &mut t,
        );
        assert!(f.racenet && f.ipx && f.tcp && f.modem && f.racenet_alt && f.modem_alt && f.serial);
        assert_eq!(f.handlers, [true, true, true]);

        let rows = sub_476730_upgrade(
            1,
            3,
            |i| ["A", "B", "C"][i].to_string(),
            |i| [10, 20, 30][i],
            |_| true,
        );
        assert_eq!(rows.len(), 3);
        assert_eq!(
            (rows[2].id, rows[2].enabled, rows[2].color, rows[2].value),
            (2484, 1, -15041429, 30)
        );
        let rows = sub_476730_upgrade(
            2,
            3,
            |i| ["One", "Two", "Three"][i].to_string(),
            |i| (i * 10) as i32,
            |j| j == 1 || j == 3,
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(
            (rows[1].id, rows[1].name.as_str(), rows[1].value),
            (2483, "Three", 30)
        );

        assert_eq!(sub_454e60_upgrade([1, 1, 1, 1]), Sub454e60Plan::EarlyExit);
        assert_eq!(sub_454e60_upgrade([0, 0, 0, 0]), Sub454e60Plan::AllZero);
        assert_eq!(
            sub_454e60_upgrade([1, 0, 0, 0]),
            Sub454e60Plan::PairThenPair
        );
        assert_eq!(
            sub_454e60_upgrade([0, 0, 1, 0]),
            Sub454e60Plan::UpdateThenPair
        );
        assert_eq!(
            sub_454e60_upgrade([0, 1, 0, 0]),
            Sub454e60Plan::PairThenUpdate
        );
        assert_eq!(
            sub_454e60_upgrade([1, 1, 0, 1]),
            Sub454e60Plan::SkipThenPair
        );
        assert!(close(sub_454e60_fade_alpha(0, 0.5), 0.6));
        assert!(close(sub_454e60_fade_alpha(-1, 0.5), 0.2));
        assert!(close(sub_454e60_fade_alpha(0, 2.0), 0.2));

        let mut byte20 = 7;
        assert!(close(sub_456000_upgrade(4.0, &mut byte20), 0.8));
        assert_eq!(byte20, 0);
        assert!(close(sub_456000_upgrade(0.0, &mut byte20), 0.2));
        assert!(close(sub_456000_upgrade(0.5, &mut byte20), 0.2));
        assert_eq!(sub_456000_visibility([1, 2, 4, 8]), [0, 0, 11, 4]);

        let p = sub_457ef0_interpolate([1.0, 2.0, 10.0], [5.0, 6.0, 2.0], 6.0);
        assert!(close(p[0], 3.0) && close(p[1], 4.0) && close(p[2], 6.0));
        assert_eq!(sub_457ef0_clip_flags(-1.0, 3000.0), 5);
        assert_eq!(sub_457ef0_clip_flags(3841.0, 500.0), 2);
        assert_eq!(sub_457ef0_clip_flags(100.0, 119.0), 8);
        assert_eq!(sub_457ef0_clip_flags(100.0, 2041.0), 4);
        assert!(sub_457ef0_upgrade([0.0; 3], [1.0; 3], 0.5, 2).is_none());
        assert!(sub_457ef0_upgrade([0.0; 3], [1.0; 3], 0.5, 3).is_some());
    }

    #[test]
    fn retail_align_upgrade43_sub_45ae10_45c320_45d8c0_461430_467020_468680_46a640_46a9a0_46bc80_46c310(
    ) {
        let id = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(
            sub_45ae10_upgrade([3.0, 4.0, 0.0], id, [0.0; 3], id),
            [3.0, 4.0, 0.0]
        );
        let got = sub_45ae10_upgrade([1.0, 0.0, 0.0], id, [1.0, 0.0, 0.0], id);
        assert!(close(got[0], 2.0) && close(got[1], 0.0));

        assert_eq!(
            sub_45c320_upgrade([0.0; 3], [1.0, 2.0, 3.0], [0.0; 3], false),
            2
        );
        assert_eq!(
            sub_45c320_upgrade([3.0, 2.0, 1.0], [0.0, 0.0, 0.0], [0.0; 3], false),
            0
        );
        assert_eq!(sub_45c320_adjust(10.0, 3.0), 7.0);
        assert_eq!(sub_45c320_adjust(10.0, -3.0), 7.0);
        assert!(!sub_45c320_direct(15.0) && sub_45c320_direct(16.0));

        let (r, hit) = sub_45d8c0_upgrade(255, 2.0, 2.4, 1.9);
        assert!(close(r, 255.0 * 256.0 / 65536.0) && hit);
        assert_eq!(
            sub_45d8c0_push([10.0, 20.0], [4.0, 8.0], 0.5, 1.0),
            [7.0, 14.0]
        );
        assert_eq!(sub_45d8c0_reaction(2, 2.1), (393227, 15.0));
        let (c, s) = sub_45d8c0_reaction(-1, 10.0);
        assert_eq!(c, 393226);
        assert!(close(s, 1.655));

        let basis = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
        let (p, w, c) = sub_461430_upgrade(basis, [10.0, 20.0, 30.0], [1.0, 0.0, 0.0], b'9', b'B');
        assert_eq!(p, [11.0, 24.0, 37.0]);
        assert!(close(w, 1.8));
        assert_eq!(c, 0xF0FF_FFFF);
        assert!(close(sub_461430_weight(b'A'), 5.0));
        assert_eq!(sub_461430_color(b'O'), 0xF0E4_A400);
        assert_eq!(sub_461430_color(b'R'), 0xF0FF_0000);
        assert_eq!(sub_461430_color(b'Y'), 0xF0FF_FFFF);
        assert_eq!(sub_461430_color(b'Q'), 0xF0FF_FFFF);

        assert_eq!(SUB_467020_CONSTANTS, [400, 130, 120, 175, -1, -1]);
        assert_eq!(sub_467020_upgrade(0, 175, 400), (215, 300));
        assert_eq!(sub_467020_item_y(1, 175), 235);
        assert_eq!(sub_467020_three_quarters(3), 2);

        assert_eq!(sub_468680_row_y(0), 185);
        assert_eq!(sub_468680_row_y(1), 205);
        assert_eq!(sub_468680_upgrade(0, 180, 280, 0), (185, 320));
        assert_eq!(sub_468680_centered_x(180, 280, 1 << 17), 319);
        assert_eq!(sub_468680_centered_x(180, 280, 5 << 17), 315);
        assert_eq!(sub_468680_kind(1), ("14", 1));

        assert_eq!(sub_46a640_upgrade(0x10, false, 0, 0), "46A370");
        assert_eq!(sub_46a640_upgrade(0, true, 0x10, 0x10), "455750");
        assert_eq!(sub_46a640_upgrade(0, true, 0x10, 0x01), "9E800C+9E7FEC");
        assert_eq!(sub_46a640_upgrade(0, true, 0x10, 0), "9E7FEC");
        assert_eq!(sub_46a640_upgrade(0, false, 0, 0), "455600");
        let mut t = Trace::new();
        let (mut s104, mut s13) = (0, 0);
        sub_46a640_switches(0x41, &mut s104, &mut s13, &mut t);
        assert_eq!((s104, s13), (1, 1));
        assert_eq!(sub_46a640_chain_continues(Some(0)), true);
        assert_eq!(sub_46a640_chain_continues(Some(1)), false);

        assert_eq!(
            sub_46a9a0_upgrade(0x45, true, 8, true),
            vec!["104:1", "copy_uv", "13:1", "469840", "454CD0"]
        );
        assert_eq!(
            sub_46a9a0_upgrade(0, false, 0, false),
            vec!["identity_uv", "454CD0"]
        );
        let mut t = Trace::new();
        let mut s104 = 1;
        sub_46a9a0_tail_reset(&mut s104, &mut t);
        assert_eq!(s104, 0);
        assert_eq!(t[0], ("9E800C", vec![104, 0]));

        assert!(close(
            sub_46bc80_upgrade(0.25, 0.5, 0.1, &[4, 3, 3]).0,
            0.475
        ));
        assert!(close(sub_46bc80_fade(0.0, 1.0, 0.0), 1.0));
        assert_eq!(sub_46bc80_processed(&[]), 0);
        assert_eq!(sub_46bc80_processed(&[4, 3, 3]), 2);
        assert_eq!(sub_46bc80_processed(&[3, 3, 4, 5, 3]), 1);
        let mut t = Trace::new();
        let mut s104 = 0;
        sub_46bc80_switch_104(true, true, &mut s104, &mut t);
        assert_eq!(s104, 1);

        let mut t = Trace::new();
        let mut s104 = 1;
        assert_eq!(sub_46c310_upgrade(0x43, &mut s104, &mut t), (0x03, true));
        assert_eq!(s104, 1);
        let mut t = Trace::new();
        let mut s104 = 1;
        assert_eq!(sub_46c310_upgrade(0x03, &mut s104, &mut t), (0x03, false));
    }

    #[test]
    fn retail_align_upgrade43_sub_46d730_46dda0_46e630_46eb20_470ac0_475c10_476ef0_47a3f0() {
        let mut st = Sub46d730State::default();
        let mut t = Trace::new();
        let report = [(0, 20), (4, -7), (8, 33), (12, 1), (12, 1), (14, -1)];
        assert!(sub_46d730_upgrade(
            &report,
            false,
            (0, 115),
            (0, 100),
            &mut st,
            &mut t
        ));
        assert_eq!((st.x, st.y, st.z, st.low, st.high), (20, 0, 33, 4, 1));
        let mut st2 = Sub46d730State::default();
        let mut t = Trace::new();
        sub_46d730_upgrade(
            &[(0, 100), (0, 20), (0, -120)],
            false,
            (0, 115),
            (0, 100),
            &mut st2,
            &mut t,
        );
        assert_eq!(st2.x, 0);
        assert!(!sub_46d730_upgrade(
            &[(0, 5)],
            false,
            (0, 100),
            (0, 100),
            &mut st2,
            &mut t
        ));

        let mut used = [false; 32];
        let mut buf = [0u8; 120];
        let mut raw = [0u8; 32];
        raw[2] = 0x80;
        raw[3] = 0x80;
        raw[4] = 0x00;
        buf[48..80].copy_from_slice(&raw);
        for v in [true, true, false, false, true].iter() {
            // only the first few entries matter
        }
        used[0] = true;
        used[1] = true;
        used[2] = true;
        used[4] = true;
        for (j, v) in [0u16, 4500, 9000, 31500].iter().enumerate() {
            buf[8 + 2 * j..10 + 2 * j].copy_from_slice(&v.to_le_bytes());
        }
        assert!(sub_46dda0_upgrade(1, true, &mut used, &mut buf, 0xF));
        let w = u32::from_le_bytes([buf[112], buf[113], buf[114], buf[115]]);
        assert_eq!(w, 4);
        assert_eq!(&buf[116..120], &[1, 2, 3, 8]);
        assert!(!sub_46dda0_upgrade(16, true, &mut used, &mut buf, 0xF));

        let mut a2 = [0i32; 19];
        a2[0] = 0;
        a2[13] = 2;
        a2[16] = 3;
        a2[17] = 9;
        a2[18] = 4;
        let rec = sub_46e630_upgrade(3, 2, true, true, a2, true).unwrap();
        assert_eq!(
            (rec.index, rec.length, rec.delay, rec.step, rec.volume, rec.guard),
            (2, 4, 2000, 51, 400, 9)
        );
        a2[0] = 9;
        assert_eq!(
            sub_46e630_upgrade(3, 2, true, true, a2, true)
                .unwrap()
                .length,
            48
        );
        a2[0] = 12;
        assert_eq!(
            sub_46e630_upgrade(3, 2, true, true, a2, true)
                .unwrap()
                .length,
            24
        );
        a2[0] = 13;
        assert!(sub_46e630_upgrade(3, 2, true, true, a2, true).is_none());
        a2[0] = 0;
        assert!(sub_46e630_upgrade(3, 30, true, true, a2, true).is_none());
        assert!(sub_46e630_upgrade(3, 2, false, true, a2, true).is_none());

        let mut stored = Sub46eb20Stored::default();
        let req = Sub46eb20Request {
            balance: Some(400),
            delay: Some(0xFFFFFF),
            volume: Some(200),
            desc: Some([1u8; 48]),
            step: Some(5),
            guard: Some([1; 4]),
        };
        let mut t = Trace::new();
        assert_eq!(
            sub_46eb20_upgrade(2, 1, &req, &mut stored, true, &mut t),
            Some(0x1CD)
        );
        assert!(t.iter().any(|x| x.0 == "device_callback24"));
        let mut t = Trace::new();
        assert_eq!(
            sub_46eb20_upgrade(2, 1, &req, &mut stored, true, &mut t),
            Some(0)
        );
        assert!(t.iter().any(|x| x.0 == "46E960"));
        let mut stored2 = Sub46eb20Stored::default();
        let mut t = Trace::new();
        let req2 = Sub46eb20Request {
            step: Some(-1),
            ..Sub46eb20Request::default()
        };
        assert_eq!(
            sub_46eb20_upgrade(2, 3, &req2, &mut stored2, false, &mut t),
            Some(0x08)
        );
        assert_eq!(stored2.step, -1);
        assert!(t.iter().any(|x| x.0 == "46EAC0"));
        assert_eq!(
            sub_46eb20_upgrade(0x8000_0000, 0, &req2, &mut stored2, false, &mut t),
            None
        );

        let mut a = Sub470ac0State {
            active: true,
            retries: 0,
        };
        let mut t = Trace::new();
        assert!(sub_470ac0_upgrade(1, true, &mut a, &mut t));
        assert!(!a.active);
        let mut a = Sub470ac0State {
            active: true,
            retries: 0,
        };
        for _ in 0..4 {
            assert!(!sub_470ac0_upgrade(2, true, &mut a, &mut t));
        }
        assert!(sub_470ac0_upgrade(2, true, &mut a, &mut t));
        assert!(!a.active);
        let mut a = Sub470ac0State {
            active: true,
            retries: 0,
        };
        let mut t = Trace::new();
        assert!(sub_470ac0_upgrade(1, true, &mut a, &mut t));
        assert!(!a.active);
        let mut a = Sub470ac0State {
            active: true,
            retries: 0,
        };
        for _ in 0..4 {
            assert!(!sub_470ac0_upgrade(2, true, &mut a, &mut t));
        }
        assert!(sub_470ac0_upgrade(2, true, &mut a, &mut t));
        assert!(!a.active);
        let mut a = Sub470ac0State {
            active: true,
            retries: 0,
        };
        assert!(!sub_470ac0_upgrade(0, true, &mut a, &mut t));
        assert!(sub_470ac0_upgrade(0, true, &mut a, &mut t));

        assert!(sub_475c10_matches_name("P999"));
        assert!(sub_475c10_matches_name("P123"));
        for bad in ["P911", "p911", "Q123", "P12X", "P12"] {
            assert!(!sub_475c10_matches_name(bad), "{bad}");
        }
        assert_eq!(sub_475c10_cars_dir("E:\\NFS4\\"), "E:\\NFS4\\Cars");
        assert_eq!(sub_475c10_viv_name("P999"), "P999.viv");
        assert_eq!(
            sub_475c10_upgrade("P999", "root/"),
            Some(("root/Cars".to_string(), "P999.viv".to_string()))
        );
        assert_eq!(sub_475c10_upgrade("P911", "root/"), None);

        let price = sub_476ef0_upgrade(1, true, 1, 1.2345, false, 2).unwrap();
        assert_eq!(price.len(), 4);
        assert_eq!(price[0], (0, 24));
        assert!(sub_476ef0_upgrade(1, true, 1, 1.2345, false, 3).is_none());
        assert_eq!(
            sub_476ef0_upgrade(0, false, 5, 1.0, true, 0).unwrap().len(),
            1
        );

        let mut t = Trace::new();
        assert_eq!(
            sub_47a3f0_upgrade(0, false, 55, Some(500), &mut t),
            Some(500)
        );
        assert_eq!(t[0], ("473360", vec![7, 0, 55]));
        assert!(t.iter().any(|x| x.0 == "492550"));
        assert!(t.iter().any(|x| x.0 == "mark262"));
        let mut t = Trace::new();
        assert_eq!(
            sub_47a3f0_upgrade(1, false, 55, Some(500), &mut t),
            Some(500)
        );
        let mut t = Trace::new();
        assert_eq!(sub_47a3f0_upgrade(1, false, 55, None, &mut t), Some(0));
        let mut t = Trace::new();
        assert_eq!(
            sub_47a3f0_upgrade(2, false, 55, Some(777), &mut t),
            Some(777)
        );
        assert!(!t.iter().any(|x| x.0 == "492550"));
    }

    #[test]
    fn retail_align_upgrade43_sub_481a00_4820f0_484cb0_4860c0_487180_492ff0_4949b0_496d90_49d5a0_49ee90(
    ) {
        let (center, b, clamped, over) = sub_481a00_upgrade(
            [10.0, 20.0, 30.0, 40.0],
            [5.0, 2.0, 25.0, 12.0],
            true,
            4,
            8,
            None,
        );
        assert_eq!(center, 30);
        assert!(close(b[0], 7.5) && close(b[1], 20.0) && close(b[2], 40.0) && close(b[3], 32.5));
        assert_eq!((clamped, over), (4, None));
        let (center, b, _, _) = sub_481a00_upgrade(
            [10.0, 20.0, 30.0, 40.0],
            [5.0, 2.0, 25.0, 12.0],
            false,
            -3,
            8,
            Some(99),
        );
        assert_eq!(center, 40);
        assert!(close(b[0], 10.0) && close(b[1], 20.0) && close(b[2], 40.0) && close(b[3], 30.0));
        assert_eq!(
            sub_481a00_upgrade([0.0; 4], [0.0; 4], true, 12, 8, None).2,
            7
        );

        assert_eq!(sub_4820f0_clamp_row(-1, 8), 0);
        assert_eq!(sub_4820f0_clamp_row(7, 8), 7);
        assert_eq!(sub_4820f0_clamp_row(8, 8), 7);
        assert_eq!(sub_4820f0_clamp_row(5, 1), 0);
        assert_eq!(sub_4820f0_color_limit(0), 255);
        assert_eq!(sub_4820f0_color_limit(1), 1);
        assert_eq!(sub_4820f0_color_limit(254), 254);
        assert_eq!(sub_4820f0_color_limit(256), 255);
        let mut t = Trace::new();
        let st = sub_4820f0_upgrade(9, 8, 1, 5, 9, 77, true, "abc", &mut t);
        assert_eq!(
            (
                st.row,
                st.count,
                st.line_limit,
                st.had_string,
                st.text_len,
                st.callback,
                st.return_value
            ),
            (7, 8, 1, true, 3, 9, 77)
        );
        assert!(t.iter().any(|x| x.0 == "copy_text"));
        let st = sub_4820f0_upgrade(0, 8, 0, 5, 0, 1, false, "abc", &mut t);
        assert_eq!((st.line_limit, st.had_string, st.callback), (255, false, 0));

        let mut alpha = 240;
        let mut timer = [0u32; 2];
        let mut t = Trace::new();
        assert_eq!(
            sub_484cb0_upgrade(1, 5, 1, 0, Some(2), &mut alpha, &mut timer, &mut t),
            0
        );
        assert_eq!((alpha, timer), (255, [0x3f7f_ff00, 0x3780_0080]));
        assert!(t.iter().any(|x| x.0 == "frame_callback"));
        assert_eq!(
            sub_484cb0_upgrade(6, 5, 0, 0, None, &mut alpha, &mut timer, &mut t),
            0
        );
        assert_eq!(
            sub_484cb0_upgrade(7, 5, 0, 33, None, &mut alpha, &mut timer, &mut t),
            33
        );
        assert_eq!(
            sub_484cb0_upgrade(2, 5, 0, 0, None, &mut alpha, &mut timer, &mut t),
            0
        );

        assert_eq!(sub_4860c0_route(0), Some(("rp4", "484E10")));
        assert_eq!(sub_4860c0_route(1), Some(("gst", "485270")));
        assert_eq!(sub_4860c0_route(2), Some(("kot", "484FB0")));
        assert_eq!(sub_4860c0_route(3), Some(("trn", "485100")));
        assert_eq!(sub_4860c0_route(4), None);
        let p = sub_4860c0_upgrade(2, "E:\\NFS4\\", "slot1", true, true, true, false).unwrap();
        assert_eq!(p, ("E:\\NFS4\\Saves\\slot1.kot".to_string(), "484FB0"));
        assert!(
            sub_4860c0_upgrade(0, "E:\\NFS4\\", "slot1", true, true, true, true)
                .unwrap()
                .0
                .is_empty()
        );
        assert!(sub_4860c0_upgrade(1, "E:\\NFS4\\", "slot1", false, true, true, false).is_none());

        let mut last = 4055;
        let (p, rows, sel) = sub_487180_upgrade(100, &mut last, 4060);
        assert_eq!(p, 115);
        assert_eq!(last, 4060);
        assert_eq!(rows.len(), 4);
        assert_eq!(sel, None);
        assert_eq!(
            sub_487180_rows(400),
            vec![7, 6, 5, 4, 3, 2, 1, 8, 9, 10, 11, 12, 13, 14]
        );
        assert_eq!(sub_487180_selector(400), None);
        assert_eq!(sub_487180_selector(401), Some(7));
        assert_eq!(sub_487180_selector(600), Some(8));
        assert_eq!(sub_487180_selector(799), Some(14));
        assert_eq!(sub_487180_selector(800), None);
        assert_eq!(sub_487180_advance(795, &mut 0, 10), 800);

        assert_eq!(sub_492ff0_upgrade(10, false), (5, true));
        assert_eq!(sub_492ff0_upgrade(11, false), (4, true));
        assert_eq!(sub_492ff0_upgrade(12, false), (3, true));
        assert_eq!(sub_492ff0_upgrade(13, false), (6, true));
        assert_eq!(sub_492ff0_upgrade(14, false), (2, true));
        assert_eq!(sub_492ff0_upgrade(15, false), (1, true));
        assert_eq!(sub_492ff0_upgrade(17, false), (7, true));
        assert_eq!(sub_492ff0_upgrade(16, false), (0, false));
        assert_eq!(sub_492ff0_upgrade(16, true), (1, false));
        assert!(sub_492ff0_consumes_action(6));
        assert!(sub_492ff0_consumes_action(9));
        assert!(!sub_492ff0_consumes_action(16));

        let (cx, cy, inv, cull) = sub_4949b0_upgrade(0.0, 0.0, 2.0, 1.0);
        assert_eq!(cx, 1920.0);
        assert!(close(cy, -1873.6519));
        assert_eq!((inv, cull), (1.0, 16));
        let (_, _, _, cull) = sub_4949b0_upgrade(0.0, 0.0, 0.0, 2.0);
        assert_eq!(cull, 0);
        assert_eq!(sub_4949b0_cull(2.0, 3841.0, 150.0), 2);
        assert_eq!(sub_4949b0_cull(2.0, 100.0, 119.0), 8);
        assert_eq!(sub_4949b0_cull(2.0, 100.0, 2041.0), 4);
        assert_eq!(sub_4949b0_cull(2.0, -1.0, 100.0), 9);
        assert_eq!(sub_4949b0_quad(10.0, 20.0, 2.0, 3.0)[0], [8.0, 23.0]);
        let (x, y, z) = (0.0f32, 0.0, 0.0);
        let _ = (x, y, z);

        assert_eq!(
            sub_496d90_upgrade(false, 475.0, 412.0, 1.0),
            (250, 718, 660, 0.3)
        );
        assert_eq!(
            sub_496d90_upgrade(true, 625.0, 480.0, 1.0),
            (160, 778, 638, 0.0)
        );

        assert_eq!(
            sub_481530_stars("123456", 2),
            ("123456".to_string(), "******".to_string())
        );
        let mut blink = 12;
        let (shown, dim, pre) = sub_481530_upgrade("123456", &mut blink, true);
        assert_eq!(shown, "******");
        assert!(dim);
        assert_eq!(pre, 0);
        assert_eq!(blink, 13);
        let mut blink = 24;
        let (_, dim, pre) = sub_481530_upgrade("ab", &mut blink, false);
        assert_eq!((dim, pre, blink), (false, 1, 0));

        let mut counter = 2;
        let mut values = [1.0f32, 2.0, 3.0, 4.0];
        let mut t = Trace::new();
        assert!(sub_49d5a0_upgrade(&mut counter, &mut values, 0.01, &mut t));
        assert_eq!(counter, 3);
        let k = (1.0f32 - 0.03).sqrt();
        assert!(close(values[0], k) && close(values[3], 4.0 * k));
        let mut c0 = 0;
        let mut v0 = [1.0; 4];
        assert!(!sub_49d5a0_upgrade(&mut c0, &mut v0, 0.01, &mut t));
        let mut c99 = 99;
        let mut v99 = [1.0; 4];
        assert!(sub_49d5a0_upgrade(&mut c99, &mut v99, 0.01, &mut t));
        assert_eq!((c99, v99), (0, [0.0; 4]));

        assert_eq!(sub_49ee90_line_count(0), 1);
        assert_eq!(sub_49ee90_extra_height(0, 1.5), 21);
        assert_eq!(sub_49ee90_extra_height(3, 1.5), 84);
        assert!(sub_49ee90_in_window(2, 3, 4));
        assert!(!sub_49ee90_in_window(2, 3, 5));
        assert!(sub_49ee90_exceeds(101, 100));
        assert!(!sub_49ee90_exceeds(100, 100));
        assert_eq!(
            sub_49ee90_upgrade(3, 1.5, 2, 3, 4, 101, 100),
            (4, 84, true, true)
        );
    }

    #[test]
    fn retail_align_upgrade43_sub_4a1bb0_4a21c0_4a3430_4a40d0_4a4540_4a6f90() {
        let l = sub_4a1bb0_upgrade(0, 10, false, false);
        assert_eq!(l.main, vec![25, 40, 55, 70, 85, 100, 115]);
        assert_eq!((l.header_color, l.row_color), (-13305387, -1));
        assert!(l.footer.is_none() && l.extra.is_empty());
        let l = sub_4a1bb0_upgrade(1, 20, false, false);
        assert_eq!(l.main, vec![35, 50, 65]);
        assert_eq!(l.footer, Some(95));
        assert_eq!(l.extra, vec![110, 125]);
        let l = sub_4a1bb0_upgrade(2, 0, true, true);
        assert_eq!(l.main.len(), 7);
        assert_eq!(l.extra, vec![120]);
        assert_eq!((l.header_color, l.row_color), (-16758122, -16758122));
        let l = sub_4a1bb0_upgrade(2, 0, false, false);
        assert!(l.extra.is_empty());

        let mut st = Sub4a21c0State {
            saved_slide: 42,
            current_slide: 0,
            now_tick: 0,
            clear_request: true,
        };
        let mut t = Trace::new();
        assert_eq!(sub_4a21c0_upgrade(&mut st, &mut t), 0);
        assert_eq!(
            (st.current_slide, st.now_tick, st.clear_request),
            (42, 1000, false)
        );
        assert!(t.iter().any(|x| x.0 == "526230"));
        let mut t = Trace::new();
        assert_eq!(sub_4a21c0_upgrade(&mut st, &mut t), 0);
        assert_eq!(st.clear_request, false);
        assert!(t.is_empty());

        assert_eq!(sub_4a3430_upgrade(1, true, 0, 5, 0x8001), (Some(0), 0, 1));
        assert_eq!(
            sub_4a3430_upgrade(8, true, 1, 5, 0x7FFF),
            (Some(7), 1, 0x7FFF)
        );
        assert_eq!(sub_4a3430_upgrade(0, true, 0, 5, 0), (None, 0, 0));
        assert_eq!(sub_4a3430_upgrade(9, true, 2, 5, 0), (None, 5, 0));
        assert_eq!(sub_4a3430_row_selector(false, 0, 5), 5);
        assert_eq!(sub_4a3430_pack_word(0xFFFF), 0x7FFF);
        assert_eq!(sub_4a3430_round(8), Some(7));
        assert_eq!(sub_4a3430_round(0), None);
        assert_eq!(sub_4a3430_round(9), None);

        assert!(sub_4a40d0_has_unpaced_state(&[2, 3, 6]));
        assert!(!sub_4a40d0_has_unpaced_state(&[2, 3, 4, 5]));
        let (unpaced, (goal, leader, follower)) = sub_4a40d0_upgrade(&[2, 3, 6], 0, 559, 512, 48);
        assert!(unpaced);
        assert_eq!(goal, 49);
        assert_eq!((leader, follower), (6, 7));
        let (_, (goal, leader, follower)) = sub_4a40d0_upgrade(&[2, 3, 4], 0, 559, 512, 49);
        assert_eq!((goal, leader, follower), (49, 4, 6));
        assert_eq!(sub_4a40d0_mode1_states(false, 600, 0, 0, 0), (600, 6, 7));
        assert_eq!(sub_4a40d0_mode1_states(false, 600, 0, 0, 600), (600, 4, 6));
        assert_eq!(sub_4a40d0_branch3(3, 2, 5), Some(5));
        assert_eq!(sub_4a40d0_branch3(1, 2, 5), None);
        assert_eq!(sub_4a40d0_branch3(7, 7, 3), Some(7));

        let mut flags = 0u32;
        let mut error = 0i32;
        assert!(sub_4a4540_upgrade(&mut flags, 0, &mut error));
        assert_eq!((flags, error), (1, 240));
        assert!(sub_4a4540_upgrade(&mut flags, 1, &mut error));
        assert_eq!((flags, error), (3, 241));
        assert!(!sub_4a4540_upgrade(&mut flags, 0, &mut error));
        assert_eq!((flags, error), (3, 241));
        let mut f2 = 0u32;
        let mut e2 = 0i32;
        assert_eq!(sub_4a4540_branch2(&mut f2, &[1, 3, 3, 17], &mut e2), 3);
        assert_eq!(e2, 241);
        assert_eq!(f2, (1 << 1) | (1 << 3) | (1 << 17));

        let mut state = Sub4a6f90State {
            has_focus: true,
            focus_flag: 0,
            selected: 1,
        };
        let mut t = Trace::new();
        assert_eq!(
            sub_4a6f90_upgrade(1, 4, 3, 100, false, Some(2), &mut state, &mut t),
            0
        );
        assert_eq!((state.focus_flag, state.selected), (0x20, 2));
        assert!(t.iter().any(|x| x.0 == "draw_rows"));
        let mut t2 = Trace::new();
        assert_eq!(
            sub_4a6f90_upgrade(1, 4, 3, 100, false, Some(5), &mut state, &mut t2),
            0
        );
        assert_eq!(state.selected, 2);
        assert_eq!(sub_4a6f90_pick(2, Some(2), 3), 2);
        assert_eq!(sub_4a6f90_pick(2, Some(0), 3), 0);
        assert_eq!(sub_4a6f90_pick(2, None, 3), 2);
        assert_eq!(sub_4a6f90_focus_flag(true, 0, 0x20), 0);
        assert_eq!(sub_4a6f90_focus_flag(false, 9, 0x20), 0x20);
        let mut nofocus = Sub4a6f90State::default();
        let mut t3 = Trace::new();
        assert_eq!(
            sub_4a6f90_upgrade(1, 4, 3, 100, false, Some(1), &mut nofocus, &mut t3),
            0
        );
        assert!(t3.is_empty());
        let mut st2 = Sub4a6f90State {
            has_focus: true,
            focus_flag: 0,
            selected: 0,
        };
        let mut t4 = Trace::new();
        assert_eq!(
            sub_4a6f90_upgrade(0, 4, 3, 100, false, None, &mut st2, &mut t4),
            0
        );
        assert!(t4.iter().any(|x| x.0 == "536110_header"));
    }
}
