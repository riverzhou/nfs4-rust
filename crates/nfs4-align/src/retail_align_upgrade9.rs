//! Complete retail models for partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade9.md`.
//!
//! Every item replaces an existing `partial` row of
//! `docs/FUNCTION_ALIGNMENT.md`.  The bodies were re-read from
//! `re/decompiled/all/*.c` and from the instruction stream of
//! `re/ida/bin/nfs4.exe` (image base `0x400000`).  The new tests pin the
//! register-only arguments, the exact `EAX/EDX/ECX/EBX` call contracts, the
//! real return values and the callback order that the earlier pure helpers
//! had left unresolved.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00450220 - lazy table slot open
// ---------------------------------------------------------------------------

/// Complete `sub_450220` (`0x00450220`).
///
/// `build` stands for `sub_450120(index, &unk_67BC70)` and fills the path
/// buffer.  `exists` stands for `sub_4501E0(&unk_67BC70)`.  The mode strings
/// in the instruction stream are `"r+b"` (0x450262) and `"w+b"` (0x450269),
/// not `"rb"/"wb"`.  The slot is re-read after `fopen_` and that read-back is
/// the return value.
pub fn sub_450220_upgrade<B, E, O>(
    index: usize,
    table: &mut [i32],
    mut build: B,
    mut exists: E,
    mut open: O,
) -> i32
where
    B: FnMut(usize, &mut String),
    E: FnMut(&str) -> bool,
    O: FnMut(usize, &str, &str) -> i32,
{
    if table[index] != 0 {
        return table[index];
    }
    let mut path = String::new();
    build(index, &mut path);
    let mode = if exists(&path) { "r+b" } else { "w+b" };
    let handle = open(index, &path, mode);
    table[index] = handle;
    table[index]
}

// ---------------------------------------------------------------------------
// 0x0041EC50 - spline segment evaluation
// ---------------------------------------------------------------------------

/// One 20-byte `sub_41EC50` record at `header + 8 + 20*i`.
///
/// `edge` holds the four signed words at `+12` and `+16` (low word first),
/// `pos` the three dwords at `+0`, `+4`, `+8`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub41ec50UpRecord {
    pub pos: [i32; 3],
    pub edge: [i16; 4],
}

/// Complete numeric result of `sub_41EC50` (`0x0041EC50`).
#[derive(Clone, Debug, PartialEq)]
pub struct Sub41ec50UpOutput {
    /// `a3` passed to `sub_506CA0` (the caller's matrix-out pointer).
    pub a3: i32,
    /// `a5` passed to `sub_5072D0` (the caller's 9-float matrix pointer).
    pub a5: i32,
    /// Fractional segment part `(frame % stride) / stride`.
    pub frac: f32,
    /// Four floats at `var_84` taken from record `v23`.
    pub edge_a: [f32; 4],
    /// Four floats at `var_64` taken from record `v23 + 1`.
    pub edge_b: [f32; 4],
    /// Three floats at `var_54` from record `v23`.
    pub pos_a: [f32; 3],
    /// Three floats at `var_48` from record `v23 + 1`.
    pub pos_b: [f32; 3],
    /// Linear blend `sub_506CA0` writes to `var_74[0..4]`.
    pub interp4: [f32; 4],
    /// Linear blend `sub_506CA0` writes to the `a3` buffer.
    pub interp3: [f32; 3],
    /// Matrix written by `sub_5072D0` at `a5`.
    pub matrix: [f32; 9],
}

fn sub_41ec50_edge_word(word: i16) -> f32 {
    (4.0f64 * word as f64 * (1.0 / 65536.0)) as f32
}

fn sub_41ec50_pos_word(word: i32) -> f32 {
    (word as f64 * (1.0 / 65536.0)) as f32
}

/// The complete `sub_5072D0` tail used by `sub_41EC50`.
///
/// `flt_59E10B` at 0x59E10B is 2.0.  `a1` is the four-float blend buffer and
/// `a2` the nine-float output matrix.  The function returns `a2`.
pub fn sub_41ec50_matrix(v: [f32; 4]) -> [f32; 9] {
    let scale = 2.0f32;
    let v3 = v[0] * scale;
    let v4 = v[1] * scale;
    let v5 = scale * v[2];
    let v6 = v[3] * v3;
    let v7 = v[3] * v4;
    let v8 = v[3] * v5;
    let v9 = v[0] * v3;
    let v10 = v[0] * v4;
    let v11 = v[0] * v5;
    let v12 = v[1] * v4;
    let v13 = v[1] * v5;
    let v14 = v[2] * v5;
    [
        1.0 - v12 - v14,
        v10 + v8,
        v11 - v7,
        v10 - v8,
        1.0 - v9 - v14,
        v13 + v6,
        v11 + v7,
        v13 - v6,
        1.0 - v9 - v12,
    ]
}

/// Complete `sub_41EC50` (`0x0041EC50`).
///
/// Returns `None` where retail returns 0 (mode 2 at the last segment or a
/// degenerate transition table); the caller supplies a valid record array.
#[allow(clippy::too_many_arguments)]
pub fn sub_41ec50_upgrade(
    records: &[Sub41ec50UpRecord],
    transition_count: u16,
    frame_size: u16,
    mode: i32,
    frame: i32,
    a3: i32,
    a5: i32,
) -> Option<Sub41ec50UpOutput> {
    let stride = if (1..=400).contains(&frame_size) {
        frame_size as i32
    } else {
        6
    };
    let mut segment = frame / stride;
    let span = transition_count as i32 - 1;
    if mode == 2 && span <= segment {
        return None;
    }
    if span <= 0 {
        return None;
    }
    segment %= span;
    let frac = ((frame % stride) as f64 / stride as f64) as f32;
    let cur = *records.get(segment as usize)?;
    let next = *records.get(segment as usize + 1)?;
    let edge_a = [
        sub_41ec50_edge_word(cur.edge[0]),
        sub_41ec50_edge_word(cur.edge[1]),
        sub_41ec50_edge_word(cur.edge[2]),
        sub_41ec50_edge_word(cur.edge[3]),
    ];
    let edge_b = [
        sub_41ec50_edge_word(next.edge[0]),
        sub_41ec50_edge_word(next.edge[1]),
        sub_41ec50_edge_word(next.edge[2]),
        sub_41ec50_edge_word(next.edge[3]),
    ];
    let pos_a = [
        sub_41ec50_pos_word(cur.pos[0]),
        sub_41ec50_pos_word(cur.pos[1]),
        sub_41ec50_pos_word(cur.pos[2]),
    ];
    let pos_b = [
        sub_41ec50_pos_word(next.pos[0]),
        sub_41ec50_pos_word(next.pos[1]),
        sub_41ec50_pos_word(next.pos[2]),
    ];
    let keep = 1.0f32 - frac;
    let mut interp4 = [0.0f32; 4];
    for i in 0..4 {
        interp4[i] = edge_a[i] * keep + edge_b[i] * frac;
    }
    let mut interp3 = [0.0f32; 3];
    for i in 0..3 {
        // sub_5072D0 arguments: a4 is current, a3 is next.
        interp3[i] = pos_a[i] * keep + pos_b[i] * frac;
    }
    let matrix = sub_41ec50_matrix(interp4);
    Some(Sub41ec50UpOutput {
        a3,
        a5,
        frac,
        edge_a,
        edge_b,
        pos_a,
        pos_b,
        interp4,
        interp3,
        matrix,
    })
}

// ---------------------------------------------------------------------------
// 0x00557390 - thread/task dispatcher
// ---------------------------------------------------------------------------

/// The `a1` task object of `sub_557390`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub557390UpTask {
    pub w46: u16,
    pub w48: u16,
    pub w50: u16,
    pub f24: i32,
    pub f28: i32,
    pub f32_: i32,
    pub f36: i32,
    pub f8: i32,
    pub f52: i32,
}

/// The `dword_5C5794` / `dword_5C5798` state pair.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub557390UpGlobal {
    pub inited: bool,
    pub count: i32,
}

/// Complete `sub_557390` (`0x00557390`).
///
/// The callback is the fastcall pointer at `a2 + 4`: its first argument is
/// passed in `ECX` (`a4`), the second in `EDX` (`a3`).  Defaults are installed
/// in the exact order 24, 32, 28, 36 with `sub_557310`; the counter hooks
/// (`sub_5562A0`/`sub_556320`) run only when the object is present, `a2+16` is
/// non-zero and the counted boundary is crossed.
#[allow(clippy::too_many_arguments)]
pub fn sub_557390_upgrade<I, N, X, C>(
    global: &mut Sub557390UpGlobal,
    mut object: Option<&mut Sub557390UpTask>,
    a2_id: i32,
    a2_has_16: bool,
    a3: i32,
    a4: i32,
    mut init: I,
    mut on_inc: N,
    mut on_dec: X,
    mut call: C,
) -> i32
where
    I: FnMut(),
    N: FnMut(),
    X: FnMut(),
    C: FnMut(i32, i32) -> i32,
{
    if !global.inited {
        init();
        global.inited = true;
    }
    let mut has_object = false;
    if let Some(task) = object.as_deref_mut() {
        has_object = true;
        if task.w46 == 0 {
            task.w46 = 2;
        }
        if task.w48 == 0 {
            task.w48 = 4;
        }
        if task.w50 == 0 {
            task.w50 = 6;
        }
        if task.f24 == 0 {
            task.f24 = 0x557310;
        }
        if task.f32_ == 0 {
            task.f32_ = 0x557310;
        }
        if task.f28 == 0 {
            task.f28 = 0x557310;
        }
        if task.f36 == 0 {
            task.f36 = 0x557310;
        }
        task.f8 = a2_id;
    }
    if has_object && a2_has_16 {
        if global.count == 0 {
            on_inc();
        }
        global.count += 1;
    }
    if let Some(task) = object.as_deref_mut() {
        task.f52 = 0;
    }
    let result = call(a4, a3);
    if has_object && a2_has_16 && result == 0 {
        global.count -= 1;
        if global.count == 0 {
            on_dec();
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00429F20 - startup warm-up and reset sequence
// ---------------------------------------------------------------------------

/// Trace returned by the complete `sub_429F20` model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub429f20UpResult {
    pub passes: i32,
    pub work_args: Vec<i32>,
    /// `(callee, EAX at the call)`; `None` means the static stream leaves EAX
    /// as the previous callee's result.
    pub tail: Vec<(&'static str, Option<i32>)>,
    pub ret: i32,
    pub byte_5aebf1: u8,
    pub byte_5aebf2: u8,
    pub dword_7c3d00: i32,
    pub dword_7c3d04: i32,
}

/// Complete `sub_429F20` (`0x00429F20`).
///
/// The mixed C/assembly proof fixes three things the old pure helper missed:
/// the 128 `sub_54A5F0` passes carry `EAX = 127..0`; `sub_54A8AC` gets
/// `EAX = -1`; the two `sub_430130` calls get `EAX = 0` and `EAX = 1` while
/// `DL` is set to 1 at 0x429FB1; the return is `dword_5AEC00`.
pub fn sub_429f20_upgrade(
    flag_5aebf4: bool,
    flag_5cf094: bool,
    dword_5aebfc: i32,
    dword_5aec00: i32,
    mut work: impl FnMut(i32),
    mut tail_cb: impl FnMut(&'static str, Option<i32>),
) -> Sub429f20UpResult {
    let mut tail = Vec::new();
    let mut work_args = Vec::with_capacity(128);
    let mut passes = 0i32;
    let mut v3 = 127i32;
    loop {
        let mut i = 0i32;
        while i < 196_605 {
            i += 1;
        }
        work(v3);
        work_args.push(v3);
        passes += 1;
        v3 -= 1;
        if v3 < 0 {
            break;
        }
    }
    if flag_5aebf4 {
        tail_cb("54AFF0", Some(0));
        tail_cb("54A8AC", Some(-1));
        tail_cb("420630", None);
    }
    if flag_5cf094 {
        tail_cb("42E750", None);
    }
    tail_cb("420470", None);
    tail_cb("54A5F0", Some(127));
    tail_cb("525180", None);
    tail_cb("430130", Some(0));
    tail_cb("430130", Some(1));
    tail_cb("414640", None);
    Sub429f20UpResult {
        passes,
        work_args,
        tail,
        ret: dword_5aec00,
        byte_5aebf1: 1,
        byte_5aebf2: 1,
        dword_7c3d00: dword_5aebfc,
        dword_7c3d04: dword_5aec00,
    }
}

// ---------------------------------------------------------------------------
// 0x004668E0 - controller device scan
// ---------------------------------------------------------------------------

/// One non-null result of `sub_46DDA0(device, block_addr)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4668e0UpDevice {
    pub x: i32,
    pub y: i32,
    pub extra: i32,
}

/// Full result of `sub_4668E0` (`0x004668E0`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4668e0UpResult {
    pub flags: i32,
    /// Returned `EAX`: address of the terminating negative id byte.
    pub terminator: u32,
    /// `(device id, block address)` passed to `sub_46DDA0` through EAX/EDX.
    pub queries: Vec<(u8, u32)>,
    /// `EAX` arguments passed to `sub_54CE50` (always 15, never the id).
    pub calibration_args: Vec<i32>,
    /// `(block address, sub_547C8C size, zeroed eight dwords at +0x50)`.
    pub cleared: Vec<(u32, i32, [i32; 8])>,
}

/// Complete `sub_4668E0` (`0x004668E0`).
///
/// `device_ids` is the signed byte table at `byte_6833C8` terminated by a
/// negative id.  The block pointer is `0x682B84 + 132*id` and is passed in
/// `EDX` to `sub_46DDA0`; the calibration call receives `EAX = 15`
/// (`mov eax,0Fh` at 0x466950); a null device block is cleared with
/// `sub_547C8C(block, 0x84)` and its eight dwords at `+0x50` become 127.
pub fn sub_4668e0_upgrade<Q, C, D>(
    device_ids: &[i8],
    gate: bool,
    mut query: Q,
    mut calibrate: C,
    mut clear: D,
) -> Sub4668e0UpResult
where
    Q: FnMut(u8, u32) -> Option<Sub4668e0UpDevice>,
    C: FnMut(i32) -> i32,
    D: FnMut(u32, i32),
{
    let mut flags = 0i32;
    let mut queries = Vec::new();
    let mut calibration_args = Vec::new();
    let mut cleared = Vec::new();
    let mut pos = 0usize;
    loop {
        let Some(&signed) = device_ids.get(pos) else {
            break;
        };
        if signed < 0 {
            break;
        }
        let id = signed as u8;
        let block = 0x682B_84u32.wrapping_add(132 * id as u32);
        queries.push((id, block));
        match query(id, block) {
            Some(dev) => {
                if gate && flags == 0 {
                    calibration_args.push(15);
                    if calibrate(15) == 0 {
                        if dev.x < 127 {
                            flags |= 4;
                        } else if dev.x > 381 {
                            flags |= 8;
                        }
                        if dev.y < 127 {
                            flags |= 1;
                        } else if dev.y > 127 {
                            flags |= 2;
                        }
                        if dev.extra != 0 {
                            flags |= 0x10;
                        }
                    }
                }
            }
            None => {
                clear(block, 0x84);
                cleared.push((block, 0x84, [127i32; 8]));
            }
        }
        pos += 1;
    }
    Sub4668e0UpResult {
        flags,
        terminator: 0x6833_C8u32.wrapping_add(pos as u32),
        queries,
        calibration_args,
        cleared,
    }
}

// ---------------------------------------------------------------------------
// 0x0047CB90 - mode/status probe
// ---------------------------------------------------------------------------

/// Complete `sub_47CB90` (`0x0047CB90`).
///
/// `threshold` is the incoming `ECX`.  The equal branch stores
/// `(dword_7C3C48 + threshold) % 4` and calls `sub_47C7E0` with `EAX = the
/// quotient` and `ECX = 4` (the old helper treated 4 as the EAX argument).
/// When `sub_51B210` is non-zero its actual return value is forwarded to
/// `sub_481E20`; the static stream has no `mov eax,1` before that call.
/// `sub_49EA00` always receives `EAX = 0`.
#[allow(clippy::too_many_arguments)]
pub fn sub_47cb90_upgrade<M, A, B, C, D>(
    a1: i32,
    status: i32,
    threshold: i32,
    cycle: &mut i32,
    probe: i32,
    mut on_mode3: M,
    mut on_481e20: A,
    mut on_492760: B,
    mut on_47c7e0: C,
    mut on_49ea00: D,
) -> (bool, i32)
where
    M: FnMut(),
    A: FnMut(i32),
    B: FnMut(),
    C: FnMut(i32, i32),
    D: FnMut(i32),
{
    let mut flag = false;
    let mut ret = 0i32;
    if a1 == 1 {
        let v2 = status as u32;
        let limit = threshold as u32;
        if v2 < limit {
            if status == 0 {
                on_mode3();
                if probe != 0 {
                    on_481e20(probe);
                    on_492760();
                    flag = true;
                    ret = 5;
                }
            }
        } else if v2 <= limit {
            let sum = threshold.wrapping_add(*cycle);
            let quotient = sum / 4;
            let remainder = sum % 4;
            *cycle = remainder;
            on_47c7e0(quotient, 4);
        } else if status == 2 {
            flag = true;
        }
        on_49ea00(0);
    }
    if a1 == 3 {
        flag = true;
        on_49ea00(0);
    }
    (flag, ret)
}

// ---------------------------------------------------------------------------
// 0x00511FA0 - per-player sample ring pop
// ---------------------------------------------------------------------------

/// Player ring state used by `sub_511FA0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub511fa0UpPlayer {
    pub cursor: usize,
    pub lanes: [[u8; 32]; 4],
}

/// Complete `sub_511FA0` (`0x00511FA0`).
///
/// Refill runs only at cursor 0 and only when `refill_allowed` mirrors
/// `byte_82AE98[dword_829078] != 0`; otherwise `dword_8290A0` becomes 3.
/// The playback hook condition is evaluated exactly as in assembly:
/// `mode < 2 || special_player != a1` and `mode != 0` goes to the mode-1
/// player hook, everything else to the player-0 hook.  Both hooks require
/// `dword_853B58 != 0` and a non-zero `dword_8294CC` block.  The return is a1.
#[allow(clippy::too_many_arguments)]
pub fn sub_511fa0_upgrade<R, H, P>(
    a1: i32,
    player: &mut Sub511fa0UpPlayer,
    mut refill: R,
    refill_allowed: bool,
    mode: i32,
    special_player: i32,
    play_gate: bool,
    mode3_state: &mut i32,
    mut has_block: H,
    mut on_play: P,
) -> ([u8; 4], i32)
where
    R: FnMut() -> [[u8; 32]; 4],
    H: FnMut(i32) -> bool,
    P: FnMut(i32),
{
    if player.cursor == 0 {
        if refill_allowed {
            let lanes = refill();
            player.lanes = lanes;
        } else {
            *mode3_state = 3;
        }
    }
    let cursor = player.cursor.min(31);
    let bytes = [
        player.lanes[0][cursor],
        player.lanes[1][cursor],
        player.lanes[2][cursor],
        player.lanes[3][cursor],
    ];
    player.cursor += 1;
    let mode1_path = (mode < 2 || special_player != a1) && mode != 0;
    if mode1_path {
        if mode == 1 && has_block(a1) && play_gate {
            on_play(a1);
        }
    } else if has_block(0) && play_gate {
        on_play(0);
    }
    if player.cursor == 32 {
        player.cursor = 0;
    }
    (bytes, a1)
}

// ---------------------------------------------------------------------------
// 0x00517070 - location scenario scan
// ---------------------------------------------------------------------------

/// Labels tested by `sub_47ED80` in `sub_517070`, in the exact short-circuit
/// order of assembly (0x5171BD, 0x5171D1, 0x51708D, ...).
pub const SUB_517070_LOCATION_LABELS: [&str; 11] = [
    "LOCATION_TRACKS_LIST",
    "LOCATION_LAPS_BUTTON",
    "LOCATION_LAPS_CASCADE",
    "LOCATION_DIR_BUTTON",
    "LOCATION_DIR_CASCADE",
    "LOCATION_MIR_BUTTON",
    "LOCATION_MIR_CASCADE",
    "LOCATION_NIGHT_BUTTON",
    "LOCATION_NIGHT_CASCADE",
    "LOCATION_WEATHER_BUTTON",
    "LOCATION_WEATHER_CASCADE",
];

/// One 280-byte (`70` dword) row of `dword_68DB34`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub517070UpRow {
    pub exists: bool,
    pub flags: u8,
    pub name_ptr: i32,
}

