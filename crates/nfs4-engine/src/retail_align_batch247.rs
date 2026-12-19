//! Retail 4.50 function alignment batch 247 (p2-r88).
//!
//! All entries are rows of `docs/data/function_inventory.json` with
//! `status=untouched`, `is_lib=false`, `is_thunk=false`, `decompiled_ok=true`,
//! and a Hex-Rays `kind=c` body.  In addition, every original function name is
//! absent from the first column of `docs/FUNCTION_ALIGNMENT.md`, from every
//! other ledger snippet, and from `crates/**/*.rs` function names.  The EA
//! range `0x5347D0..0x54F4E0` is reserved for concurrent batch p2-r87.
//!
//! `verified` entries model the complete deterministic body, with external
//! callees represented by closures so their argument vectors are testable.
//! `partial` entries model the arithmetic/transition core only.  Float and
//! integer constants were read from `re/ida/bin/nfs4.exe` at the stated VA.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x0043A620 - link then tail-call cleanup
// ---------------------------------------------------------------------------

/// `sub_43A620`: `sub_43C260(a2, a1 + 8); return sub_539F80();`.
pub fn sub_43a620_step_r88(
    a1: i32,
    a2: i32,
    mut link: impl FnMut(i32, i32),
    mut tail: impl FnMut() -> i32,
) -> i32 {
    link(a2, a1 + 8);
    tail()
}

// ---------------------------------------------------------------------------
// 0x00461B40 / 0x00461B70 - palette/tag forwarders to sub_461950
// ---------------------------------------------------------------------------

