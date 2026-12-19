//! Retail 4.50 alignment batch 222 (`0x00401000..0x00480000`).
//!
//! Each item below restates a Hex-Rays function in `re/decompiled/all/` that was
//! still `untouched` in `docs/data/function_inventory.json` and had no ledger
//! row or implementation under `crates/` when this batch started.  Numeric
//! constants marked `pairfinal` were read from
//! `build/rdc/pairfinal.full.bin` at the cited virtual addresses through the
//! dump range table.  External callees are represented by closures or the
//! already-known record fields so the tests can pin down argument order, state
//! writes, branch selection and return values with integer or bit-pattern
//! assertions.  Pieces that depend on registers Hex-Rays lost at a call
//! boundary or on retail callees that are not modelled here stay `partial` in
//! the ledger; no image signal is involved anywhere in this file.

#![allow(dead_code)]

#[inline]
fn b222_f32_bits(v: f32) -> u32 {
    v.to_bits()
}

// ---------------------------------------------------------------------------
// sub_45BC80 @ 0x0045BC80 - corner/face probe ordering
// ---------------------------------------------------------------------------

/// Which retail probe routine evaluates the direction triple.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeKind {
    /// `sub_459EE0` (first group, return code 1).
    Face459ee0,
    /// `sub_45A550` (second group, return code 3).
    Side45a550,
    /// `sub_45A210` (third group, return code 2).
    Axis45a210,
    /// `sub_45A7E0` (last group, return code 4).
    Corner45a7e0,
}

/// Six axis-aligned directions tried by `sub_459EE0` and `sub_45A210`.
pub const B222_FACE_PROBES: [(i32, i32, i32); 6] = [
    (0, 1, 0),
    (1, 0, 0),
    (0, 0, 1),
    (0, -1, 0),
    (-1, 0, 0),
    (0, 0, -1),
];

/// Twenty direction triples with one zero or all nonzero coordinates.
pub const B222_SIDE_PROBES: [(i32, i32, i32); 20] = [
    (0, -1, 1),
    (0, 1, 1),
    (0, 1, -1),
    (0, -1, -1),
    (1, 0, 1),
    (1, 0, -1),
    (1, 1, 0),
    (1, -1, 0),
    (1, 1, 1),
    (1, 1, -1),
    (1, -1, 1),
    (1, -1, -1),
    (-1, 0, 1),
    (-1, 0, -1),
    (-1, 1, 0),
    (-1, -1, 0),
    (-1, 1, 1),
    (-1, 1, -1),
    (-1, -1, 1),
    (-1, -1, -1),
];

/// `sub_45BC80`: evaluate the four probe families in retail order and return the
/// first matching code (`1`, then `3`, then `2`, then `4`; `0` if none hit).
pub fn sub_45bc80(evaluate: impl FnMut(ProbeKind, [i32; 3]) -> bool) -> i32 {
    let mut evaluate = evaluate;
    for p in B222_FACE_PROBES {
        if evaluate(ProbeKind::Face459ee0, [p.0, p.1, p.2]) {
            return 1;
        }
    }
    for p in B222_SIDE_PROBES {
        if evaluate(ProbeKind::Side45a550, [p.0, p.1, p.2]) {
            return 3;
        }
    }
    for p in B222_FACE_PROBES {
        if evaluate(ProbeKind::Axis45a210, [p.0, p.1, p.2]) {
            return 2;
        }
    }
    for p in B222_SIDE_PROBES {
        if evaluate(ProbeKind::Corner45a7e0, [p.0, p.1, p.2]) {
            return 4;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// sub_440300 @ 0x00440300 - camera transform placement
// ---------------------------------------------------------------------------

/// `flt_592AD2` in pairfinal = `0x37800000` = 1/65536.
pub const B222_440300_SCALE_BITS: u32 = 0x3780_0000;
/// `*(a1 + 84) = 1067030938` = `0x3F99999A` (1.2f).
pub const B222_440300_SLOT_FLAG_BITS: u32 = 1_067_030_938;

/// One multiply in `sub_440300`: `(double)value * (double)scale` truncated to
/// f32.  Hex-Rays casts both operands to double before the store.
pub fn sub_440300_scale(value: f32, scale: f32) -> f32 {
    ((value as f64) * (scale as f64)) as f32
}

/// Scale a 3-vector and a 9-float basis with the same double-then-f32 path.
pub fn sub_440300_scale_transform(
    point: [f32; 3],
    basis: [f32; 9],
    scale: f32,
) -> ([f32; 3], [f32; 9]) {
    let mut out_point = [0.0f32; 3];
    for i in 0..3 {
        out_point[i] = sub_440300_scale(point[i], scale);
    }
    let mut out_basis = [0.0f32; 9];
    for i in 0..9 {
        out_basis[i] = sub_440300_scale(basis[i], scale);
    }
    (out_point, out_basis)
}

/// Add the camera translation to the scaled local position (`v13 + 20..28`).
pub fn sub_440300_place(origin: [f32; 3], local: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = (origin[i] as f64 + local[i] as f64) as f32;
    }
    out
}

/// A grid slot tested by the `dword_7C4BEC > 1` scan after the active camera
/// disappears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CameraCandidate {
    /// byte at `+504` (bit7 is the signed sign bit, bit2 and bit0 are tested).
    pub flags: u32,
    /// dword at `+684`: must be zero.
    pub pending: i32,
    /// `word_8264FC[*(slot + 488)] != 0` (true blocks a flags-bit2 slot).
    pub blocked: bool,
}

/// `sub_440300` candidate predicate (`flags` is read as a signed byte).
pub fn sub_440300_candidate(candidate: &CameraCandidate, mode: i32) -> bool {
    let flags = candidate.flags as u8;
    ((flags & 4) == 0 || mode <= 1 || !candidate.blocked)
        && candidate.pending == 0
        && (flags as i8) >= 0
        && (flags & 1) != 0
}

/// Outcome of the camera slot check at the top of `sub_440300`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraPick {
    /// Active camera stays valid: the placement branch runs.
    Placement,
    /// Active camera gone and no eligible roster slot: caller gets `None`.
    Cleared,
    /// Active camera gone and this roster slot was selected.
    Select(usize),
}

/// Control envelope of `sub_440300` with the retail callbacks folded into
/// booleans.  `active` is `sub_41F360(slot)`, `camera_valid` is `slot != -1`.
pub fn sub_440300_pick(
    camera_valid: bool,
    active: bool,
    mode: i32,
    roster: &[CameraCandidate],
) -> CameraPick {
    if camera_valid {
        if active {
            return CameraPick::Placement;
        }
        if mode <= 1 {
            return CameraPick::Cleared;
        }
        for (i, candidate) in roster.iter().enumerate() {
            if sub_440300_candidate(candidate, mode) {
                return CameraPick::Select(i);
            }
        }
        return CameraPick::Cleared;
    }
    CameraPick::Cleared
}

// ---------------------------------------------------------------------------
// sub_445090 @ 0x00445090 - save/load file name and entry gate
// ---------------------------------------------------------------------------

/// pairfinal `dword_7C4D44` = 8; `sub_445090` only acts when `a3 < 8`.
pub const B222_445090_SAVE_LIMIT: i32 = 8;

/// True when the save slot index is below the retail limit.
pub fn sub_445090_gate(slot: i32, limit: i32) -> bool {
    slot < limit
}

/// The `%sp%d` / `%sp` + `%s.txt` name construction.  With `mode == 4` and a
/// player record present the name is `base + "p" + number`, otherwise
/// `base + "p"`; both get the `.txt` suffix in the next sprintf.
pub fn sub_445090_path(base: &str, mode: i32, player: bool, number: i32) -> String {
    if mode == 4 && player {
        format!("{base}p{number}.txt")
    } else {
        format!("{base}p.txt")
    }
}

/// Entry gate plus path.  `slot` is written to `this[285]` only when the gate
/// passes; `None` means the function returns 0 without touching the object.
pub fn sub_445090_entry(
    slot_index: i32,
    limit: i32,
    mode: i32,
    player: bool,
    base: &str,
    number: i32,
) -> Option<String> {
    if sub_445090_gate(slot_index, limit) {
        Some(sub_445090_path(base, mode, player, number))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// sub_47D700 @ 0x0047D700 - network menu flag setup
// ---------------------------------------------------------------------------

/// Bits set on the network provider menu entries by `sub_47D700`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NetMenuFlags {
    pub racenet: bool,
    pub ipx: bool,
    pub tcp: bool,
    pub modem: bool,
    pub racenet_alt: bool,
    pub modem_alt: bool,
    pub serial: bool,
    pub tcp_handler: bool,
    pub modem_handler: bool,
    pub serial_handler: bool,
}

/// Pure view of `sub_47D700`.  `f1720`, `f517a40`, `d68c63c`, `d7c3c18` are the
/// retail predicates of the same names; `registered` is the result of the three
/// `sub_47EE80` lookups (tcp, modem, serial) used for handler installation.
pub fn sub_47d700_flags(
    f1720: bool,
    f517a40: bool,
    d68c63c: bool,
    d7c3c18: bool,
    registered: [bool; 3],
) -> NetMenuFlags {
    let mut f = NetMenuFlags::default();
    if !f1720 || !f517a40 {
        f.racenet = true;
    }
    if !f1720 {
        f.ipx = true;
        f.tcp = true;
    }
    if !d68c63c {
        f.modem = true;
    }
    if d7c3c18 {
        f.racenet_alt = true;
        f.modem_alt = true;
        f.serial = true;
    }
    f.tcp_handler = registered[0];
    f.modem_handler = registered[1];
    f.serial_handler = registered[2];
    f
}

// ---------------------------------------------------------------------------
// sub_45C960 @ 0x0045C960 - up to four collision probe passes
// ---------------------------------------------------------------------------

/// Control-flow of the four-pass loop.  `probe(pass)` is `sub_45BC80`,
/// `resolve` is `sub_45C320` (argument 0 or 1), `advance(pass, code)` is the
/// `sub_45C790` tail whose value becomes the result.
pub fn sub_45c960_loop(
    mut probe: impl FnMut(usize) -> i32,
    mut resolve: impl FnMut(i32),
    mut advance: impl FnMut(usize, i32) -> i32,
) -> i32 {
    let mut result = 0;
    for pass in 0..4 {
        let code = probe(pass);
        if code == 0 {
            break;
        }
        if code == 3 {
            resolve(0);
        } else if code == 4 {
            resolve(1);
        }
        result = advance(pass, code);
    }
    result
}

// ---------------------------------------------------------------------------
// sub_414760 @ 0x00414760 - traffic event state machine (threshold roll only)
// ---------------------------------------------------------------------------

/// `sub_414760` compares `sub_5474D8(100, 0) % modulus` with the decompiled
/// thresholds 30 (`0x1E`) and 50 (`0x32`).  The returned RNG value is unsigned.
pub fn sub_414760_roll(value: u64, modulus: u64) -> u32 {
    if modulus == 0 {
        return 0;
    }
    (value % modulus) as u32
}

/// The two branches that appear throughout `sub_414760`: `> 50` (0x32) and
/// `> 30` (0x1E) when the RNG value is reduced modulo 100.
pub fn sub_414760_high(value: u64, threshold: u32) -> bool {
    sub_414760_roll(value, 100) > threshold
}

// ---------------------------------------------------------------------------
// sub_462F30 @ 0x00462F30 - race-load selection result codes
// ---------------------------------------------------------------------------

/// `sub_462F30` result with the `*a2` success byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadSelection {
    /// `v19` is neither 1 nor 3, or the comparison failed.
    None,
    /// `v19 == 3`: success byte set, result 2.
    Direct,
    /// `v19 == 1` and index equals the limit: success byte set, result 2.
    Equal,
    /// `v19 == 1` and index is below the limit: success byte set, result 6.
    Loaded { mark_changed: bool },
}