/// Complete `sub_517070` (`0x00517070`).
///
/// Returns `(35 * first_missing_index, match_trace)` where each trace item is
/// `(name_ptr, label, selector)`.  `start` is the signed word at `a1 + 24`.
pub fn sub_517070_upgrade<M>(
    rows: &mut [Sub517070UpRow],
    start: i32,
    a2: i32,
    menu_flag: bool,
    menu_mode_7c4bf4: i32,
    mut matches: M,
) -> (i32, Vec<(i32, &'static str, i32)>)
where
    M: FnMut(i32, &'static str, i32) -> bool,
{
    let mut trace = Vec::new();
    let mut i = start;
    loop {
        let result = 35i32.wrapping_mul(i);
        let Some(row) = rows.get_mut(i as usize) else {
            return (result, trace);
        };
        if !row.exists {
            return (result, trace);
        }
        if menu_flag {
            row.flags &= !1;
            if menu_mode_7c4bf4 != 0 {
                let mut matched = false;
                for label in SUB_517070_LOCATION_LABELS {
                    trace.push((row.name_ptr, label, menu_mode_7c4bf4));
                    if matches(row.name_ptr, label, menu_mode_7c4bf4) {
                        matched = true;
                        break;
                    }
                }
                if matched {
                    row.flags |= 1;
                }
            }
        } else {
            trace.push((row.name_ptr, "hostonly", a2));
            if matches(row.name_ptr, "hostonly", a2) {
                row.flags |= 1;
            }
        }
        i = i.wrapping_add(1);
    }
}

// ---------------------------------------------------------------------------
// 0x00521060 - grid loader and phase counters
// ---------------------------------------------------------------------------

/// Full state touched by `sub_521060`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub521060UpState {
    pub grid: Vec<[i32; 128]>,
    pub row_counts: [i32; 8],
    pub index_zero: i32,
    pub state_5bf268: i32,
    pub byte_857500: u8,
    pub flag_5bf26c: i32,
    pub flag_5bf270: i32,
}

impl Default for Sub521060UpState {
    fn default() -> Self {
        Self {
            grid: Vec::new(),
            row_counts: [0; 8],
            index_zero: 0,
            state_5bf268: 0,
            byte_857500: 0,
            flag_5bf26c: 0,
            flag_5bf270: 0,
        }
    }
}

/// One external call recorded by the `sub_521060` model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub521060UpCall {
    pub target: &'static str,
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    pub flag_26c: i32,
    pub flag_270: i32,
}

/// Complete `sub_521060` (`0x00521060`).
///
/// The low-mode branch sets `dword_5BF26C/270 = 1`, calls
/// `sub_4FBF90(EAX=60, EDX=5, ECX=this, EBX=0)`, fills eight 128-entry rows
/// with 1 for indices < 4, sets the row counts to 4, calls
/// `sub_51CC70(EAX=7, EDX=6, ECX=0)` and a second
/// `sub_4FBF90(EAX=60, EDX=6, ECX=0, EBX=0)` while both flags are zero.
#[allow(clippy::too_many_arguments)]
pub fn sub_521060_upgrade<F, R, X>(
    low_mode: bool,
    this: i32,
    state: &mut Sub521060UpState,
    mut on_phase: F,
    mut on_523a80: R,
    mut on_51cc70: X,
) -> Vec<Sub521060UpCall>
where
    F: FnMut(&Sub521060UpCall),
    R: FnMut(),
    X: FnMut(&Sub521060UpCall),
{
    let mut calls = Vec::new();
    if !low_mode {
        state.state_5bf268 = 0;
        return calls;
    }
    state.flag_5bf26c = 1;
    state.flag_5bf270 = 1;
    let first = Sub521060UpCall {
        target: "4FBF90",
        eax: 60,
        edx: 5,
        ecx: this,
        ebx: 0,
        flag_26c: state.flag_5bf26c,
        flag_270: state.flag_5bf270,
    };
    on_phase(&first);
    calls.push(first);
    on_523a80();
    let mut grid = Vec::with_capacity(8);
    for _ in 0..8 {
        let mut row = [0i32; 128];
        for (i, slot) in row.iter_mut().enumerate() {
            *slot = i32::from(i < 4);
        }
        grid.push(row);
    }
    state.grid = grid;
    state.row_counts = [4; 8];
    state.index_zero = 0;
    state.state_5bf268 = 3;
    let second = Sub521060UpCall {
        target: "51CC70",
        eax: 7,
        edx: 6,
        ecx: 0,
        ebx: 0,
        flag_26c: state.flag_5bf26c,
        flag_270: state.flag_5bf270,
    };
    on_51cc70(&second);
    calls.push(second);
    state.byte_857500 = 0;
    state.flag_5bf270 = 0;
    let third = Sub521060UpCall {
        target: "4FBF90",
        eax: 60,
        edx: 6,
        ecx: 0,
        ebx: 0,
        flag_26c: state.flag_5bf26c,
        flag_270: state.flag_5bf270,
    };
    on_phase(&third);
    calls.push(third);
    state.flag_5bf26c = 0;
    calls
}

// ---------------------------------------------------------------------------
// 0x00576770 - stream refill/consume loop
// ---------------------------------------------------------------------------

/// The fields of the `sub_576770` stream object that the function touches.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub576770UpState {
    /// `a1[0]`: pointer handed to the vtable refill in EAX.
    pub outer0: i32,
    /// `a1[5]`: byte buffer address.
    pub buffer5: i32,
    /// `a1[6]`: capacity/limit.
    pub limit6: i32,
    /// `a1[7]`: loaded byte count.
    pub loaded7: i32,
    /// `*(outer + 40)`: keep-alive word observed after each token.
    pub keep40: bool,
}