/// `sub_461B40`: calls `sub_461950(a1, a2, aMain, aBody, aTail)`.
pub fn sub_461b40_forward_r88(a1: i32, a2: i32, f: impl FnOnce(i32, i32, [&'static str; 3])) {
    f(a1, a2, ["main", "body", "tail"]);
}

/// `sub_461B70`: calls `sub_461950(a1, a2, aLmain, aLb, aLtail)`.
pub fn sub_461b70_forward_r88(a1: i32, a2: i32, f: impl FnOnce(i32, i32, [&'static str; 3])) {
    f(a1, a2, ["lmain", "lb", "ltail"]);
}

// ---------------------------------------------------------------------------
// 0x00475E20 / 0x00475E50 - lookup then forward through sub_475DF0
// ---------------------------------------------------------------------------

/// `sub_475E20`: `v4 = sub_473450(a1); return sub_475DF0(v4, a2);`.
pub fn sub_475e20_step_r88(
    a1: i32,
    a2: i32,
    mut lookup: impl FnMut(i32) -> i32,
    mut tail: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let v4 = lookup(a1);
    tail(v4, a2)
}

/// `sub_475E50`: `return sub_475DF0(a1, 0);`.
pub fn sub_475e50_forward_r88(a1: i32, tail: impl FnOnce(i32, i32) -> i32) -> i32 {
    tail(a1, 0)
}

// ---------------------------------------------------------------------------
// 0x00476BF0 - local transform result slot 5
// ---------------------------------------------------------------------------

/// `sub_476BF0`: `sub_451890(a1, v3, a2); return v3[5];`.
pub fn sub_476bf0_slot5_r88(
    a1: i32,
    a2: i32,
    mut transform: impl FnMut(i32, &mut [f32; 11], i32),
) -> f32 {
    let mut v3 = [0.0f32; 11];
    transform(a1, &mut v3, a2);
    v3[5]
}

// ---------------------------------------------------------------------------
// 0x0047FCA0 / 0x0047FED0 - boolean forwarders to sub_47FC70
// ---------------------------------------------------------------------------

/// `sub_47FCA0`: `return sub_47FC70(a1);`.
pub fn sub_47fca0_forward_r88(a1: i32, f: impl FnOnce(i32) -> bool) -> bool {
    f(a1)
}

/// `sub_47FED0`: `return sub_47FC70(a1);`.
pub fn sub_47fed0_forward_r88(a1: i32, f: impl FnOnce(i32) -> bool) -> bool {
    f(a1)
}

// ---------------------------------------------------------------------------
// 0x00503F00 - bind an object to tag &unk_800000
// ---------------------------------------------------------------------------

/// `sub_503F00`: `*a1 = &unk_800000; return sub_545990(a2, &unk_800000);`.
/// `tag` is the caller-supplied object pointer written to `*a1`.
pub fn sub_503f00_bind_r88(a2: i32, tag: u32, mut bind: impl FnMut(i32, u32) -> i32) -> (u32, i32) {
    (tag, bind(a2, tag))
}

// ---------------------------------------------------------------------------
// 0x00510C90 - pointer-pair argument forwarding and replacement
// ---------------------------------------------------------------------------

/// `sub_510C90`: `result = sub_46C970(a1, *a2, a2[1]); *a2 = qword_829058;
/// return result;`.
pub fn sub_510c90_step_r88(
    a1: i32,
    args: &mut [i32; 2],
    replacement: [i32; 2],
    mut call: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    let result = call(a1, args[0], args[1]);
    *args = replacement;
    result
}

// ---------------------------------------------------------------------------
// 0x00511210 - clear a global flag and call sub_46D730
// ---------------------------------------------------------------------------

/// `sub_511210`: sets the global at `0x829060` to zero, then returns
/// `sub_46D730(&dword_82906C, &dword_829064, nullptr, &dword_829068)`.
pub fn sub_511210_reset_r88(flag: &mut i32, mut call: impl FnMut() -> i32) -> i32 {
    *flag = 0;
    call()
}

// ---------------------------------------------------------------------------
// 0x005116E0 / 0x00511720 - fixed call-order sequences
// ---------------------------------------------------------------------------

/// `sub_5116E0`: seven fixed void calls, then the return value of
/// `_wcpp_1_unwind_leave__47`.  `event` receives ids 0..7 in order.
pub fn sub_5116e0_sequence_r88(mut event: impl FnMut(i32), mut last: impl FnMut() -> i32) -> i32 {
    for id in 0..7 {
        event(id);
    }
    last()
}

/// `sub_511720`: `sub_510A50(); _wcpp_1_unwind_leave__30();`.
pub fn sub_511720_sequence_r88(mut first: impl FnMut(), mut second: impl FnMut()) {
    first();
    second();
}

// ---------------------------------------------------------------------------
// 0x00517920 - mode selection and 15 polling iterations
// ---------------------------------------------------------------------------

/// `sub_517920`: for nonzero `a1` calls `sub_518BD0(a1)` and selects mode 2,
/// otherwise mode 1; calls `sub_4EC880(mode)`, then 15 times `sub_517890()`
/// and returns 14 (the final loop counter value `v3`).
pub fn sub_517920_run_r88(
    a1: i32,
    mut on_nonzero: impl FnMut(i32),
    mut set_mode: impl FnMut(i32),
    mut poll: impl FnMut(),
) -> i32 {
    let mode = if a1 != 0 {
        on_nonzero(a1);
        2
    } else {
        1
    };
    set_mode(mode);
    poll();
    let mut v3 = 0i32;
    loop {
        let result = v3;
        v3 += 1;
        if v3 >= 15 {
            return result;
        }
        poll();
    }
}

// ---------------------------------------------------------------------------
// 0x0051A2C0 - link then four-word forward to sub_51A120
// ---------------------------------------------------------------------------

/// `sub_51A2C0`: `sub_539E60(a2, a3); return
/// sub_51A120(a1[4], a1[5], a1[7], a1[6]);`.
pub fn sub_51a2c0_step_r88(
    a1: &[i32],
    a2: i32,
    a3: i32,
    mut link: impl FnMut(i32, i32),
    mut tail: impl FnMut(i32, i32, i32, i32) -> i32,
) -> i32 {
    link(a2, a3);
    tail(a1[4], a1[5], a1[7], a1[6])
}

// ---------------------------------------------------------------------------
// 0x00522A70 - forward to sub_509BE0 with the object field 124
// ---------------------------------------------------------------------------

/// `sub_522A70`: `sub_509BE0(a1, a2, a3, a1[124], &unk_8AA360);`.
pub fn sub_522a70_forward_r88(
    a1: &[f32],
    a2: f32,
    a3: i32,
    marker: i32,
    f: impl FnOnce(&[f32], f32, i32, f32, i32),
) {
    f(a1, a2, a3, a1[124], marker);
}

// ---------------------------------------------------------------------------
// 0x005073F0 - four-step vector pipeline
// ---------------------------------------------------------------------------

/// `sub_5073F0` @ `0x005073F0`: transforms `a1` and `a2` with `sub_5070B0`,
/// combines them through `sub_506E50(v6, v5, a3, v7)` and returns the result
/// of `sub_5072D0(v7, a4)`.  All external transforms are closures.
pub fn sub_5073f0_pipeline_r88(
    a1: [f32; 4],
    a2: [f32; 4],
    a3: f32,
    a4: f32,
    mut transform: impl FnMut([f32; 4]) -> [f32; 4],
    mut combine: impl FnMut([f32; 4], [f32; 4], f32) -> [f32; 4],
    mut finish: impl FnMut([f32; 4], f32) -> i32,
) -> i32 {
    let v6 = transform(a1);
    let v5 = transform(a2);
    let v7 = combine(v6, v5, a3);
    finish(v7, a4)
}

// ---------------------------------------------------------------------------
// 0x005560? / 0x0058A50E / 0x0058BA9E - lazy API resolution
// ---------------------------------------------------------------------------

/// Lazy resolver state used by `sub_58A50E`/`sub_58BA9E`.
/// `0` is the null function pointer, `-1` is the failed-resolution sentinel.
pub const SUB_58A50E_FALLBACK_R88: u32 = 0x8000_0009;

fn resolve_api_r88(slot: &mut i32, mut resolve: impl FnMut(&mut i32) -> i32) -> Result<(), u32> {
    if *slot == 0 {
        let status = resolve(slot);
        if status != 0 {
            *slot = -1;
            return Err(status as u32);
        }
    }
    Ok(())
}

/// `sub_58A50E` (TAPI `lineDrop` lazy wrapper): if the cached pointer is null
/// it calls the resolver; a resolver failure stores -1 and returns the error,
/// otherwise returns `0x80000009` when the slot is -1, else invokes the
/// cached pointer with `(a1, a2, a3)`.
pub fn sub_58a50e_call_r88(
    slot: &mut i32,
    a1: i32,
    a2: i32,
    a3: i32,
    mut resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32) -> u32,
) -> u32 {
    if let Err(code) = resolve_api_r88(slot, &mut resolve) {
        return code;
    }
    if *slot != -1 {
        return call(*slot, a1, a2, a3);
    }
    SUB_58A50E_FALLBACK_R88
}

/// `sub_58BA9E` (`lineInitialize` five-argument lazy wrapper), same state
/// machine and fallback constant as `sub_58A50E`.
pub fn sub_58ba9e_call_r88(
    slot: &mut i32,
    args: [i32; 5],
    mut resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32) -> u32,
) -> u32 {
    if let Err(code) = resolve_api_r88(slot, &mut resolve) {
        return code;
    }
    if *slot != -1 {
        return call(*slot, args[0], args[1], args[2], args[3], args[4]);
    }
    SUB_58A50E_FALLBACK_R88
}

// ---------------------------------------------------------------------------
// 0x005560? / 0x00556 150 - clock provider
// ---------------------------------------------------------------------------

/// `sub_556150`: `return GetTickCount();`.
pub fn sub_556150_tick_r88(mut clock: impl FnMut() -> u32) -> u32 {
    clock()
}

// ---------------------------------------------------------------------------
// 0x0045E2B0 - per-racer countdown gate
// ---------------------------------------------------------------------------

/// Mutable fields of the object read/written by `sub_45E2B0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub45e2b0State_r88 {
    pub field_460: i32,
    pub byte_4: u8,
    pub byte_6: u8,
    pub word_2048: i32,
    pub field_488: i32,
    pub byte_468: u8,
}

/// Calls made by `sub_45E2B0` after its gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub45e2b0Calls_r88 {
    pub v2: i32,
    pub call_45e1b0: bool,
    pub call_45d8c0: bool,
    pub call_45cf20: bool,
}