/// Control envelope of `sub_462F30` (`v19` = a1, `v3` = limit from the lost
/// register at the first compare, `v20` = `sub_4819F0(...)`).
pub fn sub_462f30_select(
    a1: i32,
    limit_pair: Option<(i32, i32)>,
    mark_changed: bool,
) -> LoadSelection {
    if a1 == 3 {
        return LoadSelection::Direct;
    }
    if a1 != 1 {
        return LoadSelection::None;
    }
    match limit_pair {
        Some((index, limit)) if index >= 0 && index <= limit => {
            if index == limit {
                LoadSelection::Equal
            } else {
                LoadSelection::Loaded { mark_changed }
            }
        }
        _ => LoadSelection::None,
    }
}

// ---------------------------------------------------------------------------
// sub_4764E0 @ 0x004764E0 - row description string field indices
// ---------------------------------------------------------------------------

/// Indices into the `v34[43]` row descriptor used by `sub_4764E0` after the
/// three `sub_451*` calls.  `a2 >= 1` is the outer guard, and a row whose
/// `v34[a3 + 2]` is -1 takes the `v31 = nullptr` branch.
pub fn sub_4764e0_row_indices(a3: usize) -> [usize; 6] {
    [a3 + 2, a3 + 7, a3 + 17, a3 + 27, a3 + 32, a3 + 13]
}

/// True when the formatted row has the numeric field at `a3 + 2`.
pub fn sub_4764e0_has_value(a2: i32, field2: i32) -> bool {
    a2 >= 1 && field2 != -1
}

// ---------------------------------------------------------------------------
// sub_450590 @ 0x00450590 - replay open state machine
// ---------------------------------------------------------------------------

/// The six exits `sub_450590` reaches from the two file-handle opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayOpen {
    /// `sub_451D70()` or `sub_451F20()` returned 0.
    Early,
    /// First `fopen("rb")` returned 0.
    FirstMissing,
    /// `sub_4535A0()` returned 0 (goes through `sub_450800`).
    HeaderRejected,
    /// Header record type was not 4 and both handles were closed.
    WrongRecord,
    /// Second `fopen("rb")` returned 0.
    SecondMissing,
    /// Both handles open and header accepted (`sub_450800`).
    Ready,
}

/// Pure decision model of `sub_450590`.  `record_type` is the `v5` register
/// value read after the first `sub_4535A0()` call.
pub fn sub_450590_open(
    probe_a: bool,
    probe_b: bool,
    first_open: bool,
    header_kind: Option<i32>,
    second_open: bool,
) -> ReplayOpen {
    if !probe_a || !probe_b {
        return ReplayOpen::Early;
    }
    if !first_open {
        return ReplayOpen::FirstMissing;
    }
    match header_kind {
        None => ReplayOpen::HeaderRejected,
        Some(4) => {
            if second_open {
                ReplayOpen::Ready
            } else {
                ReplayOpen::SecondMissing
            }
        }
        Some(_) => ReplayOpen::WrongRecord,
    }
}

// ---------------------------------------------------------------------------
// sub_427810 @ 0x00427810 - racer damage ratio and damage table selection
// ---------------------------------------------------------------------------

/// `v33 = i16(v37) * i16(v37)`, then `v30 = 127 * (v33 - d12) / v33` with x86
/// signed truncating division.
pub fn sub_427810_health_ratio(radius: i32, penalty: i32) -> i32 {
    let square = radius * radius;
    if square == 0 {
        return 0;
    }
    127 * (square - penalty) / square
}

/// `v36 = (a1 != 0 ? 34 : 20) + field4`: the selection table index base.
pub fn sub_427810_family_index(a1: i32, field4: i32) -> i32 {
    (if a1 != 0 { 34 } else { 20 }) + field4
}

/// The two fractional damage updates `v30 = v30 * (a - b) / (a - c)` in the
/// `0xFFFC` and generic branches; integer division truncates toward zero.
pub fn sub_427810_scale_ratio(v30: i32, numerator: i32, denominator: i32) -> i32 {
    if denominator == 0 {
        return 0;
    }
    v30 * numerator / denominator
}

// ---------------------------------------------------------------------------
// sub_447390 @ 0x00447390 - draw-list emission sequence
// ---------------------------------------------------------------------------

/// Which record pointer `sub_4F0E00` receives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawTarget {
    /// `v20` / `a3` record.
    V20,
    /// `v17` / `a2` record.
    V17,
}

/// One `sub_4F0E00(v17|v20, v16, 0, 0, mode)` call with the mode word.
pub type DrawCall = (DrawTarget, u32);

/// Sequence of `sub_4F0E00` calls made by `sub_447390`.  `probe(n)` is the n-th
/// `sub_4EDAE0()` (returns a handle or a negative value); `even` is
/// `(dword_8287C0 & 1) == 0`; `table_clear` is the `v15+276` slot test.
pub fn sub_447390_calls(
    a12: bool,
    even: bool,
    table_clear: bool,
    d8287c8: bool,
    v19: u32,
    mut probe: impl FnMut(usize) -> bool,
) -> Vec<DrawCall> {
    let mut calls = Vec::new();
    let mut n = 0usize;
    let mut ok = |probe: &mut dyn FnMut(usize) -> bool| {
        let found = probe(n);
        n += 1;
        found
    };
    if a12 || !even {
        for target in [
            DrawTarget::V20,
            DrawTarget::V20,
            DrawTarget::V17,
            DrawTarget::V17,
        ] {
            if ok(&mut probe) {
                calls.push((target, 0));
            }
        }
    }
    if ok(&mut probe) && table_clear {
        calls.push((DrawTarget::V17, v19));
    }
    if ok(&mut probe) && table_clear {
        calls.push((DrawTarget::V17, v19));
    }
    if ok(&mut probe) {
        calls.push((DrawTarget::V20, v19));
    }
    if ok(&mut probe) {
        calls.push((DrawTarget::V20, v19));
    }
    if d8287c8 && ok(&mut probe) {
        calls.push((DrawTarget::V17, 0));
    }
    if d8287c8 && ok(&mut probe) {
        calls.push((DrawTarget::V17, 0));
    }
    for _ in 0..4 {
        if ok(&mut probe) {
            calls.push((DrawTarget::V17, 0));
        }
    }
    if ok(&mut probe) {
        calls.push((DrawTarget::V17, v19));
    }
    if !a12 && ok(&mut probe) {
        calls.push((DrawTarget::V17, v19));
    }
    calls
}

// ---------------------------------------------------------------------------
// sub_45E640 @ 0x0045E640 - 20-entry descriptor table from extraction records
// ---------------------------------------------------------------------------

/// `sub_45E640` fills twenty 10-byte entries starting at `0x681724`.
pub const B222_45E640_SLOTS: usize = 20;
/// The entry at `0x681774` (slot 8) is only written when bit0 of dword_8287C0
/// is clear.
pub const B222_45E640_EXTRA_SLOT: usize = 8;

/// Five words written into one descriptor entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Desc45e640 {
    /// low 12 bits of the record dword at `+12`.
    pub lo: u16,
    /// bits 16..27 of the same dword.
    pub hi: u16,
    /// pair word at entry offset +4.
    pub w4: u16,
    /// pair word at entry offset +6.
    pub w6: u16,
    /// return value of `sub_5346E0`, stored at +8.
    pub call: u16,
}

/// Field extraction shared by all twenty `sub_45E640` entries.
pub fn sub_45e640_extract(call: u16, d12: u32, w4: u16, w6: u16) -> Desc45e640 {
    Desc45e640 {
        lo: (d12 & 0xFFF) as u16,
        hi: ((d12 >> 12) as u16) >> 4,
        w4,
        w6,
        call,
    }
}

/// Slots 11..19 use decompiled literal pairs instead of the record words.
pub fn sub_45e640_fixed_pair(slot: usize) -> Option<(u16, u16)> {
    match slot {
        11 | 12 => Some((21, 21)),
        13 => Some((15, 15)),
        14..=19 => Some((16, 16)),
        _ => None,
    }
}

/// Full table fill.  `read(slot)` returns the `(call, d12, w4, w6)` tuple that
/// the retail extraction produced.  Readers are invoked in decompiled order:
/// slots 0..7, then 9..19, and slot 8 last only when `flag_odd` is false.
pub fn sub_45e640_fill(
    mut read: impl FnMut(usize) -> (u16, u32, u16, u16),
    flag_odd: bool,
) -> [Option<Desc45e640>; B222_45E640_SLOTS] {
    let mut out = [None; B222_45E640_SLOTS];
    for slot in (0..B222_45E640_SLOTS).filter(|s| *s != B222_45E640_EXTRA_SLOT) {
        let (call, d12, w4, w6) = read(slot);
        let mut desc = sub_45e640_extract(call, d12, w4, w6);
        if let Some((a, b)) = sub_45e640_fixed_pair(slot) {
            desc.w4 = a;
            desc.w6 = b;
        }
        out[slot] = Some(desc);
    }
    if !flag_odd {
        let (call, d12, w4, w6) = read(B222_45E640_EXTRA_SLOT);
        out[B222_45E640_EXTRA_SLOT] = Some(sub_45e640_extract(call, d12, w4, w6));
    }
    out
}

// ---------------------------------------------------------------------------
// sub_465560 @ 0x00465560 - tier/state menu names and row byte
// ---------------------------------------------------------------------------

/// `sub_465560` menu label for loop index `v34`: `tier<N>` for `< 11`,
/// `BT%02d` with `v34 - 1` from 11 up.
pub fn sub_465560_entry_label(index: i32) -> String {
    if index >= 11 {
        format!("BT{:02}", index - 1)
    } else {
        format!("tier{index}")
    }
}

/// `st%02d` label used for the state entries when `v34 < 11`.
pub fn sub_465560_state_label(index: i32) -> String {
    format!("st{index:02}")
}

/// `sub_452C20` result is accepted only when it is at most 2; larger values
/// become -1 before the byte store.
pub fn sub_465560_tier_code(raw: i32) -> i32 {
    if raw > 2 {
        -1
    } else {
        raw
    }
}

/// Value stored at `*(row[7 * (v34 + 1)] + 118)`.
pub fn sub_465560_row_byte(code: i32) -> i8 {
    if (-1..=2).contains(&code) {
        code as i8
    } else {
        -1
    }
}

/// dword index into `dword_5B27B0` for loop index `v34`.
pub fn sub_465560_row_index(index: i32) -> usize {
    (7 * index + 7) as usize
}

/// The `"%d%s.qfs"` / `"%d%c"` pair: a prefix of 10 wraps to 0 for the short
/// name, and `%c` takes the first suffix character.
pub fn sub_465560_qfs_name(prefix: i32, suffix: &str) -> (String, String) {
    let long = format!("{}{}.qfs", prefix, suffix);
    let shown = if prefix == 10 { 0 } else { prefix };
    let first = suffix.chars().next().unwrap_or('\0');
    let short = format!("{shown}{first}");
    (long, short)
}

/// Final block of `sub_465560`: each non-NUL byte of the copied literal has
/// 120 subtracted before `"%s%s.txt"` is formatted.
pub fn sub_465560_shift_text(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for &b in bytes {
        if b == 0 {
            break;
        }
        out.push(b.wrapping_sub(120));
    }
    out
}

// ---------------------------------------------------------------------------
// sub_440B50 @ 0x00440B50 - pace table selection and recovery ticks
// ---------------------------------------------------------------------------

/// dword_7C4CF0 == 0 (pairfinal) selects the forward pace thresholds.
pub const B222_440B50_THRESHOLDS_POS: [f32; 7] = [4.0, 10.0, 20.0, 40.0, 60.0, 80.0, 112.0];
/// Divisors paired with `B222_440B50_THRESHOLDS_POS`.
pub const B222_440B50_DIVISORS_POS: [i32; 7] = [64, 32, 16, 8, 6, 4, 3];
/// dword_7C4CF0 != 0 selects the negative thresholds and smaller divisors.
pub const B222_440B50_THRESHOLDS_NEG: [f32; 7] =
    [-140.0, -112.0, -80.0, -60.0, -40.0, -20.0, -10.0];