/// Complete `sub_576770` (`0x00576770`).
///
/// `refill(outer, buffer + loaded, limit - loaded)` is the vtable slot at
/// `v9 + 20` (`sub_5766A0`'s sender path); `consume(remaining, buffer + written)`
/// is `sub_5766A0` with ECX/EBX; `move_tail(dst, src, remaining)` is
/// `sub_548660`.  The `abort` closure reads the live byte at `v9 + 31`.
/// Return is always 0 (`var_24` is never written on this path).
#[allow(clippy::too_many_arguments)]
pub fn sub_576770_upgrade<R, C, M, A>(
    state: &mut Sub576770UpState,
    mut abort: A,
    mut refill: R,
    mut consume: C,
    mut move_tail: M,
) -> i32
where
    A: FnMut() -> bool,
    R: FnMut(i32, i32, i32) -> i32,
    C: FnMut(i32, i32) -> i32,
    M: FnMut(i32, i32, i32),
{
    if abort() {
        state.loaded7 = 0;
    }
    if state.limit6 > state.loaded7 {
        let added = refill(
            state.outer0,
            state.buffer5.wrapping_add(state.loaded7),
            state.limit6.wrapping_sub(state.loaded7),
        );
        state.loaded7 = state.loaded7.wrapping_add(added);
    }
    if state.loaded7 != 0 {
        let mut remaining = state.loaded7;
        let mut written = 0i32;
        loop {
            let used = consume(remaining, state.buffer5.wrapping_add(written));
            if abort() {
                break;
            }
            if used == 0 {
                break;
            }
            remaining = remaining.wrapping_sub(used);
            written = written.wrapping_add(used);
            if !state.keep40 {
                break;
            }
        }
        if !abort() && written != 0 {
            move_tail(
                state.buffer5.wrapping_add(written),
                state.buffer5,
                remaining,
            );
            state.loaded7 = remaining;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004727E0 - VIV path builder
// ---------------------------------------------------------------------------

/// Complete `sub_4727E0` (`0x004727E0`).
///
/// The call order in the instruction stream is `sub_4734F0(a1)`,
/// `sub_472690(a1, out)`, `sub_4A0540(out)` (append a backslash unless the
/// path is empty or already ends in one), `sub_472780(a1)` and the literal
/// `".VIV"`.  `sub_472780` receives `a1`, not the return value of
/// `sub_4734F0`; the decompiled `v11` stored that return and was never used
/// afterwards.  Returns the last copied byte, always 0.
pub fn sub_4727e0_upgrade<E, F, S>(
    a1: i32,
    out: &mut String,
    mut ensure: E,
    mut fill: F,
    mut suffix: S,
) -> u8
where
    E: FnMut(i32) -> i32,
    F: FnMut(i32, &mut String),
    S: FnMut(i32) -> String,
{
    let _handle = ensure(a1);
    out.clear();
    fill(a1, out);
    if out.is_empty() || !out.ends_with('\\') {
        out.push('\\');
    }
    out.push_str(&suffix(a1));
    out.push_str(".VIV");
    0
}

// ---------------------------------------------------------------------------
// 0x0055DC50 - 104-byte slot poller
// ---------------------------------------------------------------------------

/// One `dword_9EDAF0 + 104*i` slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub55dc50UpSlot {
    pub present: bool,
    pub handle: u32,
}

/// Complete `sub_55DC50` (`0x0055DC50`).
///
/// `slot_addr = 0x9EDAF0_base + 104*(a1 & 31)`; `sub_56E610` and
/// `sub_56E630` receive `slot_addr + 0x1C` in EAX, `sub_55D240` receives the
/// slot pointer in EAX and `a1` in EDX, the clock branch calls
/// `sub_5467E0(EAX=0)` then `sub_54A790()` and `sub_546790(EAX=1)`, the
/// blocking branch calls `sub_546B10` and `delay__2` with `slot+0x5C` in EAX,
/// and the final call `sub_55D810(a1, slot)` uses ECX for the slot pointer.
#[allow(clippy::too_many_arguments)]
pub fn sub_55dc50_upgrade<A, C, R, K, P, S, B, D, F>(
    slots: &mut [Sub55dc50UpSlot],
    slot_base: u32,
    a1: i32,
    mut acquire: A,
    mut check: C,
    mut release: R,
    mut clock: K,
    mut pump: P,
    mut set_pump: S,
    mut block_io: B,
    mut delay: D,
    mut finish: F,
) -> i32
where
    A: FnMut(u32) -> u32,
    C: FnMut(u32, i32) -> (i32, bool),
    R: FnMut(u32, u32),
    K: FnMut(i32) -> bool,
    P: FnMut(),
    S: FnMut(i32),
    B: FnMut(u32),
    D: FnMut(u32),
    F: FnMut(i32, u32) -> i32,
{
    let index = (a1 & 0x1F) as usize;
    if a1 == 0 || index >= slots.len() || !slots[index].present {
        return -3;
    }
    let slot_addr = slot_base.wrapping_add(104 * index as u32);
    let signal_addr = slot_addr.wrapping_add(0x1C);
    loop {
        let token = if slots[index].present {
            acquire(signal_addr)
        } else {
            0
        };
        let (status, poll_flag) = check(slot_addr, a1);
        let keep_going = status != 0 && poll_flag;
        if slots[index].present {
            release(signal_addr, token);
        }
        if keep_going {
            if clock(0) {
                pump();
                set_pump(1);
            } else {
                let handle = slots[index].handle;
                block_io(handle);
                delay(handle);
            }
        }
        if !keep_going {
            break;
        }
    }
    finish(a1, slot_addr)
}

// ---------------------------------------------------------------------------
// 0x0052E200 - stream block release
// ---------------------------------------------------------------------------

/// Stream fields read and written by `sub_52E200`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub52e200UpStream {
    pub lo: u32,
    pub hi: u32,
    pub field40: i32,
    pub field44: u32,
    pub field48: u32,
    pub field56: i32,
}

/// Complete `sub_52E200` (`0x0052E200`).
///
/// `lookup(handle)` stands for `sub_52C700(a1, &stream_out, &block_out)` and
/// receives the original handle (`a1` in EAX).  `detach` is
/// `sub_52C7B0(stream, block[1])`.  `critical(true)` is the enter and
/// `critical(false)` the leave of `stream->crit`.  The three error keys map
/// to the strings at 0x52E221, 0x52E24C and 0x52E268.
#[allow(clippy::too_many_arguments)]
pub fn sub_52e200_upgrade<L, D, C, F, E>(
    handle: i32,
    streams: &mut [Sub52e200UpStream],
    block: &mut [u32; 2],
    lookup: L,
    mut detach: D,
    mut critical: C,
    mut finish: F,
    mut error: E,
) where
    L: FnOnce(i32) -> Option<usize>,
    D: FnMut(usize, u32),
    C: FnMut(bool),
    F: FnMut(usize, u32),
    E: FnMut(&'static str),
{
    let Some(index) = lookup(handle) else {
        error("invalid stream handle");
        return;
    };
    if index >= streams.len() {
        error("invalid stream handle");
        return;
    }
    let stream = &mut streams[index];
    let address = block[0];
    if !(address >= stream.lo && stream.hi.wrapping_sub(8) >= address) {
        error("chunk does not belong to specified stream");
        return;
    }
    if block[0] == 0xFFFF_FFFE {
        error("chunk has already been released");
        return;
    }
    block[0] = 0xFFFF_FFFE;
    detach(index, block[1]);
    critical(true);
    let previous = stream.field40;
    if previous == 2 {
        stream.field40 = 1;
    }
    critical(false);
    if previous == 2 {
        let chosen = if stream.field56 != 0 {
            stream.field48
        } else {
            stream.field44
        };
        finish(index, chosen);
    }
}

// ---------------------------------------------------------------------------
// 0x00550CD0 - upload poll
// ---------------------------------------------------------------------------

/// Fields of `sub_550CD0`'s object (`a1`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub550cd0UpState {
    pub handle_43c: Option<u32>,
    pub value_440: u32,
    pub ready_444: u8,
    pub flag_466: u8,
}

/// The three globals `sub_550CD0` updates around the clock reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub550cd0UpTimer {
    pub last_4388: i32,
    pub delta_437c: i32,
    pub max_4380: i32,
}

/// Output layout of `sub_54F4E0(a1, handle, out)` that `sub_550CD0` reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub550cd0UpPoll {
    /// `v8` at `out + 0x24`: compared with `a1 + 0x440`.
    pub value: u32,
    /// `var_1C` at `out + 0x68`: bit 14 becomes byte `a1 + 0x444`.
    pub flag_word: u32,
}

/// Complete `sub_550CD0` (`0x00550CD0`).
///
/// Fixes the old model's unconditional `return 1`: after a matching value
/// the stream byte at `a1 + 0x466` decides.  When it is zero the function
/// returns 0 while keeping the handle and value; when non-zero it stores
/// `(flag_word & 0x4000) >> 8` into `a1 + 0x444` and returns 1.  Both
/// success paths return without leaving the critical section.  The vtable
/// call is slot `0x80` of the handle's vtable with `(handle, value_440)`.
#[allow(clippy::too_many_arguments)]
pub fn sub_550cd0_upgrade<N, V, L, E, P, Q>(
    this: i32,
    state: &mut Sub550cd0UpState,
    timer: &mut Sub550cd0UpTimer,
    mut now: N,
    mut vtable: V,
    mut leave: L,
    mut enter: E,
    mut poll: P,
    mut cleanup: Q,
) -> i32
where
    N: FnMut() -> i32,
    V: FnMut(u32, u32),
    L: FnMut(),
    E: FnMut(),
    P: FnMut(i32, u32) -> Option<Sub550cd0UpPoll>,
    Q: FnMut(),
{
    let Some(handle) = state.handle_43c else {
        return 1;
    };
    vtable(handle, state.value_440);
    let elapsed = now().wrapping_sub(timer.last_4388);
    timer.delta_437c = elapsed;
    if elapsed > timer.max_4380 {
        timer.max_4380 = elapsed;
    }
    leave();
    enter();
    timer.last_4388 = now();
    if let Some(result) = poll(this, handle) {
        if result.value == state.value_440 {
            state.handle_43c = Some(handle);
            if state.flag_466 != 0 {
                state.ready_444 = ((result.flag_word & 0x4000) >> 8) as u8;
                return 1;
            }
            return 0;
        }
        vtable(handle, result.value);
    }
    state.ready_444 = 0;
    state.value_440 = 0;
    state.handle_43c = None;
    timer.delta_437c = 0;
    leave();
    cleanup();
    0
}

// ---------------------------------------------------------------------------
// 0x00477220 - dword-strided table selection
// ---------------------------------------------------------------------------

/// Complete `sub_477220` (`0x00477220`).
///
/// The table at `unk_679522` is indexed as dwords and the wanted value is the
/// arithmetic high half `(entry >> 16)`.  `open` is
/// `sub_450FC0(EAX=1, EDX=&dword_7C4B80, ECX=&count, EBX=0)`; `apply` is
/// `sub_4510F0(EAX=0, EDX=&dword_7C4CDC, ECX=local, EBX=0)`; `load` is
/// `sub_473450(&local)`.  A miss returns the high half of the first entry.
pub fn sub_477220_upgrade<O, A, L>(
    wanted: i32,
    entries: &[u32],
    mut open: O,
    mut apply: A,
    mut load: L,
) -> (i32, i32, Option<usize>, i32)
where
    O: FnMut(i32, i32, i32, &mut i32) -> i32,
    A: FnMut(i32, &mut i32, i32, i32) -> i32,
    L: FnMut() -> i32,
{
    let mut count = 0i32;
    let mut result = open(1, 0x7C4B80, 0, &mut count);
    let mut selected = -1i32;
    let mut index = None;
    let mut state = 0i32;
    if count == 0 {
        state = 0;
        selected = -1;
        return (result, selected, index, state);
    }
    for i in 0..count {
        let entry = entries.get(i as usize).copied().unwrap_or(0);
        if ((entry as i32) >> 16) == wanted {
            selected = wanted;
            index = Some(i as usize);
            break;
        }
    }
    if selected == -1 {
        selected = (entries.first().copied().unwrap_or(0) as i32) >> 16;
        return (selected, selected, index, 0);
    }
    result = apply(0, &mut selected, 0, 0);
    if result != 0 {
        let loaded = load();
        state = if loaded == -1 { 0 } else { loaded };
        result = loaded;
    }
    (result, selected, index, state)
}

// ---------------------------------------------------------------------------
// 0x0055C610 - big-endian 24-bit sample block
// ---------------------------------------------------------------------------

/// Destination/global state used by `sub_55C610`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub55c610UpDst {
    /// `dst[7]`, the gate word compared with 8.
    pub field7: i32,
    /// Word at `dst + 0x430`.
    pub lo_430: u16,
    /// Word at `dst + 0x432`.
    pub hi_432: u16,
    /// `dst[271] != 0`: selects the 568FF0/54CA30/569020 callbacks.
    pub flag_271: bool,
    /// Byte at `dst + 0x461`.
    pub byte_461: u8,
    /// Dwords of `dst`, at least `a2 + 12 + a3` entries.
    pub words: Vec<u32>,
}

impl Default for Sub55c610UpDst {
    fn default() -> Self {
        Self {
            field7: 0,
            lo_430: 0,
            hi_432: 0,
            flag_271: false,
            byte_461: 0,
            words: Vec::new(),
        }
    }
}

/// Complete `sub_55C610` (`0x0055C610`).
///
/// `shared` is the byte array at `dword_A1133C`.  `dst_ptr == 0` selects
/// `default_dst` (`dword_9ED650`).  Returns the value left in EAX when the
/// assembly defines it: the incoming pointer on a failed gate, the
/// `sub_569020` return when `flag_271` is set, otherwise `None`.
#[allow(clippy::too_many_arguments)]
pub fn sub_55c610_upgrade<A, B, C, D>(
    dst_ptr: i32,
    dst: Option<&mut Sub55c610UpDst>,
    default_dst: &mut Sub55c610UpDst,
    shared: &mut Vec<u8>,
    gate_5c3908: i32,
    counter_5c3988: &mut i32,
    a2: usize,
    a3: i32,
    mut on_568ff0: A,
    mut on_54ca30: B,
    mut on_550960: C,
    mut on_569020: D,
) -> Option<i32>
where
    A: FnMut(),
    B: FnMut(),
    C: FnMut(),
    D: FnMut() -> i32,
{
    *counter_5c3988 = counter_5c3988.wrapping_add(1);
    let used_default = dst.is_none();
    let active = match dst {
        Some(d) => d,
        None => default_dst,
    };
    if gate_5c3908 != 7 || active.field7 > 8 {
        return Some(if dst_ptr == 0 && used_default {
            0
        } else {
            dst_ptr
        });
    }
    let a3 = a3.max(0) as usize;
    let high = a2.wrapping_add(a3).wrapping_sub(1) as i32;
    for i in 0..a3 {
        let base = (a2 + i) * 4;
        let b0 = shared.get(base).copied().unwrap_or(0) as u32;
        let b1 = shared.get(base + 1).copied().unwrap_or(0) as u32;
        let b2 = shared.get(base + 2).copied().unwrap_or(0) as u32;
        let value = (b0 << 16) | (b1 << 8) | b2;
        if let Some(slot) = active.words.get_mut(a2 + 12 + i) {
            *slot = value;
        }
    }
    if active.lo_430 as i32 > a2 as i32 {
        active.lo_430 = a2 as u16;
    }
    if (active.hi_432 as i32) < high {
        active.hi_432 = high as u16;
    }
    if active.flag_271 {
        on_568ff0();
        on_54ca30();
    }
    on_550960();
    if active.byte_461 == 0 {
        for i in 0..a3 {
            let value = active.words.get(a2 + 12 + i).copied().unwrap_or(0);
            let base = (a2 + i) * 4;
            if base + 2 < shared.len() {
                shared[base] = (value >> 16) as u8;
                shared[base + 1] = (value >> 8) as u8;
                shared[base + 2] = value as u8;
            }
        }
    }
    if active.flag_271 {
        Some(on_569020())
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x00448FC0 - cyclic track slide
// ---------------------------------------------------------------------------

/// A readable model of the `sub_448FC0` car object.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub448fc0UpState {
    pub flags_504: u8,
    pub pos_248: i32,
    pub vertical_12: f32,
    pub field20: i32,
    pub field24: i32,
    pub field28: i32,
    pub busy_470: i32,
    pub locked_46f: bool,
    pub opponent_5b0: Option<usize>,
}

impl Default for Sub448fc0UpState {
    fn default() -> Self {
        Self {
            flags_504: 0,
            pos_248: 0,
            vertical_12: 0.0,
            field20: 0,
            field24: 0,
            field28: 0,
            busy_470: 0,
            locked_46f: false,
            opponent_5b0: None,
        }
    }
}

/// Complete `sub_448FC0` (`0x00448FC0`).
///
/// The function always returns `a1` (also on every early exit).  `mode` is
/// `dword_7C4BF4`; in mode 3 the two `sub_401770` checks receive the
/// opponent pointer first and `a1` second.  `sub_448C20(a1, new_pos)` is
/// followed by `sub_439AB0(a1 + 8, pos, &pos)`; a true result multiplies the
/// pitch speed by `flt_593131 = 0.5`.
#[allow(clippy::too_many_arguments)]
pub fn sub_448fc0_upgrade<O, S, M, A>(
    state: &mut Sub448fc0UpState,
    self_ptr: i32,
    delta: i32,
    reverse: bool,
    enabled_853b58: bool,
    mode: i32,
    total_65a9d0: i32,
    pitch_speed: f32,
    mut opponent_blocking: O,
    mut self_blocking: S,
    mut on_move: M,
    mut above_zero: A,
    mut on_448680: impl FnMut(),
) -> i32
where
    O: FnMut(usize) -> bool,
    S: FnMut(&Sub448fc0UpState) -> bool,
    M: FnMut(i32),
    A: FnMut(i32) -> bool,
{
    if state.busy_470 != 0 || state.locked_46f || !enabled_853b58 {
        return self_ptr;
    }
    if mode == 3 {
        if state.flags_504 & 0x20 != 0 {
            if let Some(opponent) = state.opponent_5b0 {
                if opponent_blocking(opponent) {
                    return self_ptr;
                }
            }
        }
        if state.flags_504 & 1 != 0 && self_blocking(state) {
            return self_ptr;
        }
    }
    let dir = if reverse { -1 } else { 1 };
    let step = delta.wrapping_mul(dir);
    let raw = state.pos_248.wrapping_add(step);
    let new_pos = if step < 0 {
        if raw < 0 {
            total_65a9d0.wrapping_add(raw)
        } else {
            raw
        }
    } else if raw >= total_65a9d0 {
        raw.wrapping_sub(total_65a9d0)
    } else {
        raw
    };
    on_move(new_pos);
    state.pos_248 = new_pos;
    let scale = if above_zero(new_pos) { 0.5f32 } else { 1.0f32 };
    state.vertical_12 += pitch_speed * scale;
    state.field20 = 0;
    state.field24 = 0;
    state.field28 = 0;
    on_448680();
    state.busy_470 = 32;
    self_ptr
}

// ---------------------------------------------------------------------------
// 0x004E6C30 - particle spawn and recursive children
// ---------------------------------------------------------------------------

/// Input record for `sub_4E6C30`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4e6c30UpInput {
    pub id: i32,
    pub field12: f32,
    pub field16: f32,
    pub field24: f32,
    pub a3: i32,
    pub a4: i32,
    pub a5: f32,
}