/// `sub_45E2B0` @ `0x0045E2B0`: decrements `+460` when positive; if `+4` is
/// zero the body returns the object unchanged (`None`).  Otherwise computes
/// `v2` from `+460`, `+6`, `+2048`, `+488` and the two globals and reports
/// the `sub_45E1B0`, `sub_45D8C0`, `sub_45CF20` calls.  `sub_4F3E40` and the
/// three callees are not modeled.
pub fn sub_45e2b0_step_r88(
    state: &mut Sub45e2b0State_r88,
    mode_82651c: i32,
    gate_8527c4: i32,
    dword_7c4d24: i32,
) -> Option<Sub45e2b0Calls_r88> {
    if state.field_460 > 0 {
        state.field_460 -= 1;
    }
    if state.byte_4 == 0 {
        return None;
    }
    let mut v2 = 1;
    if state.field_460 != 0 {
        v2 = 0;
    }
    if state.byte_6 != 0 && mode_82651c == 2 {
        if state.word_2048 == 1 || state.word_2048 == 4 {
            v2 = 0;
        }
        if gate_8527c4 != 0 && dword_7c4d24 != state.field_488 {
            v2 = 0;
        }
    }
    Some(Sub45e2b0Calls_r88 {
        v2,
        call_45e1b0: v2 != 0,
        call_45d8c0: state.byte_468 & 0x40 != 0 && v2 != 0,
        call_45cf20: (state.byte_468 as i8) < 0,
    })
}

// ---------------------------------------------------------------------------
// 0x0045BA50 - light cone candidate vertices and nearest selection
// ---------------------------------------------------------------------------

/// `sub_45BA50`: eight cone vertices emitted in the `else` branch from
/// `v15[36] = x` and `v15[38] = z`: `(-x,0,z)`, `(x,0,z)`, `(x,0,-z)`,
/// `(-x,0,-z)`, `(0,0,z)`, `(0,0,-z)`, `(-x,0,0)`, `(x,0,0)`.
pub fn sub_45ba50_cone_vertices_r88(x: f32, z: f32) -> [[f32; 3]; 8] {
    [
        [-x, 0.0, z],
        [x, 0.0, z],
        [x, 0.0, -z],
        [-x, 0.0, -z],
        [0.0, 0.0, z],
        [0.0, 0.0, -z],
        [-x, 0.0, 0.0],
        [x, 0.0, 0.0],
    ]
}

fn dot3_r88(a: [f32; 3], b: [f32; 3]) -> f64 {
    f64::from(a[2]) * f64::from(b[2])
        + f64::from(a[1]) * f64::from(b[1])
        + f64::from(a[0]) * f64::from(b[0])
}

/// `sub_45BA50`: minimum distance (twice-dot form via `sub_5470C0`) and the
/// winning candidate index; `None` when no candidate beats the initial
/// `best`.  The `sub_54BB90`/`sub_45B200`/`sub_45AA70` calls are not modeled.
pub fn sub_45ba50_nearest_r88(
    world: &[[f32; 3]],
    origin: [f32; 3],
    mut best: f32,
) -> (f32, Option<usize>) {
    let mut winner = None;
    for (index, &point) in world.iter().enumerate() {
        let delta = [
            point[0] - origin[0],
            point[1] - origin[1],
            point[2] - origin[2],
        ];
        let dist = dot3_r88(delta, delta);
        if dist < f64::from(best) {
            best = dist as f32;
            winner = Some(index);
        }
    }
    (best, winner)
}

// ---------------------------------------------------------------------------
// 0x00505400 / 0x00505FF0 - HUD debug delta and reset
// ---------------------------------------------------------------------------

/// `sub_505400`: `v4 = sub_451890(...)`; when zero the formatter prints the
/// empty string, otherwise `v2 = v3[5] - dword_8288B4` is passed to
/// `sub_49F820`.  Returns the delta only when a value was found.
pub fn sub_505400_delta_r88(found: bool, v3_5: f32, base_8288b4: i32) -> Option<f32> {
    if found {
        Some((f64::from(v3_5) - f64::from(base_8288b4)) as f32)
    } else {
        None
    }
}

/// State words cleared by `sub_505FF0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub505ff0State_r88 {
    pub dword_8288b4: i32,
    pub dword_8288e50: i32,
    pub dword_8288b8: i32,
}