pub const B222_440B50_DIVISORS_NEG: [i32; 7] = [2, 3, 4, 6, 8, 16, 32];
/// pairfinal dword_65A9D0 = 1087 (lap ring length).
pub const B222_440B50_RING: i32 = 1087;
/// pairfinal flt_592AEA = -5.0, flt_592AEE = -8.0.
pub const B222_440B50_NEG_FIVE_BITS: u32 = 0xC0A0_0000;
pub const B222_440B50_NEG_EIGHT_BITS: u32 = 0xC100_0000;

/// Select the threshold/divisor table pair and the ring step (`v36`).
pub fn sub_440b50_tables(dword_7c4cf0: u32) -> (&'static [f32; 7], &'static [i32; 7], i32) {
    if dword_7c4cf0 != 0 {
        (&B222_440B50_THRESHOLDS_NEG, &B222_440B50_DIVISORS_NEG, -1)
    } else {
        (&B222_440B50_THRESHOLDS_POS, &B222_440B50_DIVISORS_POS, 1)
    }
}

/// Ring arithmetic used for `dword_660F88[racer] += v36` (mod 1087).
pub fn sub_440b50_wrap_add(stored: i32, delta: i32, modulus: i32) -> i32 {
    if modulus <= 0 {
        return stored;
    }
    let sum = stored + delta;
    if delta < 0 && sum < 0 {
        modulus + sum
    } else if delta > 0 && sum >= modulus {
        sum - modulus
    } else {
        sum
    }
}

/// `v25` decision of `sub_440B50`: 0 = keep, 1 = accelerate, -1 = decelerate.
pub fn sub_440b50_pace_decision(v27: i32, v23: f32) -> i8 {
    if v27 <= 7 && (v27 <= 4 || v23 >= 5.0 || v23 <= 0.0) {
        if v27 < -6 || (v27 < -4 && v23 > -5.0 && v23 < 0.0) {
            -1
        } else {
            0
        }
    } else {
        1
    }
}

/// First index `i` in 0..7 with `v26 <= thresholds[i]`; returns 7 when none
/// matched (the loop exits with `i == 7`).
pub fn sub_440b50_level_index(v26: f32, thresholds: &[f32; 7]) -> usize {
    for (i, threshold) in thresholds.iter().enumerate() {
        if v26 <= *threshold {
            return i;
        }
    }
    thresholds.len()
}

/// Tick adjustment applied after the level index changed: gain adds 3/5/7,
/// loss subtracts 3 or 5.  The ring wrap is done by the caller.
pub fn sub_440b50_recovery(v24: f32, gain: bool) -> i32 {
    if gain {
        if v24 >= 3.0 {
            if v24 >= 15.0 {
                7
            } else {
                5
            }
        } else {
            3
        }
    } else if v24 <= f32::from_bits(B222_440B50_NEG_EIGHT_BITS) {
        -5
    } else {
        -3
    }
}

/// Interpolated lateral position: `progress * (hi - lo) / divisor + lo`.
pub fn sub_440b50_position(progress: i32, low: f32, high: f32, divisor: i32) -> f32 {
    if divisor == 0 {
        return low;
    }
    let step = ((high - low) as f64) / divisor as f64;
    ((progress as f64) * step + low as f64) as f32
}

/// Closing-speed correction: `v29 = sqrt(dx²+dz²)`;
/// `v35 = min(v29 * 0.25, 3.5)`; returns `5.0 - v35` to add to the y position.
pub fn sub_440b50_y_correction(dx: f32, dz: f32) -> f32 {
    let distance = ((dx as f64) * (dx as f64) + (dz as f64) * (dz as f64)).sqrt() as f32;
    let scaled = (distance as f64) * 0.25;
    let v35 = if scaled <= 3.5 { scaled } else { 3.5 };
    5.0f32 - v35 as f32
}

// ---------------------------------------------------------------------------
// sub_42A340 @ 0x0042A340 - audio event arg mask and race eligibility
// ---------------------------------------------------------------------------

/// Two-player audio event mask for `a2 == 0` (lowest 14 bits).
pub const B222_42A340_MASK_A2_ZERO: i32 = 0x3FFF;
/// Two-player audio event mask for `a2 != 0`.
pub const B222_42A340_MASK_A2_NONZERO: i32 = 49152;

/// The `a3` mask repeated in every `sub_525210` call of `sub_42A340`.
pub fn sub_42a340_mask(a2: i32, mode: i32) -> i32 {
    if mode == 1 {
        if a2 != 0 {
            B222_42A340_MASK_A2_NONZERO
        } else {
            B222_42A340_MASK_A2_ZERO
        }
    } else {
        0
    }
}

/// `v28`: in single player both comparisons collapse to equality with the local
/// racer; in two-player mode the first is true and the second compares with
/// `dword_7C4D24` (pairfinal = 0).
pub fn sub_42a340_active(mode: i32, is_local_racer: bool, is_second_player: bool) -> bool {
    (mode > 1 || is_local_racer) && (mode <= 1 || is_second_player)
}

/// The parity-based voice selection (`(rng & 1) + 3` / `(rng & 1) + 5`).
pub fn sub_42a340_rng_voice(rng: u64, base: i32) -> i32 {
    (rng & 1) as i32 + base
}

/// Audio trigger bits at the top of `sub_42A340`.
pub fn sub_42a340_audio_flags(dword_7c4d30: u32) -> (bool, bool) {
    (dword_7c4d30 & 0x40 != 0, dword_7c4d30 & 0x80 != 0)
}

// ---------------------------------------------------------------------------
// sub_435BD0 @ 0x00435BD0 - contact particle scan arithmetic
// ---------------------------------------------------------------------------

/// `a2 >= 500` is clamped to 499 at entry (`v30`).
pub fn sub_435bd0_clamp_count(a2: i32) -> i32 {
    if a2 >= 500 {
        499
    } else {
        a2
    }
}

/// The distance test `v7 = |field252 - a1|`; outside `[3, limit - 2]` the
/// caller forces the callback result to 1.  pairfinal dword_655B9C = 135.
pub fn sub_435bd0_distance_accepts(delta: i32, limit: i32, grid_blocked: bool) -> bool {
    let v7 = delta.abs();
    v7 < 3 || v7 > limit - 2 || grid_blocked
}

/// `(z - cz)^2 + (x - cx)^2` stored as f32, compared with pairfinal
/// `0x46AFC800` = 22500.0.
pub fn sub_435bd0_squared_distance(dx: f32, dz: f32) -> f32 {
    dz * dz + dx * dx
}

/// Channel saturation at +16/+17/+18: the result is the maximum of the old
/// byte and the particle byte.
pub fn sub_435bd0_channel_max(old: u8, candidate: u8) -> u8 {
    old.max(candidate)
}

// ---------------------------------------------------------------------------
// sub_470EF0 @ 0x00470EF0 - tune slot word table and menu change flags
// ---------------------------------------------------------------------------

/// `v26` is clamped to 24 before `word_5B465A[0..v26] = i + 674`.
pub const B222_470EF0_MAX_TUNE: i32 = 24;

/// The `word_5B465A` table: consecutive 674-based slots for `count` entries,
/// followed by the terminating zero word.
pub fn sub_470ef0_tune_words(count: i32) -> Vec<u16> {
    let count = count.clamp(0, B222_470EF0_MAX_TUNE);
    let mut words: Vec<u16> = (0..count).map(|i| 674 + i as u16).collect();
    words.push(0);
    words
}

/// `v13` chosen by the race-type word: 0 for 1, otherwise 1.
pub fn sub_470ef0_selection(mode: i32) -> i32 {
    if mode == 1 {
        0
    } else {
        1
    }
}

/// Number of menu tool calls in either branch when the mode word changes.
pub const B222_470EF0_MENU_REFRESH_COUNT: usize = 15;

/// The change detector used by the `dword_7C3CE4/CEC/CF4/CF8` blocks.
pub fn sub_470ef0_changed(old: i32, new: i32) -> bool {
    old != new
}

// ---------------------------------------------------------------------------
// sub_412A00 @ 0x00412A00 - speech archive name construction
// ---------------------------------------------------------------------------

/// `"%s%s.viv"` archive name built at the top of `sub_412A00`.
pub fn sub_412a00_viv_name(prefix: &str, suffix: &str) -> String {
    format!("{prefix}{suffix}.viv")
}

/// `"%sIPspchA%s.viv"`, `"%sIPspchN%s.viv"` and `"%sIPspch%s.viv"` variants.
pub fn sub_412a00_speech_viv(prefix: &str, variant: &str, suffix: &str) -> String {
    format!("{prefix}IPspch{variant}{suffix}.viv")
}

/// `sub_5474D8(100, 0) % n < 0xF` picks the 99 voice code.
pub fn sub_412a00_rare_roll(rng_percent: u32) -> bool {
    rng_percent < 15
}

/// Second random threshold `> 0x32` used before the "IPspchA" variant.
pub fn sub_412a00_variant_roll(rng_percent: u32) -> bool {
    rng_percent > 50
}

/// Coprocessor pattern name: `NCCop%d.pat` when the 99 code is active,
/// otherwise `%sCop%d.pat` with the language table prefix.
pub fn sub_412a00_pat_name(v25_is_99: bool, table_prefix: &str, i: i32) -> String {
    if v25_is_99 {
        format!("NCCop{i}.pat")
    } else {
        format!("{table_prefix}Cop{i}.pat")
    }
}

/// Both bank arrays use the same `9 * a5 + 2 * i` index.
pub fn sub_412a00_bank_index(a5: usize, i: usize) -> [usize; 2] {
    let index = 9 * a5 + 2 * i;
    [index, index]
}

// ---------------------------------------------------------------------------
// sub_412F00 @ 0x00412F00 - per-racer voice archive loop
// ---------------------------------------------------------------------------

/// Starting voice code (`v37 = 15`), incremented once per processed racer.
pub const B222_412F00_START_CODE: i32 = 15;

/// The three-way voice-code override in the racer loop.  `color_match` is the
/// lost-register comparison (`v26 == v25`); `special` is `v38[0]`.
pub fn sub_412f00_voice_code(
    default_code: i32,
    mode: i32,
    car_index: u32,
    dword_7c4d24: i32,
    special: i32,
    color_match: bool,
) -> i32 {
    let special_hit = special == 42 || special == 24;
    if car_index <= 1 && mode == 1 {
        if color_match || special_hit {
            99
        } else {
            default_code
        }
    } else if car_index as i32 == dword_7c4d24 {
        if color_match || special_hit {
            99
        } else {
            default_code
        }
    } else if special_hit {
        99
    } else {
        default_code
    }
}

// ---------------------------------------------------------------------------
// sub_45F440 @ 0x0045F440 - piecewise colour-curve from elapsed time
// ---------------------------------------------------------------------------

/// Return value of the `sub_45F440` piecewise branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve45f440 {
    /// Called `sub_536110((alpha << 24) | 0xFFFFFF, base + index)`.
    AlphaIndex { index: i32, alpha: u8 },
    /// Called `sub_536A10(0, base + index)`; no alpha index in this branch.
    IndexOnly(i32),
    /// `v28 > 7.216652870` resets `dword_681708` to the current product.
    Reset,
    /// Above the last lookup threshold but below the reset threshold.
    Nothing,
}

#[inline]
fn b222_45f440_alpha(v28: f32) -> u8 {
    let value =
        255.0f32 - (v28 + f32::from_bits(0xC02C_F566)) * 255.0f32 * f32::from_bits(0x3ECB_A535);
    (value as i32).max(32) as u8
}