/// The fields of the newly allocated particle object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub4e6c30UpObject {
    pub id: i32,
    pub life_8: f32,
    pub field3_12: f32,
    pub field4_16: f32,
    pub field6_24: f32,
    pub field7_28: i32,
    pub nested_20: i32,
    pub nested_24: i32,
    pub matrix_20: f32,
}

/// One recursive `sub_4E6C30` call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4e6c30UpCall {
    pub a1: usize,
    pub a2: i32,
    pub a3: i32,
    pub a4: i32,
    pub a5: f32,
}

/// Complete `sub_4E6C30` (`0x004E6C30`).
///
/// `alloc` is `sub_4E6BD0`; `roll` is `sub_5474D8`; `xy` and `z` are
/// `sub_5471E0`/`sub_5471C0` evaluated on `field3`; `matrix` is
/// `sub_4CD600(obj + 16)` and returns the value written at `obj + 20`.
/// `recursive` is called once or twice with the exact arguments of the tail
/// calls and its return is accumulated into `obj + 0x1C`.
pub fn sub_4e6c30_upgrade<A, R, X, Y, Z, Q>(
    input: Sub4e6c30UpInput,
    mut alloc: A,
    mut roll: R,
    mut xy: X,
    mut z: Y,
    mut matrix: Z,
    mut recursive: Q,
) -> (
    i32,
    Option<Sub4e6c30UpObject>,
    Option<usize>,
    Vec<Sub4e6c30UpCall>,
)
where
    A: FnMut() -> Option<usize>,
    R: FnMut() -> u64,
    X: FnMut(f32) -> f32,
    Y: FnMut(f32) -> f32,
    Z: FnMut(i32) -> f32,
    Q: FnMut(Sub4e6c30UpCall) -> i32,
{
    let mut calls = Vec::new();
    if input.a4 == 0 {
        return (0, None, None, calls);
    }
    let Some(ptr) = alloc() else {
        return (0, None, None, calls);
    };
    let offset = (roll() % 5) as i32 - 2;
    let field3 = ((input.a5 as f64 * (1.0 / 360.0) * offset as f64) as f32) + input.field12;
    let field4 = xy(field3) * 40.0 + input.field16;
    let field6 = z(field3) * 40.0 + input.field24;
    let matrix_value = matrix(16);
    let life = ((1.0 - input.a4 as f64 / 40.0) * 3.0) as f32;
    let mut object = Sub4e6c30UpObject {
        id: input.id,
        life_8: life,
        field3_12: field3,
        field4_16: field4,
        field6_24: field6,
        field7_28: 0,
        nested_20: 0,
        nested_24: 0,
        matrix_20: matrix_value,
    };
    let nested = input.a4 == input.a3 && input.a4 > 0 && roll() % input.a4 as u64 != 0;
    if nested {
        let a3_first = (input.a3 as f64 * 0.75).round() as i32;
        let call1 = Sub4e6c30UpCall {
            a1: ptr,
            a2: (ptr as i32).wrapping_add(0x20),
            a3: a3_first,
            a4: input.a4 - 1,
            a5: 9.0,
        };
        calls.push(call1);
        object.field7_28 = object.field7_28.wrapping_add(recursive(call1));
        let a3_second = (input.a3 as f64 * 0.3).round() as i32;
        let call2 = Sub4e6c30UpCall {
            a1: ptr,
            a2: (ptr as i32).wrapping_add(0x24),
            a3: a3_second,
            a4: input.a4 >> 1,
            a5: 18.0,
        };
        calls.push(call2);
        object.field7_28 = object.field7_28.wrapping_add(recursive(call2));
    } else {
        let call = Sub4e6c30UpCall {
            a1: ptr,
            a2: (ptr as i32).wrapping_add(0x20),
            a3: input.a3,
            a4: input.a4 - 1,
            a5: 9.0,
        };
        calls.push(call);
        object.field7_28 = object.field7_28.wrapping_add(recursive(call));
    }
    (1, Some(object), Some(ptr), calls)
}

// ---------------------------------------------------------------------------
// 0x00442290 - cached transform refresh
// ---------------------------------------------------------------------------

/// `sub_442290` state fields that survive the call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub442290UpState {
    pub field_92: i32,
    pub field_276: i32,
    pub object_5c: i32,
}