/// `sub_505FF0`: zeroes `dword_8288B4`, calls `sub_505400`, releases and
/// clears `dword_828E50`, calls `sub_42E1F0(...)`, then zeroes `dword_8288B8`
/// and returns that result.
pub fn sub_505ff0_reset_r88(
    state: &mut Sub505ff0State_r88,
    mut render: impl FnMut(),
    mut release: impl FnMut(i32),
    mut finalize: impl FnMut() -> i32,
) -> i32 {
    state.dword_8288b4 = 0;
    render();
    if state.dword_8288e50 != 0 {
        release(state.dword_8288e50);
    }
    state.dword_8288e50 = 0;
    let result = finalize();
    state.dword_8288b8 = 0;
    result
}

// ---------------------------------------------------------------------------
// 0x00552840 - polygon bounding rectangle
// ---------------------------------------------------------------------------

/// `sub_552840`: scans `points` (`x`, `y`, stride 8 floats in C) starting
/// from zero min/max, grows `max_x` to the point record's extra `+24` field,
/// and returns `[min_x, min_y, max_x - min_x, max_y - min_y]`.  The
/// `sub_553700`/`sub_553900` callbacks are not modeled.
pub fn sub_552840_bbox_r88(points: &[[f32; 2]], extra_max_x: f32) -> [f32; 4] {
    let mut min_x = 0.0f32;
    let mut min_y = 0.0f32;
    let mut max_x = 0.0f32;
    let mut max_y = 0.0f32;
    for p in points {
        min_x = if min_x < p[0] { min_x } else { p[0] };
        min_y = if min_y < p[1] { min_y } else { p[1] };
        max_x = if max_x > p[0] { max_x } else { p[0] };
        max_y = if max_y > p[1] { max_y } else { p[1] };
    }
    if extra_max_x > max_x {
        max_x = extra_max_x;
    }
    [min_x, min_y, max_x - min_x, max_y - min_y]
}

// ---------------------------------------------------------------------------
// 0x00553600 - text-layout temporary buffer sizing
// ---------------------------------------------------------------------------

/// `sub_553600`: `v6 = strlen(text)+1`, `need = 4*(v6-1)`.  When `need`
/// exceeds `capacity`, it doubles the capacity if `need <= 2*capacity` and
/// calls `sub_552C30(new_need)`.  The stack buffer length is
/// `(((v6-1) << 7) + 3) & !3`.  Returns `(buffer_len, new_capacity)`.
pub fn sub_553600_sizing_r88(text_len: usize, mut capacity: i32) -> (i32, i32) {
    let v6 = text_len as i32 + 1;
    let mut need = 4 * (v6 - 1);
    if need > capacity {
        if need <= 2 * capacity {
            need = 2 * capacity;
        }
        capacity = need;
    }
    let buffer_len = (((v6 - 1) << 7).wrapping_add(3)) & !3;
    (buffer_len, capacity)
}

// ---------------------------------------------------------------------------
// 0x00553FB0 - async-file job record initialisation
// ---------------------------------------------------------------------------

/// Initial fields written by `sub_553FB0` before submission.  `word5` comes
/// from an unresolved register and is intentionally omitted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub553fb0Fields_r88 {
    pub words: [u32; 10],
    pub id: u32,
    pub name: Vec<u8>,
}

/// `sub_553FB0`: allocates a job via `sub_56DFD0`; on success clears slots
/// 2/3/4/6, sets slot 8 = 1, slot 9 = a2, slot 1 = the incremented shared
/// counter, stores a copy of the file name in slot 7, submits through
/// `sub_56DF30` and `sub_5469D0`, and returns the id.  Heap plumbing is not
/// modeled; this helper returns the field image when allocation succeeds.
pub fn sub_553fb0_init_r88(
    a2: i32,
    name: &[u8],
    counter: &mut u32,
    allocation_ok: bool,
) -> Option<Sub553fb0Fields_r88> {
    if !allocation_ok {
        return None;
    }
    let id = *counter;
    *counter = counter.wrapping_add(1);
    let mut words = [0u32; 10];
    words[1] = id;
    words[9] = a2 as u32;
    words[8] = 1;
    Some(Sub553fb0Fields_r88 {
        words,
        id,
        name: name.to_vec(),
    })
}

// ---------------------------------------------------------------------------
// 0x00551E40 - string/object teardown
// ---------------------------------------------------------------------------

/// `sub_551E40`: releases `a1[13]` through `sub_551040`, calls `sub_56AEF0`
/// for nonzero `a1[11]` and `a1[12]`, writes the class marker 1464421995 to
/// `a1[0]`, and returns `sub_545B30(a1)`.
pub fn sub_551e40_cleanup_r88(
    words: &mut [u32; 14],
    mut release_target: impl FnMut(u32),
    mut release_other: impl FnMut(),
    mut free_self: impl FnMut() -> i32,
) -> i32 {
    if words[13] != 0 {
        release_target(words[13]);
    }
    if words[11] != 0 {
        release_other();
    }
    if words[12] != 0 {
        release_other();
    }
    words[0] = 1_464_421_995;
    free_self()
}

// ---------------------------------------------------------------------------
// 0x00557120 - guarded virtual call
// ---------------------------------------------------------------------------

/// `sub_557120`: if `sub_56E180(a1, a1) == -1` return 0; otherwise dispatch
/// the virtual slot `(v1+8)->12`, run `sub_56E120()`, and return the slot's
/// result.
pub fn sub_557120_step_r88(
    a1: i32,
    mut check: impl FnMut(i32, i32) -> i32,
    mut dispatch: impl FnMut(i32) -> i32,
    mut cleanup: impl FnMut(),
) -> i32 {
    if check(a1, a1) == -1 {
        return 0;
    }
    let v3 = dispatch(a1);
    cleanup();
    v3
}

// ---------------------------------------------------------------------------
// 0x005251C0 - reset two table words and flag a request
// ---------------------------------------------------------------------------