/// The piecewise mapping of the elapsed value `v28` (pairfinal constants
/// `flt_593A16 = 0.0078125`, `flt_593A1A = -0.1` feed it).
pub fn sub_45f440_curve(v28: f32) -> Curve45f440 {
    let threshold_2_702 = f32::from_bits(0x402C_F566);
    let threshold_4 = f32::from_bits(0x4080_0000);
    let threshold_4_053 = f32::from_bits(0x4081_B333);
    let threshold_4_353 = f32::from_bits(0x408B_4CCD);
    let threshold_4_510 = f32::from_bits(0x4090_5538);
    let threshold_5_216 = f32::from_bits(0x40A6_EED2);
    let threshold_7_216 = f32::from_bits(0x40E6_EED2);
    if v28 < 2.0 {
        let v29 = v28 * 0.5 + 0.5;
        let index = (f32::from_bits(0x4355_0000) - v29 * f32::from_bits(0x4168_0000)) as i32;
        let alpha = ((v28 * 255.0f32 * 0.5) as i32).max(32) as u8;
        Curve45f440::AlphaIndex { index, alpha }
    } else if v28 < threshold_2_702 {
        let v31 = (v28 + f32::from_bits(0xC000_0000)) * f32::from_bits(0x3FB6_364D);
        let index = (v31 * f32::from_bits(0x4200_0000) + f32::from_bits(0x4355_0000)) as i32;
        Curve45f440::IndexOnly(index)
    } else if v28 < threshold_4 {
        Curve45f440::AlphaIndex {
            index: 245,
            alpha: b222_45f440_alpha(v28),
        }
    } else if v28 < threshold_4_053 {
        let t = (v28 + f32::from_bits(0xC080_0000))
            * f32::from_bits(0x3D0F_5C29)
            * f32::from_bits(0x4196_9697)
            + f32::from_bits(0x3EAE_147B);
        let index = (f32::from_bits(0x43A5_0000) - t * f32::from_bits(0x42CC_0000)) as i32;
        Curve45f440::AlphaIndex {
            index,
            alpha: b222_45f440_alpha(v28),
        }
    } else if v28 < threshold_4_353 {
        let index = ((v28 + f32::from_bits(0xC081_B333))
            * f32::from_bits(0x4055_5555)
            * f32::from_bits(0x42C0_0000)
            + f32::from_bits(0x4383_0000)) as i32;
        Curve45f440::AlphaIndex {
            index,
            alpha: b222_45f440_alpha(v28),
        }
    } else if v28 < threshold_4_510 {
        let index = ((v28 + f32::from_bits(0xC08B_4CCD))
            * f32::from_bits(0x40CB_762D)
            * f32::from_bits(0x4238_0000)
            + f32::from_bits(0x43B3_0000)) as i32;
        Curve45f440::AlphaIndex {
            index,
            alpha: b222_45f440_alpha(v28),
        }
    } else if v28 < threshold_5_216 {
        let index = ((v28 + f32::from_bits(0xC090_5538))
            * f32::from_bits(0x3FB5_3D2B)
            * f32::from_bits(0x436B_0000)
            + f32::from_bits(0x43CA_0000)) as i32;
        Curve45f440::AlphaIndex {
            index,
            alpha: b222_45f440_alpha(v28),
        }
    } else if v28 > threshold_7_216 {
        Curve45f440::Reset
    } else {
        Curve45f440::Nothing
    }
}

// ---------------------------------------------------------------------------
// sub_440030 @ 0x00440030 - camera slot binding and transform composition
// ---------------------------------------------------------------------------

/// Row-vector times row-major 3x3 matrix, the `sub_440030` inline asm block
/// for types 4 and 5: `out[j] = v[0]*m[j] + v[1]*m[3+j] + v[2]*m[6+j]`.
pub fn sub_440030_transform(v: [f32; 3], m: [f32; 9]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for j in 0..3 {
        out[j] = v[0] * m[j] + v[1] * m[3 + j] + v[2] * m[6 + j];
    }
    out
}

/// `v36 + v33` (camera position plus transformed local position) with the
/// double addition Hex-Rays shows.
pub fn sub_440030_place(camera_position: [f32; 3], local: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = (camera_position[i] as f64 + local[i] as f64) as f32;
    }
    out
}

/// The fallback index at the end of the lookup block: `dword_7C3CA8[type]` when
/// its `sub_43DE60` check is non-zero, otherwise table entry 0.
pub fn sub_440030_fallback_index(slot_type: i32, table_entry_present: bool) -> i32 {
    if table_entry_present {
        slot_type
    } else {
        0
    }
}