/// Complete `sub_442290` (`0x00442290`).
///
/// The second argument (`EDX`) selects `byte_7C4B84` instead of
/// `byte_7C4B30`; `[selector + 0x50]` is passed to `sub_450B50` together
/// with `dword_7C4CDC` and the three stack outputs.  The success pointer
/// stored at `a1 + 0x114` is the constant `0x66198C`, not 1.  The cleanup
/// path is `sub_4EF160` on `[a1 + 0x5C]`, then
/// `sub_4ED8A0(EAX=[a1+0x5C], EDX=var_8, stack 1.0f)` and
/// `sub_545B30(EAX=var_8)` whose return is the function's return.
#[allow(clippy::too_many_arguments)]
pub fn sub_442290_upgrade<B, S, C, W, F>(
    a1: i32,
    flag_edx: bool,
    state: &mut Sub442290UpState,
    buf_50: i32,
    dword_7c4cdc: i32,
    mut build: B,
    mut store: S,
    mut cleanup: C,
    mut set_scale: W,
    mut free: F,
) -> i32
where
    B: FnMut(i32, i32, i32) -> Option<(Vec<u8>, Vec<u8>, i32, i32)>,
    S: FnMut(&[u8], &[u8]),
    C: FnMut(i32),
    W: FnMut(i32, i32, f32),
    F: FnMut(i32) -> i32,
{
    if a1 == 0 || state.field_92 == 0 {
        return a1;
    }
    let selector = if flag_edx { 0x7C4B84 } else { 0x7C4B30 };
    state.field_276 = 0;
    let Some((first, second, var_8, _var_4)) = build(buf_50, dword_7c4cdc, selector) else {
        return 0;
    };
    store(&first, &second);
    state.field_276 = 0x66198C;
    if var_8 != 0 {
        let object_5c = state.object_5c;
        cleanup(object_5c);
        set_scale(object_5c, var_8, 1.0);
        return free(var_8);
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x00462DA0 - profile mode advance
// ---------------------------------------------------------------------------

/// Complete `sub_462DA0` (`0x00462DA0`).
///
/// Mode 3 sets `*a2 = 1` and returns 2.  For mode 1, a non-zero
/// `sub_4819F0` equal to `expected` sets `*a2` and returns 2, a mismatch
/// returns 2 with `*a2 = 0`.  A zero `sub_4819F0` always runs
/// `sub_451060`, `sub_4523D0`, the 0x200-byte -1 memset at
/// `base + (record_index << 9)`, `sub_4512C0`, `sub_451090`, and whenever
/// `sub_451090 != 0 && sub_452BB0 != 0` also `sub_4514A0`; it then sets
/// `*a2 = 1` and returns 3.  There is no load-success gate around this path.
#[allow(clippy::too_many_arguments)]
pub fn sub_462da0_upgrade<CH, F, G, B, M, I, J, K>(
    mode: i32,
    expected: i32,
    check_existing: CH,
    record_index: i32,
    mut on_451060: F,
    mut on_4523d0: G,
    mut on_memset: B,
    mut on_4512c0: M,
    mut on_451090: I,
    mut on_452bb0: J,
    mut on_4514a0: K,
) -> (i32, bool, i32)
where
    CH: FnOnce() -> i32,
    F: FnMut(i32, i32, i32, i32) -> i32,
    G: FnMut(i32) -> i32,
    B: FnMut(i32, i32, i32),
    M: FnMut(i32, i32, i32),
    I: FnMut(i32, i32) -> i32,
    J: FnMut(i32) -> i32,
    K: FnMut(i32, i32),
{
    if mode == 3 {
        return (2, true, record_index);
    }
    if mode != 1 {
        return (0, false, record_index);
    }
    let existing = check_existing();
    if existing != 0 {
        return (2, existing == expected, record_index);
    }
    let _ = on_451060(0x7C4B80, 0x7C4CE0, 0, 0);
    let _ = on_4523d0(0);
    on_memset(record_index, -1, 0x200);
    let new_record_index = -1;
    on_4512c0(0, 0x7C4CE0, 0xC0);
    let loaded = on_451090(0x7C4B80, 0);
    if loaded != 0 && on_452bb0(0xC0) != 0 {
        on_4514a0(0x7C4B80, 0x7C4CE0);
    }
    (3, true, new_record_index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn upgrade9_sub_450220_modes_and_readback() {
        let mut table = [0i32; 2];
        let log = RefCell::new(Vec::<String>::new());
        let h = sub_450220_upgrade(
            0,
            &mut table,
            |index, buf| {
                log.borrow_mut().push(format!("build:{index}"));
                buf.push_str("data\\x.bin");
            },
            |path| {
                log.borrow_mut().push(format!("exists:{path}"));
                false
            },
            |index, path, mode| {
                log.borrow_mut().push(format!("open:{index}:{path}:{mode}"));
                0x41
            },
        );
        assert_eq!(h, 0x41);
        assert_eq!(table[0], 0x41);
        assert_eq!(
            log.borrow().as_slice(),
            [
                "build:0".to_string(),
                "exists:data\\x.bin".to_string(),
                "open:0:data\\x.bin:w+b".to_string()
            ]
        );
        // Existing slot: no callback at all.
        let cached = sub_450220_upgrade(
            0,
            &mut table,
            |_, _| panic!("build must not run"),
            |_| panic!("exists must not run"),
            |_, _, _| panic!("open must not run"),
        );
        assert_eq!(cached, 0x41);
        // Existing file selects the r+b literal seen at 0x450262.
        let mut table2 = [0i32; 1];
        let mode = RefCell::new(String::new());
        let h2 = sub_450220_upgrade(
            0,
            &mut table2,
            |_, buf| buf.push_str("y"),
            |_| true,
            |_, _, mode_str| {
                *mode.borrow_mut() = mode_str.to_string();
                0
            },
        );
        assert_eq!(h2, 0);
        assert_eq!(mode.borrow().as_str(), "r+b");
        assert_eq!(table2[0], 0);
    }

    #[test]
    fn upgrade9_sub_41ec50_full_segment_and_matrix() {
        let records = [
            Sub41ec50UpRecord {
                pos: [65536, 131072, -65536],
                edge: [1, 2, 3, 4],
            },
            Sub41ec50UpRecord {
                pos: [0, 65536, 262144],
                edge: [5, 6, 7, 8],
            },
        ];
        let out = sub_41ec50_upgrade(&records, 2, 6, 0, 3, 0xAAAA, 0xBBBB).unwrap();
        assert_eq!(out.a3, 0xAAAA);
        assert_eq!(out.a5, 0xBBBB);
        assert!(approx(out.frac, 0.5));
        assert!(approx(out.edge_a[0], 4.0 / 65536.0));
        assert!(approx(out.edge_a[1], 8.0 / 65536.0));
        assert!(approx(out.edge_a[2], 12.0 / 65536.0));
        assert!(approx(out.edge_a[3], 16.0 / 65536.0));
        assert!(approx(out.edge_b[0], 20.0 / 65536.0));
        assert!(approx(out.edge_b[3], 32.0 / 65536.0));
        assert_eq!(out.pos_a, [1.0, 2.0, -1.0]);
        assert_eq!(out.pos_b, [0.0, 1.0, 4.0]);
        assert!(approx(out.interp4[0], 3.0 / 16384.0));
        assert!(approx(out.interp4[1], 4.0 / 16384.0));
        assert!(approx(out.interp4[2], 5.0 / 16384.0));
        assert!(approx(out.interp4[3], 6.0 / 16384.0));
        assert!(approx(out.interp3[0], 0.5));
        assert!(approx(out.interp3[1], 1.5));
        assert!(approx(out.interp3[2], 1.5));

        // Exact 3x3 matrix from the complete sub_5072D0 tail.
        let d = 268_435_456.0f32; // 16384^2
        assert!(approx(out.matrix[0], 1.0 - 82.0 / d));
        assert!(approx(out.matrix[1], 84.0 / d));
        assert!(approx(out.matrix[2], -18.0 / d));
        assert!(approx(out.matrix[3], -36.0 / d));
        assert!(approx(out.matrix[4], 1.0 - 68.0 / d));
        assert!(approx(out.matrix[5], 76.0 / d));
        assert!(approx(out.matrix[6], 78.0 / d));
        assert!(approx(out.matrix[7], 4.0 / d));
        assert!(approx(out.matrix[8], 1.0 - 50.0 / d));
        assert_eq!(out.matrix, sub_41ec50_matrix(out.interp4));

        // Mode 2 at the final segment returns 0 (None here).
        assert!(sub_41ec50_upgrade(&records, 2, 6, 2, 6, 0, 1).is_none());
        // transition_count 3: segment 2 wraps modulo span 2 to segment 0,
        // and frame % 6 == 0 gives fraction 0.
        let records3 = [records[0], records[1], records[1]];
        let out3 = sub_41ec50_upgrade(&records3, 3, 6, 0, 12, 0, 1).unwrap();
        assert_eq!(out3.frac, 0.0);
        assert!(approx(out3.interp4[0], out3.edge_a[0]));
    }

    #[test]
    fn upgrade9_sub_557390_defaults_counter_and_call_args() {
        let mut global = Sub557390UpGlobal::default();
        let mut task = Sub557390UpTask::default();
        let events = RefCell::new(Vec::<&'static str>::new());
        let result = sub_557390_upgrade(
            &mut global,
            Some(&mut task),
            0x1234,
            true,
            0x77,
            0x55,
            || events.borrow_mut().push("init"),
            || events.borrow_mut().push("inc"),
            || events.borrow_mut().push("dec"),
            |a4, a3| {
                events.borrow_mut().push("call");
                assert_eq!(a4, 0x55);
                assert_eq!(a3, 0x77);
                0
            },
        );
        assert_eq!(result, 0);
        assert!(global.inited);
        assert_eq!(global.count, 0);
        assert_eq!(task.w46, 2);
        assert_eq!(task.w48, 4);
        assert_eq!(task.w50, 6);
        assert_eq!(task.f24, 0x557310);
        assert_eq!(task.f28, 0x557310);
        assert_eq!(task.f32_, 0x557310);
        assert_eq!(task.f36, 0x557310);
        assert_eq!(task.f8, 0x1234);
        assert_eq!(task.f52, 0);
        assert_eq!(*events.borrow(), ["init", "inc", "call", "dec"]);

        // Non-zero callback result keeps the counter incremented.
        let mut global = Sub557390UpGlobal {
            inited: true,
            count: 1,
        };
        let mut task = Sub557390UpTask {
            w46: 9,
            f24: 0x111,
            ..Sub557390UpTask::default()
        };
        let result = sub_557390_upgrade(
            &mut global,
            Some(&mut task),
            0x22,
            true,
            1,
            2,
            || panic!("already initialised"),
            || panic!("no increment hook"),
            || panic!("no decrement hook"),
            |_, _| 7,
        );
        assert_eq!(result, 7);
        assert_eq!(global.count, 2);
        assert_eq!(task.w46, 9);
        assert_eq!(task.f24, 0x111);
        assert_eq!(task.w48, 4);

        // Zero result at count == 1 drops to zero and fires the decrement hook.
        let mut global = Sub557390UpGlobal {
            inited: true,
            count: 1,
        };
        let dec = Cell::new(0);
        let result = sub_557390_upgrade(
            &mut global,
            None,
            0,
            true,
            3,
            4,
            || panic!("already initialised"),
            || panic!("no increment hook"),
            || dec.set(dec.get() + 1),
            |a4, a3| {
                assert_eq!((a4, a3), (4, 3));
                0
            },
        );
        assert_eq!(result, 0);
        assert_eq!(global.count, 1);
        assert_eq!(dec.get(), 0);

        global.count = 0;
        let result = sub_557390_upgrade(
            &mut global,
            Some(&mut task),
            0x22,
            true,
            3,
            4,
            || panic!("already initialised"),
            || {},
            || dec.set(dec.get() + 1),
            |_, _| 0,
        );
        assert_eq!(result, 0);
        assert_eq!(global.count, 0);
        assert_eq!(dec.get(), 1);
    }

    #[test]
    fn upgrade9_sub_429f20_register_arguments_and_globals() {
        let mut work_args = Vec::new();
        let mut tail = Vec::new();
        let out = sub_429f20_upgrade(
            true,
            true,
            0x1111,
            0x2222,
            |arg| work_args.push(arg),
            |name, eax| tail.push((name, eax)),
        );
        assert_eq!(out.passes, 128);
        assert_eq!(work_args.len(), 128);
        assert_eq!(work_args[0], 127);
        assert_eq!(work_args[127], 0);
        assert_eq!(work_args, (0..=127).rev().collect::<Vec<i32>>());
        assert_eq!(
            tail,
            [
                ("54AFF0", Some(0)),
                ("54A8AC", Some(-1)),
                ("420630", None),
                ("42E750", None),
                ("420470", None),
                ("54A5F0", Some(127)),
                ("525180", None),
                ("430130", Some(0)),
                ("430130", Some(1)),
                ("414640", None),
            ]
        );
        assert_eq!(out.ret, 0x2222);
        assert_eq!(out.byte_5aebf1, 1);
        assert_eq!(out.byte_5aebf2, 1);
        assert_eq!(out.dword_7c3d00, 0x1111);
        assert_eq!(out.dword_7c3d04, 0x2222);

        let mut tail2 = Vec::new();
        let out2 = sub_429f20_upgrade(
            false,
            false,
            5,
            6,
            |_| {},
            |name, eax| tail2.push((name, eax)),
        );
        assert_eq!(out2.passes, 128);
        assert_eq!(
            tail2,
            [
                ("420470", None),
                ("54A5F0", Some(127)),
                ("525180", None),
                ("430130", Some(0)),
                ("430130", Some(1)),
                ("414640", None),
            ]
        );
        assert_eq!(out2.ret, 6);
    }

    #[test]
    fn upgrade9_sub_4668e0_block_pointers_calibration_and_terminator() {
        let ids = [0i8, 1, -1];
        let result = sub_4668e0_upgrade(
            &ids,
            true,
            |id, block| {
                if id == 0 {
                    None
                } else {
                    assert_eq!(block, 0x682C08);
                    Some(Sub4668e0UpDevice {
                        x: 100,
                        y: 500,
                        extra: 1,
                    })
                }
            },
            |arg| {
                assert_eq!(arg, 15);
                0
            },
            |block, size| {
                assert_eq!(block, 0x682B84);
                assert_eq!(size, 0x84);
            },
        );
        assert_eq!(result.flags, 0x04 | 0x02 | 0x10);
        assert_eq!(result.terminator, 0x6833CA);
        assert_eq!(result.queries, [(0, 0x682B84), (1, 0x682C08)]);
        assert_eq!(result.calibration_args, [15]);
        assert_eq!(result.cleared, [(0x682B84, 0x84, [127i32; 8])]);

        let mut calibrations = 0;
        let result = sub_4668e0_upgrade(
            &ids,
            false,
            |id, _| {
                if id == 1 {
                    Some(Sub4668e0UpDevice {
                        x: 1000,
                        y: 0,
                        extra: 9,
                    })
                } else {
                    None
                }
            },
            |_| {
                calibrations += 1;
                0
            },
            |_, _| {},
        );
        assert_eq!(result.flags, 0);
        assert!(result.calibration_args.is_empty());
        assert_eq!(calibrations, 0);
        assert_eq!(result.cleared.len(), 1);

        let ids2 = [1i8, -1];
        let result = sub_4668e0_upgrade(
            &ids2,
            true,
            |_, _| {
                Some(Sub4668e0UpDevice {
                    x: 0,
                    y: 0,
                    extra: 0,
                })
            },
            |arg| {
                assert_eq!(arg, 15);
                3
            },
            |_, _| {},
        );
        assert_eq!(result.flags, 0);
        assert_eq!(result.calibration_args, [15]);

        let ids3 = [1i8, 2, -1];
        let mut calls = 0;
        let result = sub_4668e0_upgrade(
            &ids3,
            true,
            |_, _| {
                Some(Sub4668e0UpDevice {
                    x: 0,
                    y: 200,
                    extra: 0,
                })
            },
            |_| {
                calls += 1;
                0
            },
            |_, _| {},
        );
        assert_eq!(calls, 1);
        assert_eq!(result.calibration_args, [15]);
        assert_eq!(result.flags, 0x06);
        assert_eq!(result.terminator, 0x6833CA);
    }

    #[test]
    fn upgrade9_sub_47cb90_quotient_probe_and_zero_eax() {
        let events = RefCell::new(Vec::<String>::new());
        let mut cycle = 0i32;
        let (flag, ret) = sub_47cb90_upgrade(
            1,
            0,
            5,
            &mut cycle,
            0x42,
            || events.borrow_mut().push("mode3".to_string()),
            |v| events.borrow_mut().push(format!("481e20:{v}")),
            || events.borrow_mut().push("492760".to_string()),
            |eax, ecx| events.borrow_mut().push(format!("47c7e0:{eax}:{ecx}")),
            |eax| events.borrow_mut().push(format!("49ea00:{eax}")),
        );
        assert!(flag);
        assert_eq!(ret, 5);
        assert_eq!(
            *events.borrow(),
            [
                "mode3".to_string(),
                "481e20:66".to_string(),
                "492760".to_string(),
                "49ea00:0".to_string()
            ]
        );

        let mut cycle = 0i32;
        let calls = RefCell::new(Vec::<&'static str>::new());
        let (flag, ret) = sub_47cb90_upgrade(
            1,
            0,
            5,
            &mut cycle,
            0,
            || calls.borrow_mut().push("mode3"),
            |_| calls.borrow_mut().push("481e20"),
            || calls.borrow_mut().push("492760"),
            |_, _| calls.borrow_mut().push("47c7e0"),
            |_| calls.borrow_mut().push("49ea00"),
        );
        assert!(!flag);
        assert_eq!(ret, 0);
        assert_eq!(*calls.borrow(), ["mode3", "49ea00"]);

        let mut cycle = 3i32;
        let ev = RefCell::new(Vec::<String>::new());
        let (flag, ret) = sub_47cb90_upgrade(
            1,
            7,
            7,
            &mut cycle,
            1,
            || panic!("no mode3"),
            |_| panic!("no 481e20"),
            || panic!("no 492760"),
            |eax, ecx| ev.borrow_mut().push(format!("{eax}:{ecx}")),
            |eax| ev.borrow_mut().push(format!("ea{eax}")),
        );
        assert!(!flag);
        assert_eq!(ret, 0);
        assert_eq!(cycle, 2);
        assert_eq!(*ev.borrow(), ["2:4".to_string(), "ea0".to_string()]);

        let mut cycle = 0i32;
        let ev = RefCell::new(Vec::<String>::new());
        let (flag, ret) = sub_47cb90_upgrade(
            1,
            2,
            1,
            &mut cycle,
            1,
            || panic!("no mode3"),
            |_| panic!("no 481e20"),
            || panic!("no 492760"),
            |_, _| panic!("no 47c7e0"),
            |eax| ev.borrow_mut().push(format!("ea{eax}")),
        );
        assert!(flag);
        assert_eq!(ret, 0);
        assert_eq!(*ev.borrow(), ["ea0"]);

        let mut cycle = 5i32;
        let ev = RefCell::new(Vec::<String>::new());
        let (flag, ret) = sub_47cb90_upgrade(
            1,
            0,
            0,
            &mut cycle,
            1,
            || panic!("no mode3"),
            |_| panic!("no 481e20"),
            || panic!("no 492760"),
            |eax, ecx| ev.borrow_mut().push(format!("{eax}:{ecx}")),
            |eax| ev.borrow_mut().push(format!("ea{eax}")),
        );
        assert!(!flag);
        assert_eq!(ret, 0);
        assert_eq!(cycle, 1);
        assert_eq!(*ev.borrow(), ["1:4".to_string(), "ea0".to_string()]);

        let mut cycle = 0i32;
        let eax_seen = Cell::new(-1);
        let (flag, ret) = sub_47cb90_upgrade(
            3,
            0,
            5,
            &mut cycle,
            0,
            || panic!("no mode3"),
            |_| panic!("no 481e20"),
            || panic!("no 492760"),
            |_, _| panic!("no 47c7e0"),
            |eax| eax_seen.set(eax),
        );
        assert!(flag);
        assert_eq!(ret, 0);
        assert_eq!(eax_seen.get(), 0);
    }

    #[test]
    fn upgrade9_sub_511fa0_refill_hooks_and_wrap() {
        let mut player = Sub511fa0UpPlayer {
            cursor: 31,
            lanes: [[0u8; 32]; 4],
        };
        player.lanes[0][31] = 0xA1;
        player.lanes[1][31] = 0xB2;
        player.lanes[2][31] = 0xC3;
        player.lanes[3][31] = 0xD4;
        let mut mode3 = 0;
        let played = RefCell::new(Vec::<i32>::new());
        let (bytes, ret) = sub_511fa0_upgrade(
            2,
            &mut player,
            || panic!("cursor is not zero"),
            false,
            1,
            0,
            true,
            &mut mode3,
            |p| p == 2,
            |p| played.borrow_mut().push(p),
        );
        assert_eq!(bytes, [0xA1, 0xB2, 0xC3, 0xD4]);
        assert_eq!(ret, 2);
        assert_eq!(player.cursor, 0);
        assert_eq!(mode3, 0);
        assert_eq!(*played.borrow(), [2]);

        let mut player = Sub511fa0UpPlayer::default();
        let mut lanes = [[0u8; 32]; 4];
        lanes[0][0] = 7;
        lanes[1][0] = 8;
        lanes[2][0] = 9;
        lanes[3][0] = 10;
        let refills = Cell::new(0);
        let played = RefCell::new(Vec::<i32>::new());
        let mut mode3 = 0;
        let (bytes, ret) = sub_511fa0_upgrade(
            1,
            &mut player,
            || {
                refills.set(refills.get() + 1);
                lanes
            },
            true,
            2,
            1,
            true,
            &mut mode3,
            |p| p == 0,
            |p| played.borrow_mut().push(p),
        );
        assert_eq!(bytes, [7, 8, 9, 10]);
        assert_eq!(ret, 1);
        assert_eq!(player.cursor, 1);
        assert_eq!(refills.get(), 1);
        assert_eq!(*played.borrow(), [0]);

        let mut player = Sub511fa0UpPlayer::default();
        let played = RefCell::new(Vec::<i32>::new());
        let mut mode3 = 0;
        let (bytes, ret) = sub_511fa0_upgrade(
            1,
            &mut player,
            || panic!("refill must not run"),
            false,
            2,
            0,
            true,
            &mut mode3,
            |p| p == 0,
            |p| played.borrow_mut().push(p),
        );
        assert_eq!(bytes, [0, 0, 0, 0]);
        assert_eq!(ret, 1);
        assert_eq!(player.cursor, 1);
        assert_eq!(mode3, 3);
        assert!(played.borrow().is_empty());

        let mut player = Sub511fa0UpPlayer {
            cursor: 1,
            ..Sub511fa0UpPlayer::default()
        };
        let played = RefCell::new(Vec::<i32>::new());
        let mut mode3 = 0;
        let _ = sub_511fa0_upgrade(
            4,
            &mut player,
            || panic!("no refill"),
            true,
            2,
            4,
            true,
            &mut mode3,
            |p| p == 0,
            |p| played.borrow_mut().push(p),
        );
        assert_eq!(*played.borrow(), [0]);
        let mut player = Sub511fa0UpPlayer {
            cursor: 1,
            ..Sub511fa0UpPlayer::default()
        };
        let played = RefCell::new(Vec::<i32>::new());
        let _ = sub_511fa0_upgrade(
            4,
            &mut player,
            || panic!("no refill"),
            true,
            1,
            4,
            true,
            &mut mode3,
            |_| false,
            |p| played.borrow_mut().push(p),
        );
        assert!(played.borrow().is_empty());
    }

    #[test]
    fn upgrade9_sub_517070_label_order_menu_and_hostonly() {
        let mut rows = vec![
            Sub517070UpRow {
                exists: true,
                flags: 0x83,
                name_ptr: 0x1000,
            },
            Sub517070UpRow {
                exists: true,
                flags: 0x81,
                name_ptr: 0x2000,
            },
            Sub517070UpRow {
                exists: false,
                flags: 0x55,
                name_ptr: 0x3000,
            },
        ];
        let (ret, trace) = sub_517070_upgrade(&mut rows, 0, 0x77, true, 5, |name, label, sel| {
            name == 0x1000 && label == "LOCATION_DIR_BUTTON" && sel == 5
        });
        assert_eq!(ret, 70);
        assert_eq!(rows[0].flags, 0x83);
        assert_eq!(rows[1].flags, 0x80);
        assert_eq!(rows[2].flags, 0x55);
        assert_eq!(trace.len(), 15);
        assert_eq!(trace[0].1, "LOCATION_TRACKS_LIST");
        assert_eq!(trace[1].1, "LOCATION_LAPS_BUTTON");
        assert_eq!(trace[2].1, "LOCATION_LAPS_CASCADE");
        assert_eq!(trace[3].1, "LOCATION_DIR_BUTTON");
        assert_eq!(trace[4].1, "LOCATION_TRACKS_LIST");
        assert_eq!(trace[4].0, 0x2000);
        assert!(trace.iter().all(|t| t.2 == 5));

        let mut rows = vec![
            Sub517070UpRow {
                exists: true,
                flags: 0x02,
                name_ptr: 9,
            },
            Sub517070UpRow {
                exists: true,
                flags: 0x12,
                name_ptr: 10,
            },
            Sub517070UpRow {
                exists: false,
                flags: 0,
                name_ptr: 11,
            },
        ];
        let (ret, trace) = sub_517070_upgrade(&mut rows, 0, 0x77, false, 0, |name, label, sel| {
            name == 9 && label == "hostonly" && sel == 0x77
        });
        assert_eq!(ret, 70);
        assert_eq!(rows[0].flags, 0x03);
        assert_eq!(rows[1].flags, 0x12);
        assert_eq!(trace.len(), 2);
        assert!(trace.iter().all(|t| t.1 == "hostonly" && t.2 == 0x77));

        let mut rows = vec![Sub517070UpRow {
            exists: true,
            flags: 0x83,
            name_ptr: 1,
        }];
        let (_, trace) = sub_517070_upgrade(&mut rows, 0, 1, true, 0, |_, _, _| {
            panic!("mode 0 must skip checks")
        });
        assert!(trace.is_empty());
        assert_eq!(rows[0].flags, 0x82);

        let mut rows = vec![Sub517070UpRow {
            exists: false,
            flags: 0xFF,
            name_ptr: 0,
        }];
        let (ret, trace) =
            sub_517070_upgrade(&mut rows, 3, 0, true, 9, |_, _, _| panic!("missing row"));
        assert_eq!(ret, 105);
        assert!(trace.is_empty());
        assert_eq!(rows[0].flags, 0xFF);
    }

    #[test]
    fn upgrade9_sub_521060_phase_registers_and_grid() {
        let mut state = Sub521060UpState {
            state_5bf268: 9,
            flag_5bf26c: 7,
            flag_5bf270: 7,
            byte_857500: 3,
            ..Sub521060UpState::default()
        };
        let phases = RefCell::new(Vec::<Sub521060UpCall>::new());
        let reset = RefCell::new(Vec::<Sub521060UpCall>::new());
        let r_count = Cell::new(0);
        let calls = sub_521060_upgrade(
            true,
            0x1234,
            &mut state,
            |call| phases.borrow_mut().push(call.clone()),
            || r_count.set(r_count.get() + 1),
            |call| reset.borrow_mut().push(call.clone()),
        );
        assert_eq!(calls.len(), 3);
        assert_eq!(r_count.get(), 1);
        assert_eq!(phases.borrow().len(), 2);
        assert_eq!(reset.borrow().len(), 1);
        let first = &calls[0];
        assert_eq!(
            (first.target, first.eax, first.edx, first.ecx, first.ebx),
            ("4FBF90", 60, 5, 0x1234, 0)
        );
        assert_eq!((first.flag_26c, first.flag_270), (1, 1));
        let mid = &calls[1];
        assert_eq!(
            (mid.target, mid.eax, mid.edx, mid.ecx, mid.ebx),
            ("51CC70", 7, 6, 0, 0)
        );
        assert_eq!((mid.flag_26c, mid.flag_270), (1, 1));
        let last = &calls[2];
        assert_eq!(
            (last.target, last.eax, last.edx, last.ecx, last.ebx),
            ("4FBF90", 60, 6, 0, 0)
        );
        assert_eq!((last.flag_26c, last.flag_270), (1, 0));

        assert_eq!(state.flag_5bf26c, 0);
        assert_eq!(state.flag_5bf270, 0);
        assert_eq!(state.state_5bf268, 3);
        assert_eq!(state.byte_857500, 0);
        assert_eq!(state.index_zero, 0);
        assert_eq!(state.row_counts, [4; 8]);
        assert_eq!(state.grid.len(), 8);
        for row in &state.grid {
            assert!(row[..4].iter().all(|v| *v == 1));
            assert!(row[4..].iter().all(|v| *v == 0));
        }

        let mut state = Sub521060UpState {
            state_5bf268: 9,
            flag_5bf26c: 5,
            flag_5bf270: 6,
            byte_857500: 4,
            ..Sub521060UpState::default()
        };
        let calls = sub_521060_upgrade(
            false,
            0x1234,
            &mut state,
            |_| panic!("no 4FBF90"),
            || panic!("no 523A80"),
            |_| panic!("no 51CC70"),
        );
        assert!(calls.is_empty());
        assert_eq!(state.state_5bf268, 0);
        assert_eq!(state.flag_5bf26c, 5);
        assert_eq!(state.flag_5bf270, 6);
        assert_eq!(state.byte_857500, 4);
    }

    #[test]
    fn upgrade9_sub_576770_refill_consume_and_tail_contract() {
        let mut state = Sub576770UpState {
            outer0: 0xAAAA,
            buffer5: 0x1000,
            limit6: 20,
            loaded7: 9,
            keep40: true,
        };
        let abort_calls = Cell::new(0);
        let refills = RefCell::new(Vec::<(i32, i32, i32)>::new());
        let consumes = RefCell::new(Vec::<(i32, i32)>::new());
        let moves = RefCell::new(Vec::<(i32, i32, i32)>::new());
        let ret = sub_576770_upgrade(
            &mut state,
            || {
                let n = abort_calls.get() + 1;
                abort_calls.set(n);
                n == 1
            },
            |outer, dst, cap| {
                refills.borrow_mut().push((outer, dst, cap));
                5
            },
            |remaining, buffer| {
                consumes.borrow_mut().push((remaining, buffer));
                match consumes.borrow().len() {
                    1 => 2,
                    2 => 3,
                    _ => 0,
                }
            },
            |dst, src, remaining| {
                moves.borrow_mut().push((dst, src, remaining));
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(*refills.borrow(), [(0xAAAA, 0x1000, 20)]);
        assert_eq!(*consumes.borrow(), [(5, 0x1000), (3, 0x1002), (0, 0x1005)]);
        assert_eq!(*moves.borrow(), [(0x1005, 0x1000, 0)]);
        assert_eq!(state.loaded7, 0);

        let mut state = Sub576770UpState {
            outer0: 0xAAAA,
            buffer5: 0x1000,
            limit6: 5,
            loaded7: 5,
            keep40: false,
        };
        let consumed = RefCell::new(Vec::<(i32, i32)>::new());
        let moves = RefCell::new(Vec::<(i32, i32, i32)>::new());
        let ret = sub_576770_upgrade(
            &mut state,
            || false,
            |_, _, _| panic!("no refill"),
            |remaining, buffer| {
                consumed.borrow_mut().push((remaining, buffer));
                2
            },
            |dst, src, remaining| {
                moves.borrow_mut().push((dst, src, remaining));
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(*consumed.borrow(), [(5, 0x1000)]);
        assert_eq!(*moves.borrow(), [(0x1002, 0x1000, 3)]);
        assert_eq!(state.loaded7, 3);

        let mut state = Sub576770UpState {
            outer0: 0xAAAA,
            buffer5: 0x1000,
            limit6: 5,
            loaded7: 5,
            keep40: true,
        };
        let abort_calls = Cell::new(0);
        let moves = Cell::new(0);
        let ret = sub_576770_upgrade(
            &mut state,
            || {
                let n = abort_calls.get() + 1;
                abort_calls.set(n);
                n > 1
            },
            |_, _, _| panic!("no refill"),
            |_, _| 2,
            |_, _, _| moves.set(moves.get() + 1),
        );
        assert_eq!(ret, 0);
        assert_eq!(moves.get(), 0);
        assert_eq!(state.loaded7, 5);
    }

    #[test]
    fn upgrade9_sub_4727e0_backslash_and_a1_suffix() {
        let mut out = String::from("junk");
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = sub_4727e0_upgrade(
            75,
            &mut out,
            |a1| {
                assert_eq!(a1, 75);
                log.borrow_mut().push("ensure");
                0x999
            },
            |a1, s| {
                assert_eq!(a1, 75);
                log.borrow_mut().push("fill");
                s.push_str("DATA\\Cars");
            },
            |a1| {
                assert_eq!(a1, 75);
                log.borrow_mut().push("suffix");
                "car".to_string()
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(out, "DATA\\Cars\\car.VIV");
        assert_eq!(*log.borrow(), ["ensure", "fill", "suffix"]);

        let mut out = String::new();
        let _ = sub_4727e0_upgrade(
            10,
            &mut out,
            |_| 0,
            |_, s| s.push_str("DATA\\Cars\\"),
            |_| "car".to_string(),
        );
        assert_eq!(out, "DATA\\Cars\\car.VIV");
        let mut out = String::new();
        let _ = sub_4727e0_upgrade(
            10,
            &mut out,
            |_| 0,
            |_, s| s.push('X'),
            |_| "car".to_string(),
        );
        assert_eq!(out, "X\\car.VIV");
    }

    #[test]
    fn upgrade9_sub_55dc50_slot_pointer_clock_and_block_branches() {
        let mut slots = [Sub55dc50UpSlot::default(); 32];
        slots[1] = Sub55dc50UpSlot {
            present: true,
            handle: 0x555,
        };
        let events = RefCell::new(Vec::<String>::new());
        let checks = Cell::new(0);
        let ret = sub_55dc50_upgrade(
            &mut slots,
            0x200000,
            0x21,
            |addr| {
                events.borrow_mut().push(format!("acq:{addr:x}"));
                0x99
            },
            |slot, a1| {
                events.borrow_mut().push(format!("check:{slot:x}:{a1:x}"));
                checks.set(checks.get() + 1);
                if checks.get() == 1 {
                    (1, true)
                } else {
                    (0, false)
                }
            },
            |addr, token| {
                events.borrow_mut().push(format!("rel:{addr:x}:{token:x}"));
            },
            |arg| {
                events.borrow_mut().push(format!("clock:{arg}"));
                true
            },
            || events.borrow_mut().push("pump".to_string()),
            |arg| events.borrow_mut().push(format!("set:{arg}")),
            |handle| events.borrow_mut().push(format!("block:{handle:x}")),
            |handle| events.borrow_mut().push(format!("delay:{handle:x}")),
            |a1, slot| {
                events.borrow_mut().push(format!("finish:{a1:x}:{slot:x}"));
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(
            *events.borrow(),
            [
                "acq:200084".to_string(),
                "check:200068:21".to_string(),
                "rel:200084:99".to_string(),
                "clock:0".to_string(),
                "pump".to_string(),
                "set:1".to_string(),
                "acq:200084".to_string(),
                "check:200068:21".to_string(),
                "rel:200084:99".to_string(),
                "finish:21:200068".to_string(),
            ]
        );

        let mut slots = [Sub55dc50UpSlot::default(); 32];
        slots[2] = Sub55dc50UpSlot {
            present: true,
            handle: 0x555,
        };
        let events = RefCell::new(Vec::<String>::new());
        let checks = Cell::new(0);
        let ret = sub_55dc50_upgrade(
            &mut slots,
            0x200000,
            2,
            |_| 0x99,
            |_, _| {
                checks.set(checks.get() + 1);
                if checks.get() == 1 {
                    (1, true)
                } else {
                    (0, false)
                }
            },
            |_, _| {},
            |_| {
                events.borrow_mut().push("clock".to_string());
                false
            },
            || panic!("no pump"),
            |_| panic!("no set"),
            |handle| events.borrow_mut().push(format!("block:{handle:x}")),
            |handle| events.borrow_mut().push(format!("delay:{handle:x}")),
            |_, slot| {
                events.borrow_mut().push(format!("finish:{slot:x}"));
                5
            },
        );
        assert_eq!(ret, 5);
        assert!(events.borrow().contains(&"block:555".to_string()));
        assert!(events.borrow().contains(&"delay:555".to_string()));
        assert_eq!(events.borrow().iter().filter(|e| *e == "clock").count(), 1);

        // a1 == 0 and a missing slot both return -3 without any callback.
        assert_eq!(
            sub_55dc50_upgrade(
                &mut slots,
                0x200000,
                0,
                |_| panic!("acq"),
                |_, _| panic!("check"),
                |_, _| panic!("rel"),
                |_| panic!("clock"),
                || panic!("pump"),
                |_| panic!("set"),
                |_| panic!("block"),
                |_| panic!("delay"),
                |_, _| panic!("finish"),
            ),
            -3
        );
        slots[1] = Sub55dc50UpSlot::default();
        assert_eq!(
            sub_55dc50_upgrade(
                &mut slots,
                0x200000,
                1,
                |_| panic!("acq"),
                |_, _| panic!("check"),
                |_, _| panic!("rel"),
                |_| panic!("clock"),
                || panic!("pump"),
                |_| panic!("set"),
                |_| panic!("block"),
                |_| panic!("delay"),
                |_, _| panic!("finish"),
            ),
            -3
        );
    }

    #[test]
    fn upgrade9_sub_52e200_handle_arg_detach_critical_and_errors() {
        let mut streams = vec![Sub52e200UpStream {
            lo: 0x1000,
            hi: 0x2000,
            field40: 2,
            field44: 0xDEAD,
            field48: 0xBEEF,
            field56: 1,
        }];
        let mut block = [0x1004u32, 0x77];
        let log = RefCell::new(Vec::<String>::new());
        let errors = RefCell::new(Vec::<&'static str>::new());
        sub_52e200_upgrade(
            0x1234,
            &mut streams,
            &mut block,
            |handle| {
                log.borrow_mut().push(format!("lookup:{handle:x}"));
                Some(0)
            },
            |i, tag| log.borrow_mut().push(format!("detach:{i}:{tag:x}")),
            |enter| log.borrow_mut().push(format!("crit:{enter}")),
            |i, v| log.borrow_mut().push(format!("finish:{i}:{v:x}")),
            |msg| errors.borrow_mut().push(msg),
        );
        assert_eq!(block[0], 0xFFFF_FFFE);
        assert_eq!(streams[0].field40, 1);
        assert_eq!(
            *log.borrow(),
            [
                "lookup:1234".to_string(),
                "detach:0:77".to_string(),
                "crit:true".to_string(),
                "crit:false".to_string(),
                "finish:0:beef".to_string(),
            ]
        );
        assert!(errors.borrow().is_empty());

        // field56 == 0 picks field44; previous 1 leaves field40 at 1.
        let mut streams = vec![Sub52e200UpStream {
            lo: 0x1000,
            hi: 0x2000,
            field40: 1,
            field44: 0xDEAD,
            field48: 0xBEEF,
            field56: 0,
        }];
        let mut block = [0x1004u32, 0x88];
        let chosen = Cell::new(0u32);
        sub_52e200_upgrade(
            1,
            &mut streams,
            &mut block,
            |_| Some(0),
            |_, _| {},
            |_| {},
            |_, v| chosen.set(v),
            |_| panic!("no error"),
        );
        assert_eq!(chosen.get(), 0);
        assert_eq!(streams[0].field40, 1);

        // Invalid handle: lookup receives the handle and reports error #1.
        let mut streams = vec![Sub52e200UpStream::default()];
        let mut block = [0x1004u32, 0x77];
        let errors = RefCell::new(Vec::<&'static str>::new());
        sub_52e200_upgrade(
            0x1234,
            &mut streams,
            &mut block,
            |handle| {
                assert_eq!(handle, 0x1234);
                None
            },
            |_, _| panic!("no detach"),
            |_| panic!("no critical"),
            |_, _| panic!("no finish"),
            |msg| errors.borrow_mut().push(msg),
        );
        assert_eq!(block, [0x1004, 0x77]);
        assert_eq!(*errors.borrow(), ["invalid stream handle"]);

        // Out-of-range address and already-released block.
        let mut streams = vec![Sub52e200UpStream {
            lo: 0x1000,
            hi: 0x2000,
            ..Sub52e200UpStream::default()
        }];
        let mut block = [0x0FFF_u32, 1];
        let errors = RefCell::new(Vec::<&'static str>::new());
        sub_52e200_upgrade(
            1,
            &mut streams,
            &mut block,
            |_| Some(0),
            |_, _| panic!("no detach"),
            |_| panic!("no critical"),
            |_, _| panic!("no finish"),
            |msg| errors.borrow_mut().push(msg),
        );
        assert_eq!(block[0], 0x0FFF);
        assert_eq!(
            *errors.borrow(),
            ["chunk does not belong to specified stream"]
        );

        let mut streams = vec![Sub52e200UpStream {
            lo: 0,
            hi: 6,
            ..Sub52e200UpStream::default()
        }];
        let mut block = [0xFFFF_FFFEu32, 1];
        let errors = RefCell::new(Vec::<&'static str>::new());
        sub_52e200_upgrade(
            1,
            &mut streams,
            &mut block,
            |_| Some(0),
            |_, _| panic!("no detach"),
            |_| panic!("no critical"),
            |_, _| panic!("no finish"),
            |msg| errors.borrow_mut().push(msg),
        );
        assert_eq!(block[0], 0xFFFF_FFFE);
        assert_eq!(*errors.borrow(), ["chunk has already been released"]);
    }

    #[test]
    fn upgrade9_sub_550cd0_value_flag_466_and_timer_paths() {
        let mut state = Sub550cd0UpState::default();
        let mut timer = Sub550cd0UpTimer::default();
        assert_eq!(
            sub_550cd0_upgrade(
                0x777,
                &mut state,
                &mut timer,
                || panic!("now"),
                |_, _| panic!("vtable"),
                || panic!("leave"),
                || panic!("enter"),
                |_, _| panic!("poll"),
                || panic!("cleanup"),
            ),
            1
        );

        let mut state = Sub550cd0UpState {
            handle_43c: Some(0x1234),
            value_440: 0x55,
            ready_444: 0xAA,
            flag_466: 1,
        };
        let mut timer = Sub550cd0UpTimer {
            last_4388: 900,
            max_4380: 50,
            ..Sub550cd0UpTimer::default()
        };
        let log = RefCell::new(Vec::<String>::new());
        let mut nows = [1000i32, 1030].into_iter();
        let ret = sub_550cd0_upgrade(
            0x777,
            &mut state,
            &mut timer,
            || nows.next().unwrap(),
            |h, v| log.borrow_mut().push(format!("vt:{h:x}:{v:x}")),
            || log.borrow_mut().push("leave".to_string()),
            || log.borrow_mut().push("enter".to_string()),
            |this, h| {
                log.borrow_mut().push(format!("poll:{this:x}:{h:x}"));
                Some(Sub550cd0UpPoll {
                    value: 0x55,
                    flag_word: 0x4300,
                })
            },
            || log.borrow_mut().push("cleanup".to_string()),
        );
        assert_eq!(ret, 1);
        assert_eq!(state.handle_43c, Some(0x1234));
        assert_eq!(state.value_440, 0x55);
        assert_eq!(state.ready_444, 0x40);
        assert_eq!(
            (timer.delta_437c, timer.max_4380, timer.last_4388),
            (100, 100, 1030)
        );
        assert_eq!(
            *log.borrow(),
            [
                "vt:1234:55".to_string(),
                "leave".to_string(),
                "enter".to_string(),
                "poll:777:1234".to_string(),
            ]
        );

        // flag_466 == 0: matching value returns 0 and keeps handle/value.
        let mut state = Sub550cd0UpState {
            handle_43c: Some(0x1234),
            value_440: 0x55,
            ready_444: 0xAA,
            flag_466: 0,
        };
        let mut timer = Sub550cd0UpTimer {
            last_4388: 900,
            max_4380: 50,
            ..Sub550cd0UpTimer::default()
        };
        let mut nows = [1000i32, 1030].into_iter();
        let ret = sub_550cd0_upgrade(
            0x777,
            &mut state,
            &mut timer,
            || nows.next().unwrap(),
            |_, _| {},
            || {},
            || {},
            |_, _| {
                Some(Sub550cd0UpPoll {
                    value: 0x55,
                    flag_word: 0x4300,
                })
            },
            || panic!("no cleanup"),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.handle_43c, Some(0x1234));
        assert_eq!(state.value_440, 0x55);
        assert_eq!(state.ready_444, 0xAA);
        assert_eq!(timer.delta_437c, 100);

        // Mismatching poll value calls vtable again and clears everything.
        let mut state = Sub550cd0UpState {
            handle_43c: Some(0x1234),
            value_440: 0x55,
            ready_444: 0xAA,
            flag_466: 1,
        };
        let mut timer = Sub550cd0UpTimer {
            last_4388: 900,
            max_4380: 50,
            ..Sub550cd0UpTimer::default()
        };
        let log = RefCell::new(Vec::<String>::new());
        let mut nows = [1000i32, 1030].into_iter();
        let ret = sub_550cd0_upgrade(
            0x777,
            &mut state,
            &mut timer,
            || nows.next().unwrap(),
            |h, v| log.borrow_mut().push(format!("vt:{h:x}:{v:x}")),
            || log.borrow_mut().push("leave".to_string()),
            || log.borrow_mut().push("enter".to_string()),
            |_, _| {
                Some(Sub550cd0UpPoll {
                    value: 0x66,
                    flag_word: 0,
                })
            },
            || log.borrow_mut().push("cleanup".to_string()),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.handle_43c, None);
        assert_eq!(state.value_440, 0);
        assert_eq!(state.ready_444, 0);
        assert_eq!(timer.delta_437c, 0);
        assert_eq!(timer.max_4380, 100);
        assert_eq!(
            *log.borrow(),
            [
                "vt:1234:55".to_string(),
                "leave".to_string(),
                "enter".to_string(),
                "vt:1234:66".to_string(),
                "leave".to_string(),
                "cleanup".to_string(),
            ]
        );
    }

    #[test]
    fn upgrade9_sub_477220_stride_args_and_return_paths() {
        let entries = [0x0034_AAAAu32, 0x0034_BBBB];
        let log = RefCell::new(Vec::<String>::new());
        let (ret, selected, index, state) = sub_477220_upgrade(
            0x34,
            &entries,
            |eax, edx, ecx, count| {
                log.borrow_mut()
                    .push(format!("open:{eax}:{edx:x}:{ecx}:{}", *count));
                *count = 2;
                5
            },
            |eax, sel, tok, ebx| {
                log.borrow_mut()
                    .push(format!("apply:{eax}:{sel:x}:{tok}:{ebx}"));
                0x77
            },
            || {
                log.borrow_mut().push("load".to_string());
                0x99
            },
        );
        assert_eq!((ret, selected, index, state), (0x99, 0x34, Some(0), 0x99));
        assert_eq!(
            *log.borrow(),
            [
                "open:1:7c4b80:0:0".to_string(),
                "apply:0:34:0:0".to_string(),
                "load".to_string(),
            ]
        );

        // Miss returns high half of entry[0] and never calls apply/load.
        let (ret, selected, index, state) = sub_477220_upgrade(
            0x99,
            &entries,
            |_, _, _, count| {
                *count = 2;
                5
            },
            |_, _, _, _| panic!("no apply on miss"),
            || panic!("no load on miss"),
        );
        assert_eq!((ret, selected, index, state), (0x34, 0x34, None, 0));

        // count == 0 returns sub_450FC0's result and selects -1.
        let (ret, selected, index, state) = sub_477220_upgrade(
            0x34,
            &entries,
            |_, _, _, count| {
                *count = 0;
                9
            },
            |_, _, _, _| panic!("no apply"),
            || panic!("no load"),
        );
        assert_eq!((ret, selected, index, state), (9, -1, None, 0));

        // apply == 0 leaves state untouched.
        let (ret, _, _, state) = sub_477220_upgrade(
            0x34,
            &entries,
            |_, _, _, count| {
                *count = 2;
                5
            },
            |_, _, _, _| 0,
            || panic!("no load"),
        );
        assert_eq!((ret, state), (0, 0));

        // apply != 0: a load result of -1 returns -1 but stores 0 in 7C4B40.
        let (ret, _, _, state) = sub_477220_upgrade(
            0x34,
            &entries,
            |_, _, _, count| {
                *count = 2;
                5
            },
            |_, _, _, _| 3,
            || -1,
        );
        assert_eq!((ret, state), (-1, 0));
    }

    #[test]
    fn upgrade9_sub_55c610_gate_roundtrip_and_callback_return() {
        let mut dst = Sub55c610UpDst {
            field7: 3,
            lo_430: 100,
            hi_432: 0,
            flag_271: true,
            byte_461: 1,
            words: vec![0u32; 16],
        };
        let mut default_dst = Sub55c610UpDst::default();
        let mut shared = vec![0u8; 16];
        shared[8] = 0x12;
        shared[9] = 0x34;
        shared[10] = 0x56;
        shared[12] = 0xAA;
        shared[13] = 0xBB;
        shared[14] = 0xCC;
        let mut counter = 0i32;
        let log = RefCell::new(Vec::<&'static str>::new());
        let result = sub_55c610_upgrade(
            0x5000,
            Some(&mut dst),
            &mut default_dst,
            &mut shared,
            7,
            &mut counter,
            2,
            2,
            || log.borrow_mut().push("568ff0"),
            || log.borrow_mut().push("54ca30"),
            || log.borrow_mut().push("550960"),
            || {
                log.borrow_mut().push("569020");
                0x99
            },
        );
        assert_eq!(result, Some(0x99));
        assert_eq!(counter, 1);
        assert_eq!(dst.words[14], 0x0012_3456);
        assert_eq!(dst.words[15], 0x00AA_BBCC);
        assert_eq!(dst.lo_430, 2);
        assert_eq!(dst.hi_432, 3);
        assert_eq!(*log.borrow(), ["568ff0", "54ca30", "550960", "569020"]);
        assert_eq!(shared[8..11], [0x12, 0x34, 0x56]);

        // Gate failures: wrong dword_5C3908 or field7 > 8; EAX is dst_ptr.
        for (gate, field7) in [(6, 3), (7, 9)] {
            let mut dst = Sub55c610UpDst {
                field7,
                flag_271: true,
                ..Sub55c610UpDst::default()
            };
            let mut default_dst = Sub55c610UpDst::default();
            let mut shared = vec![0u8; 4];
            let mut counter = 5i32;
            let result = sub_55c610_upgrade(
                0x5000,
                Some(&mut dst),
                &mut default_dst,
                &mut shared,
                gate,
                &mut counter,
                0,
                0,
                || panic!("no 568ff0"),
                || panic!("no 54ca30"),
                || panic!("no 550960"),
                || panic!("no 569020"),
            );
            assert_eq!(result, Some(0x5000));
            assert_eq!(counter, 6);
            assert!(dst.words.is_empty());
            assert!(shared.is_empty() == false);
        }

        // Null pointer resolves to dword_9ED650; flag_271 false skips
        // 568FF0/54CA30/569020, while byte_461 == 0 copies the 24-bit
        // values back in big-endian byte order.
        let mut default_dst = Sub55c610UpDst {
            field7: 8,
            lo_430: 0,
            hi_432: 0,
            flag_271: false,
            byte_461: 0,
            words: vec![0u32; 13],
        };
        let mut shared = vec![0x11, 0x22, 0x33, 0];
        let mut counter = 0i32;
        let log = RefCell::new(Vec::<&'static str>::new());
        let result = sub_55c610_upgrade(
            0,
            None,
            &mut default_dst,
            &mut shared,
            7,
            &mut counter,
            0,
            1,
            || panic!("no 568ff0"),
            || panic!("no 54ca30"),
            || log.borrow_mut().push("550960"),
            || panic!("no 569020"),
        );
        assert_eq!(result, None);
        assert_eq!(counter, 1);
        assert_eq!(default_dst.words[12], 0x0011_2233);
        assert_eq!(shared[0..3], [0x11, 0x22, 0x33]);
        assert_eq!(default_dst.lo_430, 0);
        assert_eq!(default_dst.hi_432, 0);
        assert_eq!(*log.borrow(), ["550960"]);
    }

    #[test]
    fn upgrade9_sub_448fc0_pointer_return_and_callbacks() {
        let mut st = Sub448fc0UpState {
            pos_248: 4,
            field20: 9,
            field24: 8,
            field28: 7,
            ..Sub448fc0UpState::default()
        };
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_448fc0_upgrade(
            &mut st,
            0xABCD,
            8,
            false,
            true,
            0,
            10,
            2.0,
            |_| panic!("opponent check"),
            |_| panic!("self check"),
            |np| log.borrow_mut().push(format!("move:{np}")),
            |np| {
                log.borrow_mut().push(format!("above:{np}"));
                true
            },
            || log.borrow_mut().push("448680".to_string()),
        );
        assert_eq!(ret, 0xABCD);
        assert_eq!(st.pos_248, 2);
        assert!(approx(st.vertical_12, 1.0));
        assert_eq!((st.field20, st.field24, st.field28), (0, 0, 0));
        assert_eq!(st.busy_470, 32);
        assert_eq!(
            *log.borrow(),
            [
                "move:2".to_string(),
                "above:2".to_string(),
                "448680".to_string()
            ]
        );

        let mut st = Sub448fc0UpState {
            pos_248: 1,
            ..Sub448fc0UpState::default()
        };
        let ret = sub_448fc0_upgrade(
            &mut st,
            0xABCD,
            3,
            true,
            true,
            0,
            10,
            2.0,
            |_| panic!("opponent check"),
            |_| panic!("self check"),
            |_| {},
            |_| false,
            || {},
        );
        assert_eq!(ret, 0xABCD);
        assert_eq!(st.pos_248, 8);
        assert!(approx(st.vertical_12, 2.0));

        let mut st = Sub448fc0UpState {
            pos_248: 3,
            busy_470: 32,
            ..Sub448fc0UpState::default()
        };
        let ret = sub_448fc0_upgrade(
            &mut st,
            0xABCD,
            1,
            false,
            true,
            0,
            10,
            2.0,
            |_| panic!("opponent check"),
            |_| panic!("self check"),
            |_| panic!("no move"),
            |_| panic!("no above"),
            || panic!("no 448680"),
        );
        assert_eq!(ret, 0xABCD);
        assert_eq!(st.pos_248, 3);

        let mut st = Sub448fc0UpState {
            pos_248: 3,
            flags_504: 1,
            ..Sub448fc0UpState::default()
        };
        let ret = sub_448fc0_upgrade(
            &mut st,
            0xABCD,
            1,
            false,
            true,
            3,
            10,
            2.0,
            |_| panic!("no opponent"),
            |state| {
                assert_eq!(state.flags_504, 1);
                true
            },
            |_| panic!("no move"),
            |_| panic!("no above"),
            || panic!("no 448680"),
        );
        assert_eq!(ret, 0xABCD);
        assert_eq!(st.pos_248, 3);

        let mut st = Sub448fc0UpState {
            pos_248: 3,
            flags_504: 0x20,
            opponent_5b0: Some(0x888),
            ..Sub448fc0UpState::default()
        };
        let ret = sub_448fc0_upgrade(
            &mut st,
            0xABCD,
            1,
            false,
            true,
            3,
            10,
            2.0,
            |opponent| {
                assert_eq!(opponent, 0x888);
                true
            },
            |_| panic!("no self check without bit 1"),
            |_| panic!("no move"),
            |_| panic!("no above"),
            || panic!("no 448680"),
        );
        assert_eq!(ret, 0xABCD);
        assert_eq!(st.pos_248, 3);

        let mut st = Sub448fc0UpState::default();
        assert_eq!(
            sub_448fc0_upgrade(
                &mut st,
                0xABCD,
                1,
                false,
                false,
                0,
                10,
                2.0,
                |_| panic!("opponent check"),
                |_| panic!("self check"),
                |_| panic!("no move"),
                |_| panic!("no above"),
                || panic!("no 448680"),
            ),
            0xABCD
        );
    }

    #[test]
    fn upgrade9_sub_4e6c30_fields_recursive_contract_and_early_exits() {
        let input = Sub4e6c30UpInput {
            id: 7,
            field12: 1.0,
            field16: 2.0,
            field24: 3.0,
            a3: 10,
            a4: 4,
            a5: 8.0,
        };
        let rolls = [12u64, 0];
        let ri = Cell::new(0);
        let xy_args = RefCell::new(Vec::<f32>::new());
        let z_args = RefCell::new(Vec::<f32>::new());
        let matrix_args = RefCell::new(Vec::<i32>::new());
        let rec = RefCell::new(Vec::<Sub4e6c30UpCall>::new());
        let (ret, object, ptr, calls) = sub_4e6c30_upgrade(
            input,
            || Some(0x2000),
            || {
                let i = ri.get();
                ri.set(i + 1);
                rolls[i]
            },
            |arg| {
                xy_args.borrow_mut().push(arg);
                0.25
            },
            |arg| {
                z_args.borrow_mut().push(arg);
                0.5
            },
            |offset| {
                matrix_args.borrow_mut().push(offset);
                42.0
            },
            |call| {
                rec.borrow_mut().push(call);
                5
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(ptr, Some(0x2000));
        assert_eq!(calls.len(), 1);
        assert_eq!(
            calls[0],
            Sub4e6c30UpCall {
                a1: 0x2000,
                a2: 0x2020,
                a3: 10,
                a4: 3,
                a5: 9.0
            }
        );
        assert_eq!(*rec.borrow(), calls);
        let object = object.unwrap();
        assert_eq!(object.id, 7);
        assert!(approx(object.field3_12, 1.0));
        assert!(approx(object.field4_16, 12.0));
        assert!(approx(object.field6_24, 23.0));
        assert!(approx(object.life_8, 2.7));
        assert!(approx(object.matrix_20, 42.0));
        assert_eq!(object.field7_28, 5);
        assert_eq!(*xy_args.borrow(), [1.0f32]);
        assert_eq!(*z_args.borrow(), [1.0f32]);
        assert_eq!(*matrix_args.borrow(), [16i32]);

        let nested_input = Sub4e6c30UpInput {
            id: 9,
            field12: 1.0,
            field16: 0.0,
            field24: 0.0,
            a3: 4,
            a4: 4,
            a5: 8.0,
        };
        let rolls = [0u64, 13];
        let ri = Cell::new(0);
        let rec_no = Cell::new(0);
        let (ret, object, ptr, calls) = sub_4e6c30_upgrade(
            nested_input,
            || Some(0x3000),
            || {
                let i = ri.get();
                ri.set(i + 1);
                rolls[i]
            },
            |_| 0.0,
            |_| 0.0,
            |_| 1.0,
            |call| {
                rec_no.set(rec_no.get() + 1);
                if rec_no.get() == 1 {
                    assert_eq!(call.a3, 3);
                    2
                } else {
                    assert_eq!(call.a3, 1);
                    3
                }
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(ptr, Some(0x3000));
        assert_eq!(calls.len(), 2);
        assert_eq!(
            calls[0],
            Sub4e6c30UpCall {
                a1: 0x3000,
                a2: 0x3020,
                a3: 3,
                a4: 3,
                a5: 9.0
            }
        );
        assert_eq!(
            calls[1],
            Sub4e6c30UpCall {
                a1: 0x3000,
                a2: 0x3024,
                a3: 1,
                a4: 2,
                a5: 18.0
            }
        );
        let object = object.unwrap();
        assert_eq!(object.field7_28, 5);
        assert!(approx(object.field3_12, 1.0 - 16.0 / 360.0));

        let (ret, object, ptr, calls) = sub_4e6c30_upgrade(
            Sub4e6c30UpInput::default(),
            || panic!("no alloc"),
            || panic!("no roll"),
            |_| panic!("no xy"),
            |_| panic!("no z"),
            |_| panic!("no matrix"),
            |_| panic!("no recursion"),
        );
        assert_eq!(ret, 0);
        assert!(object.is_none() && ptr.is_none() && calls.is_empty());

        let (ret, object, ptr, calls) = sub_4e6c30_upgrade(
            input,
            || None,
            || panic!("no roll"),
            |_| panic!("no xy"),
            |_| panic!("no z"),
            |_| panic!("no matrix"),
            |_| panic!("no recursion"),
        );
        assert_eq!(ret, 0);
        assert!(object.is_none() && ptr.is_none() && calls.is_empty());
    }

    #[test]
    fn upgrade9_sub_442290_selector_pointer_and_cleanup_return() {
        let mut state = Sub442290UpState {
            field_92: 7,
            field_276: 0x123,
            object_5c: 0x555,
        };
        let events = RefCell::new(Vec::<&'static str>::new());
        let build_args = Cell::new((0i32, 0i32, 0i32));
        let store_lens = Cell::new((0i32, 0i32));
        let scale_args = Cell::new((0i32, 0i32, 0.0f32));
        let ret = sub_442290_upgrade(
            0x1000,
            false,
            &mut state,
            0xDEAD,
            0x77,
            |buf, dcdc, selector| {
                build_args.set((buf, dcdc, selector));
                events.borrow_mut().push("build");
                Some((vec![1u8; 80], vec![2u8; 40], 0x222, 0x333))
            },
            |first, second| {
                store_lens.set((first.len() as i32, second.len() as i32));
                events.borrow_mut().push("store");
            },
            |object| {
                assert_eq!(object, 0x555);
                events.borrow_mut().push("cleanup");
            },
            |object, var8, scale| {
                assert_eq!(object, 0x555);
                scale_args.set((object, var8, scale));
                events.borrow_mut().push("set");
            },
            |var8| {
                assert_eq!(var8, 0x222);
                events.borrow_mut().push("free");
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(state.field_276, 0x66198C);
        assert_eq!(build_args.get(), (0xDEAD, 0x77, 0x7C4B30));
        assert_eq!(store_lens.get(), (80, 40));
        assert_eq!(scale_args.get(), (0x555, 0x222, 1.0));
        assert_eq!(
            *events.borrow(),
            ["build", "store", "cleanup", "set", "free"]
        );

        // flag_edx selects byte_7C4B84; a failed build clears field_276 and
        // returns 0.
        let mut state = Sub442290UpState {
            field_92: 7,
            field_276: 0x123,
            object_5c: 0x555,
        };
        let selector = Cell::new(0i32);
        let ret = sub_442290_upgrade(
            0x1000,
            true,
            &mut state,
            0xDEAD,
            0x77,
            |_, _, sel| {
                selector.set(sel);
                None
            },
            |_, _| panic!("no store"),
            |_| panic!("no cleanup"),
            |_, _, _| panic!("no set"),
            |_| panic!("no free"),
        );
        assert_eq!(ret, 0);
        assert_eq!(selector.get(), 0x7C4B84);
        assert_eq!(state.field_276, 0);

        // Success without the fifth flag returns a1 and skips cleanup.
        let mut state = Sub442290UpState {
            field_92: 7,
            field_276: 0,
            object_5c: 0x555,
        };
        let ret = sub_442290_upgrade(
            0x1000,
            false,
            &mut state,
            1,
            2,
            |_, _, _| Some((vec![0u8; 80], vec![0u8; 40], 0, 0)),
            |_, _| {},
            |_| panic!("no cleanup"),
            |_, _, _| panic!("no set"),
            |_| panic!("no free"),
        );
        assert_eq!(ret, 0x1000);
        assert_eq!(state.field_276, 0x66198C);

        // a1 == 0 and field_92 == 0 leave the state untouched.
        let mut state = Sub442290UpState {
            field_92: 7,
            field_276: 0x123,
            object_5c: 0,
        };
        let ret = sub_442290_upgrade(
            0,
            false,
            &mut state,
            0,
            0,
            |_, _, _| panic!("no build"),
            |_, _| panic!("no store"),
            |_| panic!("no cleanup"),
            |_, _, _| panic!("no set"),
            |_| panic!("no free"),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.field_276, 0x123);
        let mut state = Sub442290UpState {
            field_92: 0,
            field_276: 0x123,
            object_5c: 0,
        };
        let ret = sub_442290_upgrade(
            0x1000,
            false,
            &mut state,
            0,
            0,
            |_, _, _| panic!("no build"),
            |_, _| panic!("no store"),
            |_| panic!("no cleanup"),
            |_, _, _| panic!("no set"),
            |_| panic!("no free"),
        );
        assert_eq!(ret, 0x1000);
        assert_eq!(state.field_276, 0x123);
    }

    #[test]
    fn upgrade9_sub_462da0_always_loads_records_and_memset_args() {
        let log = RefCell::new(Vec::<String>::new());
        let loaded = Cell::new(1i32);
        let (ret, flag, record_index) = sub_462da0_upgrade(
            1,
            5,
            || 0,
            2,
            |eax, edx, ecx, ebx| {
                log.borrow_mut()
                    .push(format!("451060:{eax:x}:{edx:x}:{ecx}:{ebx}"));
                1
            },
            |arg| {
                log.borrow_mut().push(format!("4523d0:{arg}"));
                2
            },
            |idx, val, len| {
                log.borrow_mut().push(format!("memset:{idx}:{val}:{len:x}"));
            },
            |eax, edx, ecx| {
                log.borrow_mut()
                    .push(format!("4512c0:{eax}:{edx:x}:{ecx:x}"));
            },
            |eax, ebx| {
                log.borrow_mut().push(format!("451090:{eax:x}:{ebx}"));
                loaded.get()
            },
            |tok| {
                log.borrow_mut().push(format!("452bb0:{tok:x}"));
                1
            },
            |eax, edx| {
                log.borrow_mut().push(format!("4514a0:{eax:x}:{edx:x}"));
            },
        );
        assert_eq!((ret, flag, record_index), (3, true, -1));
        assert_eq!(
            *log.borrow(),
            [
                "451060:7c4b80:7c4ce0:0:0".to_string(),
                "4523d0:0".to_string(),
                "memset:2:-1:200".to_string(),
                "4512c0:0:7c4ce0:c0".to_string(),
                "451090:7c4b80:0".to_string(),
                "452bb0:c0".to_string(),
                "4514a0:7c4b80:7c4ce0".to_string(),
            ]
        );

        // 451090 == 0 skips 452BB0/4514A0 but still returns (3, true).
        let loaded = Cell::new(0i32);
        let (ret, flag, record_index) = sub_462da0_upgrade(
            1,
            5,
            || 0,
            2,
            |_, _, _, _| 1,
            |_| 2,
            |_, _, _| {},
            |_, _, _| {},
            |_, _| loaded.get(),
            |_| panic!("no 452bb0"),
            |_, _| panic!("no 4514a0"),
        );
        assert_eq!((ret, flag, record_index), (3, true, -1));

        // Mode 3, mode 0, and both non-zero existing paths.
        let (ret, flag, record_index) = sub_462da0_upgrade(
            3,
            0,
            || panic!("no check"),
            7,
            |_, _, _, _| panic!(),
            |_| panic!(),
            |_, _, _| panic!(),
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            |_, _| panic!(),
        );
        assert_eq!((ret, flag, record_index), (2, true, 7));
        let (ret, flag, record_index) = sub_462da0_upgrade(
            0,
            0,
            || panic!("no check"),
            7,
            |_, _, _, _| panic!(),
            |_| panic!(),
            |_, _, _| panic!(),
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            |_, _| panic!(),
        );
        assert_eq!((ret, flag, record_index), (0, false, 7));
        assert_eq!(
            sub_462da0_upgrade(
                1,
                5,
                || 5,
                7,
                |_, _, _, _| panic!(),
                |_| panic!(),
                |_, _, _| panic!(),
                |_, _, _| panic!(),
                |_, _| panic!(),
                |_| panic!(),
                |_, _| panic!(),
            ),
            (2, true, 7)
        );
        assert_eq!(
            sub_462da0_upgrade(
                1,
                6,
                || 5,
                7,
                |_, _, _, _| panic!(),
                |_| panic!(),
                |_, _, _| panic!(),
                |_, _, _| panic!(),
                |_, _| panic!(),
                |_| panic!(),
                |_, _| panic!(),
            ),
            (2, false, 7)
        );
    }
}