/// `sub_5251C0`: zeroes `dword_87EE74` and `dword_87EE5C`, calls
/// `sub_54B010(a2, 0)`, re-calls it for a nonzero `dword_87EE68`, and sets
/// `dword_87EE80 = 1` when `a1 != 0`.
pub fn sub_5251c0_step_r88(
    a1: i32,
    a2: i32,
    table: &mut [u32; 3],
    mut call: impl FnMut(i32, i32) -> i32,
) -> i32 {
    table[0] = 0;
    table[1] = 0;
    let result = call(a2, 0);
    if table[2] != 0 {
        let _ = call(a2, 1);
    }
    if a1 != 0 {
        table[2] = 1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00526130 / 0x005261D0 - music-init gate and teardown
// ---------------------------------------------------------------------------

/// `sub_526130`: when `dword_87F338 != 0`, call `sub_526020()` and return
/// `sub_41F4C0(100, dword_7C3CF0, v0)`; otherwise returns `None` (the C
/// result register is not initialized on that path).
pub fn sub_526130_gate_r88(
    enabled: bool,
    arg: i32,
    mut before: impl FnMut(),
    mut call: impl FnMut(i32, i32) -> i32,
) -> Option<i32> {
    if !enabled {
        return None;
    }
    before();
    Some(call(100, arg))
}

/// `sub_5261D0`: when `dword_87F340 != 0`, calls `sub_526130()`, clears
/// `dword_87F354` if set, then clears `dword_87F340` itself.
pub fn sub_5261d0_teardown_r88(flags: &mut [u32; 2], mut call: impl FnMut()) -> bool {
    if flags[0] == 0 {
        return false;
    }
    call();
    if flags[1] != 0 {
        flags[1] = 0;
    }
    flags[0] = 0;
    true
}

// ---------------------------------------------------------------------------
// 0x0052F4F0 - release music resources
// ---------------------------------------------------------------------------

/// `sub_52F4F0`: calls `sub_5524E0()` and clears `dword_89A33C` when set;
/// calls `sub_545B30(v0)` and clears `dword_89A340` when set.
pub fn sub_52f4f0_release_r88(
    flags: &mut [u32; 2],
    mut release_a: impl FnMut(),
    mut release_b: impl FnMut(),
) {
    if flags[0] != 0 {
        release_a();
        flags[0] = 0;
    }
    if flags[1] != 0 {
        release_b();
        flags[1] = 0;
    }
}

// ---------------------------------------------------------------------------
// 0x0052C340 - two-step display reset
// ---------------------------------------------------------------------------

/// `sub_52C340`: `sub_49A680(a1, 0); return sub_49AC80(v2, v2, v2);`.
pub fn sub_52c340_step_r88(
    a1: i32,
    mut first: impl FnMut(i32, i32),
    mut second: impl FnMut(i32, i32, i32) -> i32,
    repeated: i32,
) -> i32 {
    first(a1, 0);
    second(repeated, repeated, repeated)
}

// ---------------------------------------------------------------------------
// 0x00551040 / 0x00551970 / 0x005571B0 / 0x005571C0 / 0x00557210 - thin calls
// ---------------------------------------------------------------------------

/// `sub_551040`: a null `a1` falls back to the default object at
/// `dword_9ED650`; when `a2 == a1[271]` it calls `sub_550C30(a1)`, then
/// returns the virtual slot `(*(_DWORD *)a2)->8` called with `a2`.
pub fn sub_551040_step_r88(
    a1_is_default: bool,
    a2_matches_271: bool,
    mut release: impl FnMut(),
    mut dispatch: impl FnMut(i32) -> i32,
    a2: i32,
) -> i32 {
    if (a1_is_default || a2_matches_271) && a2_matches_271 {
        release();
    }
    dispatch(a2)
}

/// `sub_551720` @ `0x00551720`: `result = sub_54D7C0(&v4, v6, v5)`; when
/// nonzero it fetches `v1 = sub_54D960()`, allocates `v4` bytes through
/// `plib_malloc_`, and returns `v1`; a zero probe result is returned as-is.
pub fn sub_551720_step_r88(
    mut probe: impl FnMut() -> (i32, i32),
    mut fetch: impl FnMut() -> i32,
    mut allocate: impl FnMut(i32),
) -> i32 {
    let (result, v4) = probe();
    if result != 0 {
        let v1 = fetch();
        allocate(v4);
        return v1;
    }
    result
}

/// `sub_551970`: `return sub_5517B0(a1, a2, a3, dword_5C39B0);`.
pub fn sub_551970_forward_r88(
    a1: u32,
    a2: u32,
    a3: i32,
    thread_word_5c39b0: u32,
    f: impl FnOnce(u32, u32, i32, u32) -> i32,
) -> i32 {
    f(a1, a2, a3, thread_word_5c39b0)
}

/// `sub_5571B0`: virtual slot `(*(a1+8))+36` called with `a2`.
pub fn sub_5571b0_virtual_r88(a2: i32, f: impl FnOnce(i32) -> i32) -> i32 {
    f(a2)
}

/// `sub_5571C0`: virtual slot `(*(a1+8))+40` called with no arguments.
pub fn sub_5571c0_virtual_r88(f: impl FnOnce() -> i32) -> i32 {
    f()
}

/// `sub_557210`: virtual slot `(*(a1+8))+52` called with `a2`.
pub fn sub_557210_virtual_r88(a2: i32, f: impl FnOnce(i32) -> i32) -> i32 {
    f(a2)
}

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn link_and_palette_forwarders_match_their_call_shapes() {
        let mut linked = None;
        let r = sub_43a620_step_r88(10, 20, |a, b| linked = Some((a, b)), || 7);
        assert_eq!(linked, Some((20, 18)));
        assert_eq!(r, 7);

        let mut seen = None;
        sub_461b40_forward_r88(1, 2, |a, b, tags| seen = Some((a, b, tags)));
        assert_eq!(seen, Some((1, 2, ["main", "body", "tail"])));
        let mut seen = None;
        sub_461b70_forward_r88(3, 4, |a, b, tags| seen = Some((a, b, tags)));
        assert_eq!(seen, Some((3, 4, ["lmain", "lb", "ltail"])));
    }

    #[test]
    fn lookup_forwarders_and_slot5_selector_are_exact() {
        let order = RefCell::new(Vec::new());
        let r = sub_475e20_step_r88(
            9,
            4,
            |a| {
                order.borrow_mut().push(a);
                a + 10
            },
            |a, b| {
                order.borrow_mut().push(a + b);
                a * b
            },
        );
        assert_eq!(*order.borrow(), vec![9, 23]);
        assert_eq!(r, 76);
        assert_eq!(sub_475e50_forward_r88(6, |a, b| a + b), 6);

        let got = sub_476bf0_slot5_r88(1, 2, |a, out, b| {
            for (i, v) in out.iter_mut().enumerate() {
                *v = (a + b + i as i32) as f32;
            }
        });
        assert_eq!(got, 8.0);
        assert_eq!(sub_47fca0_forward_r88(3, |a| a > 2), true);
        assert_eq!(sub_47fed0_forward_r88(3, |a| a > 4), false);
    }

    #[test]
    fn object_bind_and_argument_pair_helpers_match() {
        let mut bound = None;
        let (tag, ret) = sub_503f00_bind_r88(5, 0x0080_0000, |a2, t| {
            bound = Some((a2, t));
            a2 + t as i32
        });
        assert_eq!(bound, Some((5, 0x0080_0000)));
        assert_eq!(tag, 0x0080_0000);
        assert_eq!(ret, 0x0080_0005);

        let mut args = [3, 4];
        let r = sub_510c90_step_r88(2, &mut args, [9, 10], |a1, x, y| a1 * 100 + x * 10 + y);
        assert_eq!(r, 234);
        assert_eq!(args, [9, 10]);
    }

    #[test]
    fn reset_helpers_and_fixed_sequences_match() {
        let mut flag = 5;
        assert_eq!(sub_511210_reset_r88(&mut flag, || 66), 66);
        assert_eq!(flag, 0);

        let mut events = Vec::new();
        let r = sub_5116e0_sequence_r88(|id| events.push(id), || 88);
        assert_eq!(events, (0..7).collect::<Vec<_>>());
        assert_eq!(r, 88);

        let order = RefCell::new(Vec::new());
        sub_511720_sequence_r88(|| order.borrow_mut().push(1), || order.borrow_mut().push(2));
        assert_eq!(*order.borrow(), vec![1, 2]);
    }

    #[test]
    fn mode_selection_and_poll_count_match_sub_517920() {
        let log = RefCell::new(Vec::new());
        let r = sub_517920_run_r88(
            0,
            |_| unreachable!(),
            |m| log.borrow_mut().push(("m", m)),
            || log.borrow_mut().push(("p", 0)),
        );
        assert_eq!(r, 14);
        assert_eq!(log.borrow()[0], ("m", 1));
        assert_eq!(log.borrow().iter().filter(|e| e.0 == "p").count(), 15);
        log.borrow_mut().clear();
        let r = sub_517920_run_r88(
            5,
            |a| log.borrow_mut().push(("n", a)),
            |m| log.borrow_mut().push(("m", m)),
            || log.borrow_mut().push(("p", 0)),
        );
        assert_eq!(r, 14);
        assert_eq!(log.borrow()[0], ("n", 5));
        assert_eq!(log.borrow()[1], ("m", 2));
    }

    #[test]
    fn vector_link_and_pipeline_forwarders_match() {
        let words = [0, 1, 2, 3, 40, 50, 70, 60, 0, 0];
        let mut linked = None;
        let tail = sub_51a2c0_step_r88(
            &words,
            7,
            8,
            |a, b| linked = Some((a, b)),
            |a, b, c, d| a * 1000 + b * 100 + c * 10 + d,
        );
        assert_eq!(linked, Some((7, 8)));
        assert_eq!(tail, 45_670);

        let mut marker = 0;
        sub_522a70_forward_r88(&[0.0; 125], 1.5, 2, 77, |_a, b, c, d, m| {
            marker = m;
            assert_eq!((b, c, d), (1.5, 2, 0.0));
        });
        assert_eq!(marker, 77);

        let r = sub_5073f0_pipeline_r88(
            [1.0; 4],
            [2.0; 4],
            0.5,
            9.0,
            |v| [v[0] * 2.0, v[1], v[2], v[3]],
            |a, b, c| [a[0] + b[0], a[1] + b[1], c, 0.0],
            |v, a4| (v[0] + a4) as i32,
        );
        assert_eq!(r, 15);
    }

    #[test]
    fn lazy_api_wrappers_resolve_call_and_report_load_failure() {
        let mut slot = 0;
        let mut resolved = 0;
        let r = sub_58a50e_call_r88(
            &mut slot,
            1,
            2,
            3,
            |s| {
                resolved += 1;
                *s = 40;
                0
            },
            |p, a, b, c| (p + a + b + c) as u32,
        );
        assert_eq!(r, 46);
        assert_eq!(resolved, 1);
        assert_eq!(slot, 40);
        // Cached call does not invoke the resolver again.
        let r = sub_58a50e_call_r88(
            &mut slot,
            0,
            0,
            0,
            |_| unreachable!(),
            |p, _, _, _| p as u32,
        );
        assert_eq!(r, 40);

        let mut failed = 0;
        let r = sub_58a50e_call_r88(&mut failed, 1, 2, 3, |_| 123, |_, _, _, _| unreachable!());
        assert_eq!(r, 123);
        assert_eq!(failed, -1);
        let r = sub_58a50e_call_r88(
            &mut failed,
            1,
            2,
            3,
            |_| unreachable!(),
            |_, _, _, _| unreachable!(),
        );
        assert_eq!(r, 0x8000_0009);

        let mut slot = 0;
        let r = sub_58ba9e_call_r88(
            &mut slot,
            [1, 2, 3, 4, 5],
            |s| {
                *s = 10;
                0
            },
            |p, a, b, c, d, e| (p + a + b + c + d + e) as u32,
        );
        assert_eq!(r, 25);
        assert_eq!(sub_556150_tick_r88(|| 0x1234_5678), 0x1234_5678);
    }

    #[test]
    fn racer_countdown_gate_matches_sub_45e2b0() {
        let base = Sub45e2b0State_r88 {
            field_460: 2,
            byte_4: 1,
            byte_6: 0,
            word_2048: 0,
            field_488: 9,
            byte_468: 0,
        };
        let mut s = base;
        let out = sub_45e2b0_step_r88(&mut s, 2, 0, 9).unwrap();
        assert_eq!(s.field_460, 1);
        assert_eq!(out.v2, 0);
        assert!(!out.call_45e1b0);
        assert!(!out.call_45d8c0);
        assert!(!out.call_45cf20);

        let mut s = Sub45e2b0State_r88 {
            field_460: 0,
            byte_468: 0xc0,
            ..base
        };
        let out = sub_45e2b0_step_r88(&mut s, 2, 0, 9).unwrap();
        assert_eq!(out.v2, 1);
        assert!(out.call_45e1b0);
        assert!(out.call_45d8c0);
        assert!(out.call_45cf20);

        let mut s = Sub45e2b0State_r88 {
            byte_4: 0,
            field_460: 3,
            ..base
        };
        assert_eq!(sub_45e2b0_step_r88(&mut s, 2, 0, 9), None);
        assert_eq!(s.field_460, 2);

        let mut s = Sub45e2b0State_r88 {
            byte_6: 1,
            word_2048: 1,
            ..base
        };
        s.field_460 = 0;
        let out = sub_45e2b0_step_r88(&mut s, 2, 10, 99).unwrap();
        assert_eq!(out.v2, 0);
    }

    #[test]
    fn cone_vertices_and_nearest_point_match_sub_45ba50() {
        let v = sub_45ba50_cone_vertices_r88(2.0, 4.0);
        assert_eq!(v[0], [-2.0, 0.0, 4.0]);
        assert_eq!(v[1], [2.0, 0.0, 4.0]);
        assert_eq!(v[3], [-2.0, 0.0, -4.0]);
        assert_eq!(v[5], [0.0, 0.0, -4.0]);
        assert_eq!(v[6], [-2.0, 0.0, 0.0]);
        assert_eq!(v[7], [2.0, 0.0, 0.0]);

        let world = [[0.0f32, 0.0, 0.0], [3.0, 4.0, 0.0], [1.0, 0.0, 0.0]];
        let (best, idx) = sub_45ba50_nearest_r88(&world, [0.0, 0.0, 0.0], 100.0);
        assert_eq!(idx, Some(0));
        assert_eq!(best, 0.0);
        let (best, idx) = sub_45ba50_nearest_r88(&world, [1.0, 0.0, 0.0], 100.0);
        assert_eq!(idx, Some(2));
        assert_eq!(best, 0.0);
        let (best, idx) = sub_45ba50_nearest_r88(&world, [0.5, 0.0, 0.0], 100.0);
        assert_eq!(idx, Some(0));
        assert!((best - 0.25).abs() < 1e-6);
        let (_, idx) = sub_45ba50_nearest_r88(&world, [0.0, 0.0, 0.0], -1.0);
        assert_eq!(idx, None);
    }

    #[test]
    fn hud_delta_reset_and_bbox_match_their_branches() {
        assert_eq!(sub_505400_delta_r88(false, 5.0, 3), None);
        assert_eq!(sub_505400_delta_r88(true, 12.5, 10), Some(2.5));

        let mut state = Sub505ff0State_r88 {
            dword_8288b4: 4,
            dword_8288e50: 77,
            dword_8288b8: 9,
        };
        let log = RefCell::new(Vec::new());
        let r = sub_505ff0_reset_r88(
            &mut state,
            || log.borrow_mut().push("render"),
            |v| {
                log.borrow_mut()
                    .push(if v == 77 { "release" } else { "bad" })
            },
            || {
                log.borrow_mut().push("final");
                33
            },
        );
        assert_eq!(r, 33);
        assert_eq!(*log.borrow(), vec!["render", "release", "final"]);
        assert_eq!(state, Sub505ff0State_r88::default());

        let pts = [[1.0f32, 2.0], [-3.0, 4.0], [5.0, -6.0]];
        assert_eq!(sub_552840_bbox_r88(&pts, 4.0), [-3.0, -6.0, 8.0, 10.0]);
        assert_eq!(sub_552840_bbox_r88(&pts, 9.0), [-3.0, -6.0, 12.0, 10.0]);
        assert_eq!(sub_552840_bbox_r88(&[], 0.0), [0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn text_sizing_and_job_record_match_sub_553600_sub_553fb0() {
        assert_eq!(sub_553600_sizing_r88(0, 100), (0, 100));
        assert_eq!(sub_553600_sizing_r88(10, 100), (1280, 100));
        assert_eq!(sub_553600_sizing_r88(30, 100), (3840, 200));
        assert_eq!(sub_553600_sizing_r88(100, 100), (12800, 400));

        let mut counter = 5;
        assert_eq!(sub_553fb0_init_r88(1, b"a", &mut counter, false), None);
        assert_eq!(counter, 5);
        let fields = sub_553fb0_init_r88(42, b"file.bin", &mut counter, true).unwrap();
        assert_eq!(counter, 6);
        assert_eq!(fields.id, 5);
        assert_eq!(fields.words[1], 5);
        assert_eq!(fields.words[9], 42);
        assert_eq!(fields.words[8], 1);
        assert_eq!(&fields.words[2..=4], &[0, 0, 0]);
        assert_eq!(fields.words[6], 0);
        assert_eq!(fields.name, b"file.bin");
    }

    #[test]
    fn cleanup_guarded_dispatch_and_reset_helpers_match() {
        let mut words = [0u32; 14];
        words[11] = 1;
        words[12] = 2;
        words[13] = 99;
        let log = RefCell::new(Vec::new());
        let r = sub_551e40_cleanup_r88(
            &mut words,
            |v| log.borrow_mut().push(("target", v)),
            || log.borrow_mut().push(("other", 0)),
            || {
                log.borrow_mut().push(("free", 0));
                7
            },
        );
        assert_eq!(r, 7);
        assert_eq!(words[0], 1_464_421_995);
        assert_eq!(log.borrow().len(), 4);
        assert_eq!(log.borrow()[0], ("target", 99));

        let log = RefCell::new(Vec::new());
        let r = sub_557120_step_r88(
            4,
            |a, b| {
                log.borrow_mut().push(("check", a + b));
                -1
            },
            |_| unreachable!(),
            || unreachable!(),
        );
        assert_eq!(r, 0);
        assert_eq!(*log.borrow(), vec![("check", 8)]);
        let r = sub_557120_step_r88(
            4,
            |_, _| 0,
            |a| a * 3,
            || log.borrow_mut().push(("cleanup", 0)),
        );
        assert_eq!(r, 12);
        assert_eq!(log.borrow().last(), Some(&("cleanup", 0)));

        let mut table = [1u32, 2, 0];
        let r = sub_5251c0_step_r88(0, 6, &mut table, |_, _| 9);
        assert_eq!((r, table), (9, [0, 0, 0]));
        table[2] = 1;
        let r = sub_5251c0_step_r88(1, 6, &mut table, |a, b| a + b);
        assert_eq!(r, 6);
        assert_eq!(table, [0, 0, 1]);

        let mut flags = [1u32, 1];
        let mut calls = 0;
        assert!(sub_5261d0_teardown_r88(&mut flags, || calls += 1));
        assert_eq!((flags, calls), ([0, 0], 1));
        assert!(!sub_5261d0_teardown_r88(&mut flags, || unreachable!()));

        let gate_log = RefCell::new(Vec::new());
        assert_eq!(
            sub_526130_gate_r88(false, 5, || unreachable!(), |_, _| unreachable!()),
            None
        );
        assert_eq!(
            sub_526130_gate_r88(
                true,
                5,
                || gate_log.borrow_mut().push("before"),
                |a, b| {
                    gate_log.borrow_mut().push("call");
                    a + b
                }
            ),
            Some(105)
        );
        assert_eq!(*gate_log.borrow(), vec!["before", "call"]);

        let mut flags = [1u32, 1];
        let rel = RefCell::new(Vec::new());
        sub_52f4f0_release_r88(
            &mut flags,
            || rel.borrow_mut().push("a"),
            || rel.borrow_mut().push("b"),
        );
        assert_eq!(flags, [0, 0]);
        assert_eq!(*rel.borrow(), vec!["a", "b"]);
    }

    #[test]
    fn display_reset_sequence_matches_sub_52c340() {
        let log = RefCell::new(Vec::new());
        let r = sub_52c340_step_r88(
            9,
            |a, b| {
                log.borrow_mut().push(("first", a));
                assert_eq!(b, 0);
            },
            |a, b, c| {
                log.borrow_mut().push(("second", a + b + c));
                1
            },
            4,
        );
        assert_eq!(r, 1);
        assert_eq!(*log.borrow(), vec![("first", 9), ("second", 12)]);
    }

    #[test]
    fn release_dispatch_and_virtual_thunks_match() {
        let mut released = 0;
        let r = sub_551040_step_r88(true, true, || released += 1, |a2| a2 + 1, 41);
        assert_eq!((r, released), (42, 1));
        let r = sub_551040_step_r88(false, false, || unreachable!(), |a2| a2 * 2, 7);
        assert_eq!(r, 14);

        let mut alloc = 0;
        let r = sub_551720_step_r88(|| (1, 32), || 77, |n| alloc = n);
        assert_eq!((r, alloc), (77, 32));
        let r = sub_551720_step_r88(|| (0, 32), || unreachable!(), |_| unreachable!());
        assert_eq!(r, 0);

        let v = sub_551970_forward_r88(0x11, 0x22, -3, 0x99, |a, b, c, d| {
            assert_eq!((a, b, c, d), (0x11, 0x22, -3, 0x99));
            555
        });
        assert_eq!(v, 555);
        assert_eq!(sub_5571b0_virtual_r88(8, |a| a + 2), 10);
        assert_eq!(sub_5571c0_virtual_r88(|| 12), 12);
        assert_eq!(sub_557210_virtual_r88(5, |a| a * 3), 15);
    }
}