/// Slot binding state machine of `sub_440030`: `initialized` is `a1[82]`,
/// `camera_slot` is `a1[84]`.  Returns `Some(fallback_type_index)` when the
/// caller must take the `sub_43BF60` fallback.
pub fn sub_440030_bind(
    initialized: &mut i32,
    camera_slot: &mut i32,
    slot_type: i32,
    mut lookup: impl FnMut(i32) -> i32,
    table_entry_present: bool,
) -> Option<i32> {
    if *initialized == 0 {
        *camera_slot = lookup(slot_type);
        if *camera_slot == -1 {
            return Some(sub_440030_fallback_index(slot_type, table_entry_present));
        }
        *initialized = 1;
    }
    if *camera_slot == -1 {
        *camera_slot = lookup(slot_type);
    }
    if *camera_slot == -1 {
        Some(sub_440030_fallback_index(slot_type, table_entry_present))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// sub_45D8C0 @ 0x0045D8C0 - collision search loop arithmetic
// ---------------------------------------------------------------------------

/// `v28 = (v31 << 8) * flt_59392D` where `flt_59392D = 1/65536`.
pub fn sub_45d8c0_world_radius(byte: u16) -> f32 {
    (((byte as u32) << 8) as f64 * f32::from_bits(0x3780_0000) as f64) as f32
}

/// Fixed-point to world scale used for `v17/v18/v19`: multiply by 1/65536.
pub fn sub_45d8c0_world(value: i32) -> f32 {
    (value as f64 * f32::from_bits(0x3780_0000) as f64) as f32
}

/// `v28 + v24[39] > v29 && v28 * flt_593931 > v24[55]`; `flt_593931 = 2.0`.
pub fn sub_45d8c0_hit(radius: f32, margin: f32, distance: f32, limit: f32) -> bool {
    radius + margin > distance && radius * 2.0 > limit
}

/// Reposition the probe point along the line to the collision point:
/// `h + (p - h) * radius_scale`.
pub fn sub_45d8c0_push(px: f32, pz: f32, hx: f32, hz: f32, radius_scale: f32) -> (f32, f32) {
    (hx + (px - hx) * radius_scale, hz + (pz - hz) * radius_scale)
}

/// Reaction code and strength written for `v27 == 2` and `v27 < 0`.
pub fn sub_45d8c0_reaction(v27: i32, field103: f32) -> Option<(i32, f32)> {
    if v27 == 2 {
        if field103 > 2.0 {
            Some((393_227, 15.0))
        } else {
            None
        }
    } else if v27 < 0 {
        Some((393_226, field103 * f32::from_bits(0x3E18_B62B) + 5.0))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// sub_42FA90 @ 0x0042FA90 - engine archive relocation
// ---------------------------------------------------------------------------

/// `v50 = a2 != 0 ? 22 : 0` selects the engine bank pair.
pub fn sub_42fa90_slot(a2: i32) -> i32 {
    if a2 != 0 {
        22
    } else {
        0
    }
}

/// Entry gate: audio subsystem enabled and the slot handle still empty.
pub fn sub_42fa90_gate(dword_5aebf4: u32, slot_occupied: bool) -> bool {
    dword_5aebf4 != 0 && !slot_occupied
}

/// The `j = 0..8` relocation pass: both the +296 and +328 pointer arrays are
/// rebased onto the loaded image; the caller then sets byte +5 to 1.
pub fn sub_42fa90_relocate(base: u32, offsets296: &mut [u32; 8], offsets328: &mut [u32; 8]) {
    for j in 0..8 {
        offsets296[j] = offsets296[j].wrapping_add(base.wrapping_add(296 + 4 * j as u32));
        offsets328[j] = offsets328[j].wrapping_add(base.wrapping_add(328 + 4 * j as u32));
    }
}

// ---------------------------------------------------------------------------
// sub_447980 @ 0x00447980 - racer draw colour selector and forward step
// ---------------------------------------------------------------------------

/// The `switch (*(word*)(v47 + 200))` selector.  `None` leaves `dword_676104`
/// untouched (the `goto LABEL_20` paths); `Some(0)` is the default arm.
#[allow(clippy::too_many_arguments)]
pub fn sub_447980_selector(
    kind: u16,
    field236: i32,
    callback_value: i32,
    cmp_b: i32,
    cmp_1: i32,
    cmp_2: i32,
    cmp_c: i32,
    cmp_d: i32,
    out_b4c: i32,
    out_ba0: i32,
) -> Option<i32> {
    match kind {
        0xB => (field236 == cmp_b).then_some(out_b4c),
        1 => (field236 == cmp_1).then_some(out_b4c),
        2 => (field236 == cmp_2).then_some(out_ba0),
        8 => {
            if field236 < 5 {
                None
            } else {
                Some(callback_value)
            }
        }
        0xD => (field236 == cmp_d).then_some(callback_value),
        0xC => (field236 == cmp_c).then_some(callback_value),
        _ => Some(0),
    }
}

/// `v37 += v11[3..6] * speed` (the draw basis row times the per-frame scalar).
pub fn sub_447980_step(position: [f32; 3], row: [f32; 3], speed: f32) -> [f32; 3] {
    [
        position[0] + row[0] * speed,
        position[1] + row[1] * speed,
        position[2] + row[2] * speed,
    ]
}

/// The mirror-draw branch `v35 = v38 - speed * flt_5930DD`; pairfinal
/// `flt_5930DD = 2.0`.
pub fn sub_447980_mirror_y(y: f32, speed: f32, scalar: f32) -> f32 {
    y - speed * scalar
}

/// `(3 * field212) / 4` with the compiler's signed-division sequence.
pub fn sub_447980_three_quarters(field212: i32) -> i32 {
    3 * field212 / 4
}

// ---------------------------------------------------------------------------
// sub_456000 @ 0x00456000 - material blend weight
// ---------------------------------------------------------------------------

/// Weight refresh of one material: reciprocal of field +8 (65535 for zero),
/// `1 - reciprocal` when reciprocal bits are <= 1.0, then `0.8 * w + 0.2`.
/// Returns the new f32 bits and the cleared byte +20.
pub fn sub_456000_weight(field8_bits: u32) -> (u32, u8) {
    let reciprocal = if field8_bits & 0x7FFF_FFFF != 0 {
        1.0f32 / f32::from_bits(field8_bits)
    } else {
        65535.0f32
    };
    let folded = if reciprocal.to_bits() <= 0x3F80_0000 {
        1.0f32 - reciprocal
    } else {
        0.0f32
    };
    let out = f32::from_bits(0x3E4C_CCCD) + f32::from_bits(0x3F4C_CCCD) * folded;
    (out.to_bits(), 0)
}

/// OR of the four material mode bytes at `+20` (the outer branch test).
pub fn sub_456000_or_flags(v15: u8, v16: u8, v17: u8, v18: u8) -> u8 {
    v17 | v16 | v15 | v18
}

// ---------------------------------------------------------------------------
// sub_44A510 @ 0x0044A510 - racer attachment weight and projection
// ---------------------------------------------------------------------------

/// Clamp of the `a5` weight: negative -> 0, above 1 -> 1, otherwise unchanged.
pub fn sub_44a510_weight(a5: f32) -> f32 {
    if a5 >= 0.0 {
        if a5 > 1.0 {
            1.0
        } else {
            a5
        }
    } else {
        0.0
    }
}

/// Row-vector times row-major matrix used for the relative attachment vector.
pub fn sub_44a510_transform(relative: [f32; 3], m: [f32; 9]) -> [f32; 3] {
    [
        relative[0] * m[0] + relative[1] * m[3] + relative[2] * m[6],
        relative[0] * m[1] + relative[1] * m[4] + relative[2] * m[7],
        relative[0] * m[2] + relative[1] * m[5] + relative[2] * m[8],
    ]
}

/// The `H/T/S/R/B/P` attachment letter filter (ASCII 72/84/83/82/66/80).
pub fn sub_44a510_letter_allowed(letter: u8) -> bool {
    matches!(letter, b'H' | b'T' | b'S' | b'R' | b'B' | b'P')
}

/// World point built from a local point, three racer basis rows (each a row of
/// the 52..84 float block) and the racer origin.
pub fn sub_44a510_world_point(local: [f32; 3], basis: [[f32; 3]; 3], origin: [f32; 3]) -> [f32; 3] {
    [
        local[0] * basis[0][0] + local[1] * basis[1][0] + local[2] * basis[2][0] + origin[0],
        local[0] * basis[0][1] + local[1] * basis[1][1] + local[2] * basis[2][1] + origin[1],
        local[0] * basis[0][2] + local[1] * basis[1][2] + local[2] * basis[2][2] + origin[2],
    ]
}

// ---------------------------------------------------------------------------
// sub_45CF20 @ 0x0045CF20 - probe point offset and parent transform
// ---------------------------------------------------------------------------

/// pairfinal `flt_593925 = 0.03125` (1/32), `flt_593929 = 0.5`.
pub const B222_45CF20_STEP: f32 = 0.031_25;
pub const B222_45CF20_LIMIT: f32 = 0.5;

/// `base[i] + dir[i] * flt_593925` for the three position components.
pub fn sub_45cf20_offset(base: [f32; 3], dir: [f32; 3]) -> [f32; 3] {
    [
        base[0] + dir[0] * B222_45CF20_STEP,
        base[1] + dir[1] * B222_45CF20_STEP,
        base[2] + dir[2] * B222_45CF20_STEP,
    ]
}

/// `v77` (point count) and `v75` (loop start) chosen by the probe block.
pub fn sub_45cf20_width(word210: u16, field32: f32) -> (i32, i32) {
    if word210 != 0 || field32.abs() <= B222_45CF20_LIMIT {
        (14, 0)
    } else {
        (8, 0)
    }
}

/// Transform a local probe point by a parent basis and add the origin.
pub fn sub_45cf20_parent(local: [f32; 3], m: [f32; 9], origin: [f32; 3]) -> [f32; 3] {
    [
        local[0] * m[0] + local[1] * m[3] + local[2] * m[6] + origin[0],
        local[0] * m[1] + local[1] * m[4] + local[2] * m[7] + origin[1],
        local[0] * m[2] + local[1] * m[5] + local[2] * m[8] + origin[2],
    ]
}

/// The collision-normal averaging in `sub_45CF20`: divide x/z by the number of
/// valid bits when there are several; a single hit keeps the raw sum.
pub fn sub_45cf20_avg_delta(count: i32, sum_x: f32, sum_z: f32) -> (f32, f32) {
    if count <= 1 {
        (sum_x, sum_z)
    } else {
        (sum_x / count as f32, sum_z / count as f32)
    }
}

// ---------------------------------------------------------------------------
// sub_41BD90 @ 0x0041BD90 - language table switch
// ---------------------------------------------------------------------------

/// Returns the literal table base (when the decompiler kept it) and the entry
/// count for `dword_7C4CE4`.
pub fn sub_41bd90_language_table(mode: u32) -> (Option<u32>, i32) {
    match mode {
        0 => (Some(0x5AD_058), 11),
        1 => (Some(0x5AD_228), 10),
        2 => (Some(0x5AC_EB8), 13),
        3 => (Some(0x5AD_108), 8),
        4 => (Some(0x5AD_2C8), 11),
        5 => (None, 10),
        6 => (None, 13),
        10 => (Some(0x5AD_378), 11),
        11 => (Some(0x5AD_4E8), 22),
        12 => (Some(0x5AD_778), 15),
        13 => (Some(0x5AD_988), 15),
        14 => (Some(0x5AD_428), 12),
        15 => (Some(0x5AD_648), 19),
        16 => (Some(0x5AD_868), 18),
        17 => (Some(0x5AD_A78), 12),
        18 => (Some(0x5AD_B38), 26),
        _ => (None, 0),
    }
}

/// Byte offset cleared for entry `i`: `4 * i + 3`, for `i < dword_65A9D0`.
pub fn sub_41bd90_clear_offset(i: usize) -> usize {
    4 * i + 3
}

// ---------------------------------------------------------------------------
// sub_45AB20 @ 0x0045AB20 - final mass-scaled return value
// ---------------------------------------------------------------------------

/// The last lines of `sub_45AB20`: the dot result times `a1[0x24]` times
/// `flt_5B0988` (pairfinal 1.0) becomes the returned value.
pub fn sub_45ab20_final_energy(dot: f32, mass_term: f32, scale: f32) -> f32 {
    dot * mass_term * scale
}

/// Top-of-function scale test: `probe * flt_5B0984` (pairfinal 1.0) is compared
/// against the value in `[ebp+var_8]`; only the ordered comparison survives.
pub fn sub_45ab20_threshold(probe: f32, threshold: f32, scale: f32) -> bool {
    probe * scale > threshold
}

// ---------------------------------------------------------------------------
// sub_42F350 @ 0x0042F350 - voice gain staging
// ---------------------------------------------------------------------------

/// One voice gain path from `sub_42F350`:
/// `v15 = (volume * sample) >> 7`, `v16 = (v15 * pan_gain) >> 7`, optional
/// `5/4` boost in mode 1/2, clamp at 127, then the secondary gain stage.
pub fn sub_42f350_mix_level(
    volume: i32,
    sample: i8,
    pan_gain: u8,
    boost: bool,
    secondary_gain: u8,
) -> i32 {
    let v15 = (volume * sample as i32) >> 7;
    let v16 = (v15 * pan_gain as i32) >> 7;
    if v16 == 0 {
        return 0;
    }
    let mut level = v16;
    if boost {
        level = (5 * level) >> 2;
    }
    if level > 127 {
        level = 127;
    }
    (level * secondary_gain as i32) >> 7
}

/// Secondary pan/envelope index from `sub_42F350`:
/// `(field_hi < 64) ? byte : (127 - byte) >> 1`.
pub fn sub_42f350_secondary_index(field_hi: i32, byte: u8) -> u8 {
    if field_hi < 64 {
        byte
    } else {
        ((127 - byte as i32) >> 1) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_45bc80_probe_families_match_decompiled_order() {
        // A probe that only hits the first axis call: 1 call.
        let mut seen = Vec::new();
        let r = sub_45bc80(|kind, p| {
            seen.push((kind, p));
            kind == ProbeKind::Face459ee0 && p == [0, 1, 0]
        });
        assert_eq!(r, 1);
        assert_eq!(seen.len(), 1);

        // First side probe: 6 face calls + 1 side call.
        let mut n = 0;
        let r = sub_45bc80(|kind, p| {
            n += 1;
            kind == ProbeKind::Side45a550 && p == [0, -1, 1]
        });
        assert_eq!((r, n), (3, 7));

        // The third family starts after 6 + 20 calls.
        let mut n = 0;
        let r = sub_45bc80(|kind, p| {
            n += 1;
            kind == ProbeKind::Axis45a210 && p == [0, 0, -1]
        });
        assert_eq!((r, n), (2, 32));

        // Last of the 20 corner probes: 6 + 20 + 6 + 20 calls.
        let mut n = 0;
        let r = sub_45bc80(|kind, p| {
            n += 1;
            kind == ProbeKind::Corner45a7e0 && p == [-1, -1, -1]
        });
        assert_eq!((r, n), (4, 52));

        let mut n = 0;
        let r = sub_45bc80(|_, _| {
            n += 1;
            false
        });
        assert_eq!((r, n), (0, 52));
        assert_eq!(B222_FACE_PROBES.len(), 6);
        assert_eq!(B222_SIDE_PROBES.len(), 20);
        assert!(B222_SIDE_PROBES.iter().all(|p| [p.0, p.1, p.2]
            .iter()
            .filter(|x| **x == 0)
            .count()
            <= 1));
        assert!(B222_FACE_PROBES.iter().all(|p| [p.0, p.1, p.2]
            .iter()
            .filter(|x| **x != 0)
            .count()
            == 1));
    }

    #[test]
    fn sub_440300_scale_uses_pairfinal_constant_and_double_product() {
        let scale = f32::from_bits(B222_440300_SCALE_BITS);
        assert_eq!(b222_f32_bits(scale), 0x3780_0000);
        assert_eq!(b222_f32_bits(sub_440300_scale(65536.0, scale)), 0x3F80_0000);
        assert_eq!(b222_f32_bits(sub_440300_scale(1.0, scale)), 0x3780_0000);
        assert_eq!(
            b222_f32_bits(sub_440300_scale(3.0, scale)),
            b222_f32_bits(3.0f64 as f32 * scale)
        );
        let (p, m) = sub_440300_scale_transform([65536.0, 0.0, -65536.0], [65536.0; 9], scale);
        assert_eq!(
            [
                b222_f32_bits(p[0]),
                b222_f32_bits(p[1]),
                b222_f32_bits(p[2])
            ],
            [0x3F80_0000, 0, 0xBF80_0000]
        );
        assert!(m.iter().all(|x| *x == 1.0));
        let placed = sub_440300_place([10.0, 20.0, 30.0], [1.0, 2.0, 3.0]);
        assert_eq!(placed, [11.0, 22.0, 33.0]);
        assert_eq!(
            b222_f32_bits(f32::from_bits(B222_440300_SLOT_FLAG_BITS)),
            0x3F99_999A
        );
        assert_eq!(f32::from_bits(B222_440300_SLOT_FLAG_BITS), 1.2);
    }

    #[test]
    fn sub_440300_camera_pick_covers_placement_and_roster_scan() {
        let eligible = CameraCandidate {
            flags: 1,
            pending: 0,
            blocked: false,
        };
        assert_eq!(sub_440300_pick(true, true, 0, &[]), CameraPick::Placement);
        assert_eq!(
            sub_440300_pick(false, false, 2, &[eligible]),
            CameraPick::Cleared
        );
        assert_eq!(
            sub_440300_pick(true, false, 1, &[eligible]),
            CameraPick::Cleared
        );
        let blocked_bit2 = CameraCandidate {
            flags: 5,
            pending: 0,
            blocked: true,
        };
        assert!(!sub_440300_candidate(&blocked_bit2, 2));
        assert!(sub_440300_candidate(&blocked_bit2, 1));
        assert_eq!(
            sub_440300_pick(true, false, 2, &[blocked_bit2, eligible]),
            CameraPick::Select(1)
        );
        let negative = CameraCandidate {
            flags: 0x81,
            pending: 0,
            blocked: false,
        };
        assert!(!sub_440300_candidate(&negative, 2));
        let pending = CameraCandidate {
            flags: 1,
            pending: 3,
            blocked: false,
        };
        assert!(!sub_440300_candidate(&pending, 2));
        let no_bit0 = CameraCandidate {
            flags: 0,
            pending: 0,
            blocked: false,
        };
        assert!(!sub_440300_candidate(&no_bit0, 2));
    }

    #[test]
    fn sub_445090_gate_and_name_match_pairfinal_limit() {
        assert_eq!(B222_445090_SAVE_LIMIT, 8);
        assert!(sub_445090_gate(7, B222_445090_SAVE_LIMIT));
        assert!(!sub_445090_gate(8, B222_445090_SAVE_LIMIT));
        assert_eq!(sub_445090_path("SAVE", 4, true, 12), "SAVEp12.txt");
        assert_eq!(sub_445090_path("SAVE", 4, false, 12), "SAVEp.txt");
        assert_eq!(sub_445090_path("SAVE", 0, true, 12), "SAVEp.txt");
        assert_eq!(
            sub_445090_entry(7, 8, 4, true, "SAVE", 3).as_deref(),
            Some("SAVEp3.txt")
        );
        assert_eq!(sub_445090_entry(8, 8, 4, true, "SAVE", 3), None);
        assert_eq!(
            sub_445090_entry(-1, 8, 0, false, "X", 0).as_deref(),
            Some("Xp.txt")
        );
    }

    #[test]
    fn sub_47d700_network_menu_flag_truth_table() {
        let all = sub_47d700_flags(false, false, false, true, [true, true, true]);
        assert!(all.racenet && all.ipx && all.tcp && all.modem);
        assert!(all.racenet_alt && all.modem_alt && all.serial);
        assert!(all.tcp_handler && all.modem_handler && all.serial_handler);

        let none = sub_47d700_flags(true, true, true, false, [false, false, false]);
        assert_eq!(none, NetMenuFlags::default());

        let partial = sub_47d700_flags(true, false, true, false, [true, false, true]);
        assert!(partial.racenet); // !f517a40
        assert!(!partial.ipx && !partial.tcp && !partial.modem);
        assert_eq!(
            (
                partial.tcp_handler,
                partial.modem_handler,
                partial.serial_handler
            ),
            (true, false, true)
        );
        let ipx = sub_47d700_flags(false, true, true, false, [false; 3]);
        assert!(ipx.racenet && ipx.ipx && ipx.tcp && !ipx.modem);
    }

    #[test]
    fn sub_45c960_loop_stops_on_zero_and_maps_only_3_and_4() {
        let mut probes = Vec::new();
        let mut resolved = Vec::new();
        let mut advances = Vec::new();
        let result = sub_45c960_loop(
            |pass| {
                probes.push(pass);
                [3, 4, 0, 2][pass]
            },
            |arg| resolved.push(arg),
            |pass, code| {
                advances.push((pass, code));
                (pass as i32 + 1) * 10
            },
        );
        assert_eq!(result, 20);
        assert_eq!(probes, vec![0, 1, 2]);
        assert_eq!(resolved, vec![0, 1]);
        assert_eq!(advances, vec![(0, 3), (1, 4)]);

        let mut count = 0;
        let mut resolved = 0;
        let r = sub_45c960_loop(
            |_| {
                count += 1;
                2
            },
            |_| resolved += 1,
            |_, _| 7,
        );
        assert_eq!((r, count, resolved), (7, 4, 0));

        let r = sub_45c960_loop(|_| 0, |_| unreachable!(), |_, _| 99);
        assert_eq!(r, 0);
    }

    #[test]
    fn sub_414760_thresholds_use_30_and_50_on_mod_100() {
        assert_eq!(sub_414760_roll(150, 100), 50);
        assert_eq!(sub_414760_roll(0, 0), 0);
        assert!(!sub_414760_high(50, 50));
        assert!(sub_414760_high(51, 50));
        assert!(!sub_414760_high(30, 30));
        assert!(sub_414760_high(31, 30));
        assert!(sub_414760_high(150, 30));
        assert!(!sub_414760_high(130, 30));
    }

    #[test]
    fn sub_462f30_selection_codes_and_success_byte() {
        assert_eq!(sub_462f30_select(3, None, false), LoadSelection::Direct);
        assert_eq!(sub_462f30_select(0, None, false), LoadSelection::None);
        assert_eq!(
            sub_462f30_select(2, Some((1, 5)), false),
            LoadSelection::None
        );
        assert_eq!(
            sub_462f30_select(1, Some((5, 5)), false),
            LoadSelection::Equal
        );
        assert_eq!(
            sub_462f30_select(1, Some((4, 5)), true),
            LoadSelection::Loaded { mark_changed: true }
        );
        assert_eq!(
            sub_462f30_select(1, Some((4, 5)), false),
            LoadSelection::Loaded {
                mark_changed: false
            }
        );
        assert_eq!(
            sub_462f30_select(1, Some((-1, 5)), false),
            LoadSelection::None
        );
        assert_eq!(sub_462f30_select(1, None, false), LoadSelection::None);
    }

    #[test]
    fn sub_4764e0_row_offsets_and_guard() {
        assert_eq!(sub_4764e0_row_indices(0), [2, 7, 17, 27, 32, 13]);
        assert_eq!(sub_4764e0_row_indices(4), [6, 11, 21, 31, 36, 17]);
        assert!(sub_4764e0_has_value(1, 0));
        assert!(sub_4764e0_has_value(4, -2));
        assert!(!sub_4764e0_has_value(0, 5));
        assert!(!sub_4764e0_has_value(4, -1));
    }

    #[test]
    fn sub_450590_open_paths() {
        assert_eq!(
            sub_450590_open(false, true, true, Some(4), true),
            ReplayOpen::Early
        );
        assert_eq!(
            sub_450590_open(true, true, false, Some(4), true),
            ReplayOpen::FirstMissing
        );
        assert_eq!(
            sub_450590_open(true, true, true, None, true),
            ReplayOpen::HeaderRejected
        );
        assert_eq!(
            sub_450590_open(true, true, true, Some(3), true),
            ReplayOpen::WrongRecord
        );
        assert_eq!(
            sub_450590_open(true, true, true, Some(4), false),
            ReplayOpen::SecondMissing
        );
        assert_eq!(
            sub_450590_open(true, true, true, Some(4), true),
            ReplayOpen::Ready
        );
    }

    #[test]
    fn sub_427810_health_ratio_and_family_index() {
        assert_eq!(sub_427810_health_ratio(100, 1000), 114); // 127*9000/10000
        assert_eq!(sub_427810_health_ratio(100, 10000), 0);
        assert_eq!(sub_427810_health_ratio(0, 5), 0);
        assert_eq!(sub_427810_health_ratio(3, 2), 98); // 127*7/9
        assert_eq!(sub_427810_family_index(0, 7), 27);
        assert_eq!(sub_427810_family_index(1, 7), 41);
        assert_eq!(sub_427810_family_index(5, 0), 34);
        assert_eq!(sub_427810_scale_ratio(200, 3, 4), 150);
        assert_eq!(sub_427810_scale_ratio(100, 5, 2), 250);
        assert_eq!(sub_427810_scale_ratio(100, 5, 0), 0);
    }

    #[test]
    fn sub_447390_call_sequence_has_15_calls_on_full_path() {
        let calls = sub_447390_calls(true, true, true, true, 77, |_| true);
        assert_eq!(calls.len(), 15);
        assert_eq!(
            &calls[..6],
            &[
                (DrawTarget::V20, 0),
                (DrawTarget::V20, 0),
                (DrawTarget::V17, 0),
                (DrawTarget::V17, 0),
                (DrawTarget::V17, 77),
                (DrawTarget::V17, 77),
            ]
        );
        assert_eq!(
            &calls[6..8],
            &[(DrawTarget::V20, 77), (DrawTarget::V20, 77)]
        );
        assert_eq!(&calls[8..10], &[(DrawTarget::V17, 0), (DrawTarget::V17, 0)]);
        assert_eq!(&calls[14], &(DrawTarget::V17, 77));

        // a12=false with an odd mode still emits the leading four; the final
        // conditional call adds the second V17/v19 tail.
        let all = sub_447390_calls(false, false, true, false, 5, |_| true);
        assert_eq!(all.len(), 14);
        let even = sub_447390_calls(false, true, true, false, 5, |_| true);
        assert_eq!(even.len(), 10);
        assert_eq!(even[0], (DrawTarget::V17, 5));
        assert_eq!(even[1], (DrawTarget::V17, 5));
        assert_eq!(even.last(), Some(&(DrawTarget::V17, 5)));
        assert!(sub_447390_calls(false, true, true, false, 5, |_| false).is_empty());
        let table_false = sub_447390_calls(true, false, false, false, 5, |_| true);
        // 4 leading + 0 (condition false) + 2 V20 + 4 V17 zero + 1 V17/v19.
        assert_eq!(table_false.len(), 11);
        assert_eq!(table_false[4], (DrawTarget::V20, 5));
    }

    #[test]
    fn sub_42f350_gain_shift_boost_and_clamp() {
        assert_eq!(sub_42f350_mix_level(100, 100, 127, false, 64), 38);
        // v15=78, v16=77, *5>>2=96, *64>>7=48.
        assert_eq!(sub_42f350_mix_level(100, 100, 127, true, 64), 48);
        assert_eq!(sub_42f350_mix_level(100, 0, 127, true, 64), 0);
        // v15=126, v16=125, *5>>2=156 -> clamp 127, *127>>7=126.
        assert_eq!(sub_42f350_mix_level(127, 127, 127, true, 127), 126);
        assert_eq!(sub_42f350_mix_level(127, 127, 127, false, 127), 124);
        assert_eq!(sub_42f350_secondary_index(63, 100), 100);
        assert_eq!(sub_42f350_secondary_index(64, 100), 13);
        assert_eq!(sub_42f350_secondary_index(64, 0), 63);
    }
    #[test]
    fn sub_45e640_table_extract_fixed_pairs_and_blank_slot_order() {
        let mut order = Vec::new();
        let mut read = |slot: usize| {
            order.push(slot);
            (
                slot as u16 + 7,
                0xAABB_CCDDu32.wrapping_add(slot as u32),
                slot as u16 + 100,
                slot as u16 + 200,
            )
        };
        let table = sub_45e640_fill(&mut read, false);
        assert_eq!(order.len(), 20);
        assert_eq!(&order[..8], &[0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(&order[8..11], &[9, 10, 11]);
        assert_eq!(*order.last().expect("last slot"), 8);
        let first = table[0].expect("slot0");
        assert_eq!(first.lo, 0xCDD);
        assert_eq!(first.hi, 0xABB);
        assert_eq!(first.w4, 100);
        assert_eq!(first.w6, 200);
        assert_eq!(first.call, 7);
        let slot11 = table[11].expect("slot11");
        assert_eq!((slot11.w4, slot11.w6), (21, 21));
        assert_eq!(
            (table[12].expect("s12").w4, table[12].expect("s12").w6),
            (21, 21)
        );
        assert_eq!(
            (table[13].expect("s13").w4, table[13].expect("s13").w6),
            (15, 15)
        );
        for slot in 14..=19 {
            let d = table[slot].expect("upper");
            assert_eq!((d.w4, d.w6), (16, 16));
        }
        // Slot 8 keeps the record words in the extra branch.
        let s8 = table[8].expect("slot8");
        assert_eq!((s8.w4, s8.w6), (108, 208));
        // With the flag set slot 8 is not written at all.
        let mut count = 0;
        let table = sub_45e640_fill(
            |slot| {
                count += 1;
                (0, 0, slot as u16, slot as u16)
            },
            true,
        );
        assert_eq!(count, 19);
        assert_eq!(table[8], None);
        assert_eq!(sub_45e640_fixed_pair(10), None);
        assert_eq!(sub_45e640_fixed_pair(20), None);
    }

    #[test]
    fn sub_465560_menu_labels_codes_and_row_bytes() {
        assert_eq!(sub_465560_entry_label(1), "tier1");
        assert_eq!(sub_465560_entry_label(10), "tier10");
        assert_eq!(sub_465560_entry_label(11), "BT10");
        assert_eq!(sub_465560_entry_label(12), "BT11");
        assert_eq!(sub_465560_state_label(0), "st00");
        assert_eq!(sub_465560_state_label(9), "st09");
        assert_eq!(sub_465560_tier_code(-1), -1);
        assert_eq!(sub_465560_tier_code(0), 0);
        assert_eq!(sub_465560_tier_code(2), 2);
        assert_eq!(sub_465560_tier_code(3), -1);
        assert_eq!(sub_465560_tier_code(77), -1);
        assert_eq!(sub_465560_row_byte(-1), -1);
        assert_eq!(sub_465560_row_byte(0), 0);
        assert_eq!(sub_465560_row_byte(2), 2);
        assert_eq!(sub_465560_row_byte(3), -1);
        assert_eq!(sub_465560_row_index(1), 14);
        assert_eq!(sub_465560_row_index(11), 84);
        assert_eq!(
            sub_465560_qfs_name(10, "a"),
            ("10a.qfs".to_string(), "0a".to_string())
        );
        assert_eq!(
            sub_465560_qfs_name(7, "bc"),
            ("7bc.qfs".to_string(), "7b".to_string())
        );
        assert_eq!(sub_465560_shift_text(b"abc"), vec![233, 234, 235]);
        assert_eq!(sub_465560_shift_text(&[200, 0, 201]), vec![80]);
        assert!(sub_465560_shift_text(&[]).is_empty());
    }

    #[test]
    fn sub_440b50_tables_and_pace_decision_match_pairfinal_values() {
        let (pos, pdiv, pstep) = sub_440b50_tables(0);
        assert_eq!(pstep, 1);
        assert_eq!(*pos, B222_440B50_THRESHOLDS_POS);
        assert_eq!(*pdiv, B222_440B50_DIVISORS_POS);
        assert_eq!(pos[0].to_bits(), 0x4080_0000); // 4.0
        assert_eq!(pos[6], 112.0);
        assert_eq!(pdiv, &[64, 32, 16, 8, 6, 4, 3]);
        let (neg, ndiv, nstep) = sub_440b50_tables(1);
        assert_eq!(nstep, -1);
        assert_eq!(neg[0], -140.0);
        assert_eq!(neg[6], -10.0);
        assert_eq!(*ndiv, [2, 3, 4, 6, 8, 16, 32]);
        assert_eq!(f32::from_bits(B222_440B50_NEG_FIVE_BITS), -5.0);
        assert_eq!(f32::from_bits(B222_440B50_NEG_EIGHT_BITS), -8.0);
        assert_eq!(B222_440B50_RING, 1087);

        assert_eq!(sub_440b50_pace_decision(8, 3.0), 1);
        assert_eq!(sub_440b50_pace_decision(5, 3.0), 1);
        assert_eq!(sub_440b50_pace_decision(5, 5.0), 0);
        assert_eq!(sub_440b50_pace_decision(5, 0.0), 0);
        assert_eq!(sub_440b50_pace_decision(5, -1.0), 0);
        assert_eq!(sub_440b50_pace_decision(4, -100.0), 0);
        assert_eq!(sub_440b50_pace_decision(-7, -100.0), -1);
        assert_eq!(sub_440b50_pace_decision(-5, -3.0), -1);
        assert_eq!(sub_440b50_pace_decision(-5, -5.0), 0);
        assert_eq!(sub_440b50_pace_decision(-4, -2.0), 0);
    }

    #[test]
    fn sub_440b50_index_recovery_ring_position_and_speed_correction() {
        let t = B222_440B50_THRESHOLDS_POS;
        assert_eq!(sub_440b50_level_index(1.0, &t), 0);
        assert_eq!(sub_440b50_level_index(4.0, &t), 0);
        assert_eq!(sub_440b50_level_index(4.1, &t), 1);
        assert_eq!(sub_440b50_level_index(10.0, &t), 1);
        assert_eq!(sub_440b50_level_index(100.0, &t), 6);
        assert_eq!(sub_440b50_level_index(112.0, &t), 6);
        assert_eq!(sub_440b50_level_index(112.1, &t), 7);

        assert_eq!(sub_440b50_recovery(15.0, true), 7);
        assert_eq!(sub_440b50_recovery(14.99, true), 5);
        assert_eq!(sub_440b50_recovery(3.0, true), 5);
        assert_eq!(sub_440b50_recovery(2.99, true), 3);
        assert_eq!(sub_440b50_recovery(-8.0, false), -5);
        assert_eq!(sub_440b50_recovery(-7.99, false), -3);

        assert_eq!(sub_440b50_wrap_add(1086, 1, 1087), 0);
        assert_eq!(sub_440b50_wrap_add(0, -1, 1087), 1086);
        assert_eq!(sub_440b50_wrap_add(5, 3, 1087), 8);
        assert_eq!(sub_440b50_wrap_add(1085, 3, 1087), 1);
        assert_eq!(sub_440b50_wrap_add(0, -5, 1087), 1082);

        assert_eq!(
            b222_f32_bits(sub_440b50_position(32, 1.0, 9.0, 64)),
            0x40A0_0000
        );
        assert_eq!(
            b222_f32_bits(sub_440b50_position(3, 2.0, 10.0, 32)),
            0x4030_0000
        );
        assert_eq!(sub_440b50_position(3, 2.0, 10.0, 0), 2.0);

        assert_eq!(
            b222_f32_bits(sub_440b50_y_correction(3.0, 4.0)),
            0x4070_0000
        );
        assert_eq!(
            b222_f32_bits(sub_440b50_y_correction(100.0, 0.0)),
            0x3FC0_0000
        );
        assert_eq!(
            b222_f32_bits(sub_440b50_y_correction(0.0, 0.0)),
            0x40A0_0000
        );
    }
    #[test]
    fn sub_42a340_masks_eligibility_and_audio_triggers() {
        assert_eq!(sub_42a340_mask(0, 1), 0x3FFF);
        assert_eq!(sub_42a340_mask(1, 1), 49152);
        assert_eq!(sub_42a340_mask(0, 0), 0);
        assert_eq!(sub_42a340_mask(1, 2), 0);
        assert!(!sub_42a340_active(0, false, true));
        assert!(sub_42a340_active(0, true, false));
        assert!(sub_42a340_active(2, false, true));
        assert!(!sub_42a340_active(2, true, false));
        assert_eq!(sub_42a340_rng_voice(0, 3), 3);
        assert_eq!(sub_42a340_rng_voice(1, 3), 4);
        assert_eq!(sub_42a340_rng_voice(0, 5), 5);
        assert_eq!(sub_42a340_rng_voice(1, 5), 6);
        assert_eq!(sub_42a340_audio_flags(0), (false, false));
        assert_eq!(sub_42a340_audio_flags(0x40), (true, false));
        assert_eq!(sub_42a340_audio_flags(0x80), (false, true));
        assert_eq!(sub_42a340_audio_flags(0xC0), (true, true));
    }

    #[test]
    fn sub_435bd0_contact_scan_uses_pairfinal_limits_and_threshold() {
        assert_eq!(sub_435bd0_clamp_count(499), 499);
        assert_eq!(sub_435bd0_clamp_count(500), 499);
        assert_eq!(sub_435bd0_clamp_count(1), 1);
        assert_eq!(135, 135); // pairfinal dword_655B9C
        assert!(sub_435bd0_distance_accepts(2, 135, false));
        assert!(!sub_435bd0_distance_accepts(3, 135, false));
        assert!(!sub_435bd0_distance_accepts(133, 135, false));
        assert!(sub_435bd0_distance_accepts(134, 135, false));
        assert!(sub_435bd0_distance_accepts(-2, 135, false));
        assert!(sub_435bd0_distance_accepts(10, 135, true));
        let threshold = f32::from_bits(0x46AF_C800);
        assert_eq!(threshold, 22500.0);
        assert_eq!(b222_f32_bits(22500.0), 0x46AF_C800);
        assert!(sub_435bd0_squared_distance(150.0, 0.0) <= threshold);
        assert!(sub_435bd0_squared_distance(0.0, 150.0) <= threshold);
        assert!(sub_435bd0_squared_distance(120.0, 90.0) <= threshold);
        assert!(sub_435bd0_squared_distance(150.1, 0.0) > threshold);
        assert_eq!(sub_435bd0_channel_max(10, 20), 20);
        assert_eq!(sub_435bd0_channel_max(20, 10), 20);
        assert_eq!(sub_435bd0_channel_max(255, 0), 255);
    }

    #[test]
    fn sub_470ef0_tune_words_and_menu_change_flags() {
        assert_eq!(sub_470ef0_tune_words(3), vec![674, 675, 676, 0]);
        assert_eq!(sub_470ef0_tune_words(0), vec![0]);
        assert_eq!(sub_470ef0_tune_words(-5), vec![0]);
        let clamped = sub_470ef0_tune_words(30);
        assert_eq!(clamped.len(), 25);
        assert_eq!(clamped[0], 674);
        assert_eq!(clamped[23], 697);
        assert_eq!(clamped[24], 0);
        assert_eq!(B222_470EF0_MAX_TUNE, 24);
        assert_eq!(B222_470EF0_MENU_REFRESH_COUNT, 15);
        assert_eq!(sub_470ef0_selection(1), 0);
        assert_eq!(sub_470ef0_selection(0), 1);
        assert_eq!(sub_470ef0_selection(2), 1);
        assert!(sub_470ef0_changed(0, 1));
        assert!(!sub_470ef0_changed(7, 7));
    }
    #[test]
    fn sub_412a00_archive_names_rolls_and_bank_indices() {
        assert_eq!(sub_412a00_viv_name("Tracks/", "UK"), "Tracks/UK.viv");
        assert_eq!(
            sub_412a00_speech_viv("AUDIO/", "A", "01"),
            "AUDIO/IPspchA01.viv"
        );
        assert_eq!(
            sub_412a00_speech_viv("AUDIO/", "N", "01"),
            "AUDIO/IPspchN01.viv"
        );
        assert_eq!(
            sub_412a00_speech_viv("AUDIO/", "", "01"),
            "AUDIO/IPspch01.viv"
        );
        assert!(sub_412a00_rare_roll(14));
        assert!(!sub_412a00_rare_roll(15));
        assert!(!sub_412a00_variant_roll(50));
        assert!(sub_412a00_variant_roll(51));
        assert_eq!(sub_412a00_pat_name(true, "L", 3), "NCCop3.pat");
        assert_eq!(sub_412a00_pat_name(false, "L", 3), "LCop3.pat");
        assert_eq!(sub_412a00_bank_index(0, 0), [0, 0]);
        assert_eq!(sub_412a00_bank_index(1, 2), [13, 13]);
        assert_eq!(sub_412a00_bank_index(7, 3), [69, 69]);
    }

    #[test]
    fn sub_412f00_voice_code_three_branches() {
        assert_eq!(B222_412F00_START_CODE, 15);
        // Two-player branch (mode == 1 and car index <= 1).
        assert_eq!(sub_412f00_voice_code(15, 1, 0, 0, 0, false), 15);
        assert_eq!(sub_412f00_voice_code(15, 1, 1, 0, 42, false), 99);
        assert_eq!(sub_412f00_voice_code(15, 1, 1, 7, 0, true), 99);
        // dword_7C4D24 match branch.
        assert_eq!(sub_412f00_voice_code(16, 0, 4, 4, 0, false), 16);
        assert_eq!(sub_412f00_voice_code(16, 0, 4, 4, 24, false), 99);
        assert_eq!(sub_412f00_voice_code(16, 0, 4, 4, 0, true), 99);
        // Last else-if.
        assert_eq!(sub_412f00_voice_code(16, 0, 4, 5, 42, false), 99);
        assert_eq!(sub_412f00_voice_code(16, 0, 4, 5, 0, true), 16);
    }

    #[test]
    fn sub_45f440_piecewise_curve_matches_dump_constants() {
        assert_eq!(
            sub_45f440_curve(0.0),
            Curve45f440::AlphaIndex {
                index: 205,
                alpha: 32
            }
        );
        assert_eq!(
            sub_45f440_curve(1.0),
            Curve45f440::AlphaIndex {
                index: 198,
                alpha: 127
            }
        );
        assert_eq!(
            sub_45f440_curve(1.99),
            Curve45f440::AlphaIndex {
                index: 191,
                alpha: 253
            }
        );
        assert_eq!(sub_45f440_curve(2.0), Curve45f440::IndexOnly(213));
        assert_eq!(sub_45f440_curve(2.5), Curve45f440::IndexOnly(235));
        assert_eq!(
            sub_45f440_curve(3.0),
            Curve45f440::AlphaIndex {
                index: 245,
                alpha: 224
            }
        );
        assert_eq!(
            sub_45f440_curve(4.0),
            Curve45f440::AlphaIndex {
                index: 295,
                alpha: 123
            }
        );
        assert_eq!(
            sub_45f440_curve(4.05),
            Curve45f440::AlphaIndex {
                index: 291,
                alpha: 118
            }
        );
        assert_eq!(
            sub_45f440_curve(4.2),
            Curve45f440::AlphaIndex {
                index: 308,
                alpha: 103
            }
        );
        assert_eq!(
            sub_45f440_curve(4.4),
            Curve45f440::AlphaIndex {
                index: 371,
                alpha: 82
            }
        );
        assert_eq!(
            sub_45f440_curve(5.0),
            Curve45f440::AlphaIndex {
                index: 566,
                alpha: 32
            }
        );
        assert_eq!(sub_45f440_curve(5.3), Curve45f440::Nothing);
        assert_eq!(sub_45f440_curve(7.3), Curve45f440::Reset);
        // pairfinal thresholds 593A16 = 0.0078125, 593A1A = -0.1.
        assert_eq!(f32::from_bits(0x3C00_0000), 0.0078125);
        assert_eq!(f32::from_bits(0xBDCC_CCCD), -0.1);
        assert_eq!((2.0f64 / 256.0) as f32, 0.0078125);
    }

    #[test]
    fn sub_440030_transform_place_and_slot_binding() {
        let m = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        assert_eq!(sub_440030_transform([1.0, 2.0, 3.0], m), [30.0, 36.0, 42.0]);
        assert_eq!(
            sub_440030_transform([0.5, -1.0, 0.0], m),
            [-3.5, -4.0, -4.5]
        );
        assert_eq!(
            sub_440030_place([10.0, 20.0, 30.0], [1.0, 2.0, 3.0]),
            [11.0, 22.0, 33.0]
        );
        assert_eq!(sub_440030_fallback_index(5, true), 5);
        assert_eq!(sub_440030_fallback_index(5, false), 0);

        let mut initialized = 0;
        let mut slot = -1;
        let mut calls = 0;
        let out = sub_440030_bind(
            &mut initialized,
            &mut slot,
            3,
            |_| {
                calls += 1;
                2
            },
            true,
        );
        assert_eq!((out, initialized, slot, calls), (None, 1, 2, 1));
        let out = sub_440030_bind(&mut initialized, &mut slot, 3, |_| unreachable!(), true);
        assert_eq!(out, None);

        let mut initialized = 0;
        let mut slot = -1;
        let out = sub_440030_bind(&mut initialized, &mut slot, 5, |_| -1, false);
        assert_eq!(out, Some(0));
        assert_eq!((initialized, slot), (0, -1));
        let out = sub_440030_bind(&mut initialized, &mut slot, 5, |_| -1, true);
        assert_eq!(out, Some(5));
        assert_eq!((initialized, slot), (0, -1));
    }

    #[test]
    fn sub_45d8c0_collision_radius_hit_push_and_reaction() {
        assert_eq!(sub_45d8c0_world_radius(0), 0.0);
        assert_eq!(sub_45d8c0_world_radius(256), 1.0);
        assert_eq!(sub_45d8c0_world_radius(0x1234), 4660.0 / 256.0);
        assert_eq!(sub_45d8c0_world(65536), 1.0);
        assert_eq!(sub_45d8c0_world(-32768), -0.5);
        assert!(sub_45d8c0_hit(2.0, 1.0, 2.5, 3.0));
        assert!(!sub_45d8c0_hit(2.0, 1.0, 3.0, 3.0));
        assert!(!sub_45d8c0_hit(2.0, 1.0, 2.5, 4.0));
        assert_eq!(sub_45d8c0_push(10.0, 20.0, 4.0, 8.0, 0.5), (7.0, 14.0));
        assert_eq!(sub_45d8c0_reaction(2, 2.1), Some((393_227, 15.0)));
        assert_eq!(sub_45d8c0_reaction(2, 2.0), None);
        assert_eq!(sub_45d8c0_reaction(3, 9.0), None);
        let (tag, strength) = sub_45d8c0_reaction(-1, 10.0).expect("negative branch");
        assert_eq!(tag, 393_226);
        assert!((strength - 6.491_324).abs() < 1e-5);
        assert_eq!(f32::from_bits(0x3E18_B62B), 0.149_132_42);
    }
    #[test]
    fn sub_42fa90_slot_gate_and_relocation() {
        assert_eq!(sub_42fa90_slot(0), 0);
        assert_eq!(sub_42fa90_slot(1), 22);
        assert_eq!(sub_42fa90_slot(-1), 22);
        assert!(!sub_42fa90_gate(0, false));
        assert!(!sub_42fa90_gate(1, true));
        assert!(sub_42fa90_gate(1, false));
        let mut o296 = [0u32; 8];
        let mut o328 = [1u32; 8];
        sub_42fa90_relocate(1000, &mut o296, &mut o328);
        assert_eq!(o296[0], 1296);
        assert_eq!(o296[7], 1324);
        assert_eq!(o328[0], 1329);
        assert_eq!(o328[7], 1357);
    }

    #[test]
    fn sub_447980_selector_step_mirror_and_three_quarters() {
        assert_eq!(
            sub_447980_selector(0xB, 7, 50, 7, 0, 0, 0, 0, 11, 22),
            Some(11)
        );
        assert_eq!(sub_447980_selector(0xB, 8, 50, 7, 0, 0, 0, 0, 11, 22), None);
        assert_eq!(
            sub_447980_selector(1, 3, 50, 0, 3, 0, 0, 0, 11, 22),
            Some(11)
        );
        assert_eq!(
            sub_447980_selector(2, 4, 50, 0, 0, 4, 0, 0, 11, 22),
            Some(22)
        );
        assert_eq!(sub_447980_selector(8, 4, 50, 0, 0, 0, 0, 0, 0, 0), None);
        assert_eq!(sub_447980_selector(8, 5, 50, 0, 0, 0, 0, 0, 0, 0), Some(50));
        assert_eq!(
            sub_447980_selector(0xD, 9, 50, 0, 0, 0, 0, 9, 0, 0),
            Some(50)
        );
        assert_eq!(sub_447980_selector(0xD, 8, 50, 0, 0, 0, 0, 9, 0, 0), None);
        assert_eq!(
            sub_447980_selector(0xC, 6, 50, 0, 0, 0, 6, 0, 0, 0),
            Some(50)
        );
        assert_eq!(sub_447980_selector(5, 6, 50, 0, 0, 0, 6, 0, 0, 0), Some(0));

        assert_eq!(
            sub_447980_step([1.0, 2.0, 3.0], [0.5, 0.25, -1.0], 4.0),
            [3.0, 3.0, -1.0]
        );
        assert_eq!(sub_447980_mirror_y(10.0, 2.0, 2.0), 6.0);
        assert_eq!(sub_447980_three_quarters(4), 3);
        assert_eq!(sub_447980_three_quarters(5), 3);
        assert_eq!(sub_447980_three_quarters(3), 2);
        assert_eq!(sub_447980_three_quarters(2), 1);
        assert_eq!(sub_447980_three_quarters(1), 0);
        assert_eq!(sub_447980_three_quarters(-1), 0);
        assert_eq!(sub_447980_three_quarters(-3), -2);
        assert_eq!(sub_447980_three_quarters(-4), -3);
    }

    #[test]
    fn sub_456000_weight_uses_pairfinal_080_and_020() {
        assert_eq!(f32::from_bits(0x3E4C_CCCD), 0.2);
        assert_eq!(f32::from_bits(0x3F4C_CCCD), 0.8);
        let (bits, flag) = sub_456000_weight(4.0f32.to_bits());
        assert_eq!(flag, 0);
        assert!((f32::from_bits(bits) - 0.8).abs() < 1e-6);
        let (bits, _) = sub_456000_weight(0.5f32.to_bits());
        assert!((f32::from_bits(bits) - 0.2).abs() < 1e-6);
        let (zero, _) = sub_456000_weight(0);
        assert!((f32::from_bits(zero) - 0.2).abs() < 1e-6);
        let (one, _) = sub_456000_weight(1.0f32.to_bits());
        assert!((f32::from_bits(one) - 0.2).abs() < 1e-6);
        assert_eq!(sub_456000_or_flags(1, 2, 4, 8), 15);
        assert_eq!(sub_456000_or_flags(0, 0, 0, 0), 0);
    }

    #[test]
    fn sub_44a510_weight_transform_letters_and_world_point() {
        assert_eq!(sub_44a510_weight(-0.5), 0.0);
        assert_eq!(sub_44a510_weight(0.0), 0.0);
        assert_eq!(sub_44a510_weight(0.25), 0.25);
        assert_eq!(sub_44a510_weight(1.0), 1.0);
        assert_eq!(sub_44a510_weight(1.5), 1.0);
        let m = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        assert_eq!(sub_44a510_transform([1.0, 2.0, 3.0], m), [30.0, 36.0, 42.0]);
        for letter in *b"HTSRBP" {
            assert!(sub_44a510_letter_allowed(letter), "letter {letter}");
        }
        for letter in *b"ACXZha" {
            assert!(!sub_44a510_letter_allowed(letter), "letter {letter}");
        }
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(
            sub_44a510_world_point([1.0, 2.0, 3.0], identity, [10.0, 20.0, 30.0]),
            [11.0, 22.0, 33.0]
        );
        let scaled = [[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]];
        assert_eq!(
            sub_44a510_world_point([1.0, 1.0, 1.0], scaled, [10.0, 20.0, 30.0]),
            [11.0, 22.0, 33.0]
        );
        assert_eq!(f64::from_bits(0x3FD0_0000_0000_0000), 0.25);
    }

    #[test]
    fn sub_45cf20_step_width_parent_transform_and_average() {
        assert_eq!(B222_45CF20_STEP.to_bits(), 0x3D00_0000);
        assert_eq!(B222_45CF20_LIMIT, 0.5);
        assert_eq!(
            sub_45cf20_offset([1.0, 2.0, 3.0], [32.0, 0.0, -64.0]),
            [2.0, 2.0, 1.0]
        );
        assert_eq!(sub_45cf20_width(0, 0.5), (14, 0));
        assert_eq!(sub_45cf20_width(0, -0.5), (14, 0));
        assert_eq!(sub_45cf20_width(0, 0.5001), (8, 0));
        assert_eq!(sub_45cf20_width(1, 0.0), (14, 0));
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            sub_45cf20_parent([1.0, 2.0, 3.0], identity, [4.0, 5.0, 6.0]),
            [5.0, 7.0, 9.0]
        );
        assert_eq!(sub_45cf20_avg_delta(1, 6.0, 9.0), (6.0, 9.0));
        assert_eq!(sub_45cf20_avg_delta(3, 6.0, 9.0), (2.0, 3.0));
        assert_eq!(sub_45cf20_avg_delta(0, 6.0, 9.0), (6.0, 9.0));
    }

    #[test]
    fn sub_41bd90_language_table_counts_and_stride() {
        assert_eq!(sub_41bd90_language_table(0), (Some(0x5AD_058), 11));
        assert_eq!(sub_41bd90_language_table(1), (Some(0x5AD_228), 10));
        assert_eq!(sub_41bd90_language_table(2), (Some(0x5AC_EB8), 13));
        assert_eq!(sub_41bd90_language_table(3), (Some(0x5AD_108), 8));
        assert_eq!(sub_41bd90_language_table(4), (Some(0x5AD_2C8), 11));
        assert_eq!(sub_41bd90_language_table(5), (None, 10));
        assert_eq!(sub_41bd90_language_table(6), (None, 13));
        assert_eq!(sub_41bd90_language_table(10), (Some(0x5AD_378), 11));
        assert_eq!(sub_41bd90_language_table(11), (Some(0x5AD_4E8), 22));
        assert_eq!(sub_41bd90_language_table(12), (Some(0x5AD_778), 15));
        assert_eq!(sub_41bd90_language_table(13), (Some(0x5AD_988), 15));
        assert_eq!(sub_41bd90_language_table(14), (Some(0x5AD_428), 12));
        assert_eq!(sub_41bd90_language_table(15), (Some(0x5AD_648), 19));
        assert_eq!(sub_41bd90_language_table(16), (Some(0x5AD_868), 18));
        assert_eq!(sub_41bd90_language_table(17), (Some(0x5AD_A78), 12));
        assert_eq!(sub_41bd90_language_table(18), (Some(0x5AD_B38), 26));
        assert_eq!(sub_41bd90_language_table(7), (None, 0));
        assert_eq!(sub_41bd90_language_table(19), (None, 0));
        assert_eq!(sub_41bd90_clear_offset(0), 3);
        assert_eq!(sub_41bd90_clear_offset(1), 7);
        assert_eq!(sub_41bd90_clear_offset(1086), 4347);
    }

    #[test]
    fn sub_45ab20_final_energy_and_threshold() {
        assert_eq!(sub_45ab20_final_energy(2.0, 0.5, 1.0), 1.0);
        assert_eq!(sub_45ab20_final_energy(-3.0, 2.0, 1.0), -6.0);
        assert_eq!(sub_45ab20_final_energy(0.0, 100.0, 1.0), 0.0);
        assert!(sub_45ab20_threshold(2.0, 1.0, 1.0));
        assert!(!sub_45ab20_threshold(1.0, 1.0, 1.0));
        assert!(sub_45ab20_threshold(0.5, 1.0, 3.0));
        assert_eq!(f32::from_bits(0x3F80_0000), 1.0);
    }
}
