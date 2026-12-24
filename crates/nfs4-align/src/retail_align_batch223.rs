//! Retail 4.50 alignment batch 223.
//!
//! Candidates were selected from `docs/data/function_inventory.json` entries
//! with `status == "untouched"`, `is_lib == false`, `is_thunk == false` and
//! `decompiled_ok == true`.  A global identifier scan of
//! `docs/FUNCTION_ALIGNMENT.md` and `crates/**/*.rs` left only five strictly
//! unused names in `0x00480000..0x00500000`; as agreed with the lead this
//! batch extends into the adjacent `0x00500000..0x00550000` window.  The
//! actual EA span of the 35 entries below is `0x00493490..0x00549D80`.
//!
//! Each helper restates one Hex-Rays function (or one clearly delimited
//! branch when the original is a large state machine) with the decompiled
//! constants, bit masks and call argument order pinned down by assertions.
//! External callees are closures so tests never need game data or a GPU.
//! Floating constants whose values are quoted in tests were read from
//! `build/rdc/pairfinal.full.bin` at the cited virtual addresses.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00480000..0x00500000 window (the five names left unused there)
// ---------------------------------------------------------------------------

/// `sub_493490` (`0x00493490`): translates `dword_7C4BEC` into `v20`
/// (0 -> 1, 1/2/3 -> 2, 4 -> `dword_826566 >> 16`), fills `word_5B45A0[0..8]`
/// with ones and clears the tail from `8 - v20 + 1`, then clamps
/// `dword_7C4D00` to `min(count, 8 - v20)` (or 0 when negative).
pub fn sub_493490_voice_slots(
    mode_7c4bec: i32,
    mode4_shifted_826566: i32,
    active_count_7c4d00: i32,
) -> ([u8; 8], i32) {
    let v20 = match mode_7c4bec {
        0 => 1,
        1 | 2 | 3 => 2,
        4 => mode4_shifted_826566,
        _ => 0,
    };
    let mut word = [1u8; 8];
    let start = 8 - v20 + 1;
    if (0..=7).contains(&start) {
        for i in start as usize..8 {
            word[i] = 0;
        }
    }
    let clamped = if active_count_7c4d00 >= 0 {
        active_count_7c4d00.min(8 - v20)
    } else {
        0
    };
    (word, clamped)
}

/// `sub_4E2960` (`0x004E2960`): the entry predicate and mode lookup.  The
/// body only runs when `dword_7C3D44 != 2`, `dword_7C4CFC != 0`, the
/// collision probe did not hit, the id word is not 1, `a7[16] != 0`,
/// `a7[19] == 0` and the `dword_5BFE0C` table entry is 10.  The index is
/// `216 * phase + 9 * (slot_byte & 0x1F)`.
pub fn sub_4e2960_accepts(
    dword_7c3d44: i32,
    dword_7c4cfc: i32,
    collision_probe_hit: bool,
    id_word: i32,
    a7_16: i32,
    a7_19: i32,
    table_entry: i32,
) -> bool {
    dword_7c3d44 != 2
        && dword_7c4cfc != 0
        && !collision_probe_hit
        && id_word != 1
        && a7_16 != 0
        && a7_19 == 0
        && table_entry == 10
}

/// `sub_4E2960`: `dword_5BFE0C[216 * sub_5425F0() + 9 * v127]` index.
pub fn sub_4e2960_table_index(phase: i32, slot_byte: u8) -> usize {
    (216 * phase + 9 * i32::from(slot_byte & 0x1F)) as usize
}

/// `sub_4F5B20` (`0x004F5B20`): the first gate.  Hex-Rays compares the
/// `sub_5470C0` probe result against zero (only `< 0` passes), requires
/// `sub_4F4F90(a1) != 0`, `a1.byte[6] != 0` and `a1.f32[32] > dbl_59A4ED`.
/// `dbl_59A4ED` is `0.9722222222222222` (bits `0x3fef1c71c71c71c7`).
pub const SUB_4F5B20_DBL_59A4ED: f64 = 0.9722222222222222;

/// `sub_4F5B20`: `fabs(probe) * flt_59A515` stored at `a1 + 0x1AC`.
/// `flt_59A515` is 4.0 (bits `0x40800000`).
pub fn sub_4f5b20_pitch_scale(probe_dot: f32) -> f32 {
    probe_dot.abs() * 4.0
}

/// `sub_4F5B20`: entry gate with the external `sub_4F4F90` result and the
/// `dbl_59A4ED` comparison.  The threshold is a literal in the original.
pub fn sub_4f5b20_first_gate(
    probe_dot: f32,
    probe_4f4f90_nonzero: bool,
    flag_byte_6: u8,
    value_at_80: f32,
) -> bool {
    probe_dot < 0.0
        && probe_4f4f90_nonzero
        && flag_byte_6 != 0
        && f64::from(value_at_80) > 0.9722222222222222
}

/// `sub_4FCAD0` (`0x004FCAD0`): the per-racer history copy block guarded by
/// `dword_7C4D84[28 * racer[122]] == 1 && (dword_7C4D30 & 4) == 0`.
/// It copies three eight-dword arrays (88/120, 152/184, 216/248) plus the
/// pairs 12/16 and 364/368.  `target` is the object pointed to by `a1+1140`.
pub fn sub_4fcad0_copy_history(
    target: &mut [u32; 93],
    class_enabled: bool,
    global_4: bool,
) -> bool {
    if !(class_enabled && !global_4) {
        return false;
    }
    target[3] = target[4];
    target[91] = target[92];
    for i in 0..8 {
        target[22 + i] = target[30 + i];
        target[54 + i] = target[62 + i];
        target[38 + i] = target[46 + i];
    }
    true
}

/// `sub_4FFA20` (`0x004FFA20`): the `a1.byte[1135] != 0` branch.  It subtracts
/// 150 from `progress` (`a1+1248`), clamps upward to the `v76[93]` floor,
/// clears `a1+1252` and `a1+1256`, sets the local output to 0.0 and returns
/// `a1` immediately (the Rust `Some(0.0)` means this early return).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4ffa20State {
    pub progress_1248: i32,
    pub flag_1252: i32,
    pub flag_1256: i32,
}

pub fn sub_4ffa20_reset_branch(
    state: &mut Sub4ffa20State,
    min_progress: i32,
    flag_1135: u8,
) -> Option<f32> {
    if flag_1135 == 0 {
        return None;
    }
    state.progress_1248 = state.progress_1248.wrapping_sub(150);
    if state.progress_1248 <= min_progress {
        state.progress_1248 = min_progress;
    }
    state.flag_1252 = 0;
    state.flag_1256 = 0;
    Some(0.0)
}

// ---------------------------------------------------------------------------
// Adjacent 0x00500000..0x00550000 window
// ---------------------------------------------------------------------------

/// `sub_534030` (`0x00534030`): `_wcpp_1_unwind_leave__51();` - a no-argument
/// unwind helper whose C body has no observable memory effect.
pub fn sub_534030() {}

/// `sub_510A50` (`0x00510A50`): `result = sub_503F30(dword_828FD0);
/// dword_828FD0 = v1; return result;` Hex-Rays lost the `edx` result, so the
/// closure returns `(result, next_global)` explicitly.
pub fn sub_510A50(global_828fd0: &mut i32, step: impl FnOnce(i32) -> (i32, i32)) -> i32 {
    let (result, next) = step(*global_828fd0);
    *global_828fd0 = next;
    result
}

/// `sub_53C8F0` (`0x0053C8F0`): calls `sub_4E4F10(dword_8AF2D0, this)` and
/// then `sub_4E4F10(dword_8AF090, v1)`.  The second `ecx` value is explicit.
pub fn sub_53C8F0(
    global_a: i32,
    global_b: i32,
    this: i32,
    second_arg: i32,
    mut dispatch: impl FnMut(i32, i32),
) {
    dispatch(global_a, this);
    dispatch(global_b, second_arg);
}

/// `sub_549D64` (`0x00549D64`): indexes `dword_9E6FC4[byte(*(a1-12))]`,
/// takes `dword[table + 4]` as the first argument and forwards `a1-12` as
/// the second.  Pointer memory is modelled by table indices plus node word
/// pairs; the caller passes the already-offset `record_ptr`.
pub fn sub_549D64(
    selector_word: u32,
    record_ptr: usize,
    table: &[u32],
    nodes: &[[u32; 2]],
    mut dispatch: impl FnMut(u32, usize),
) -> bool {
    let selector = (selector_word & 0xFF) as usize;
    let Some(&node) = table.get(selector) else {
        return false;
    };
    let Some(words) = nodes.get(node as usize) else {
        return false;
    };
    dispatch(words[1], record_ptr);
    true
}

/// `sub_517220` (`0x00517220`): stores `sub_5469B0()` in `dword_8535BC` and
/// loops `sub_546A20(); sub_517400();` forever.  `iterations` is the bounded
/// test harness for the infinite loop.
pub fn sub_517220(
    init_5469b0: impl FnOnce() -> i32,
    iterations: usize,
    mut on_tick: impl FnMut(),
    mut on_frame: impl FnMut(),
) -> i32 {
    let first = init_5469b0();
    for _ in 0..iterations {
        on_tick();
        on_frame();
    }
    first
}

/// `sub_5223C0` (`0x005223C0`): only when `dword_867504 != 0` it calls
/// `sub_545B30(0)` and writes the (lost) `ecx` result back to `dword_867504`.
pub fn sub_5223C0(flag_867504: &mut i32, call: impl FnOnce(i32) -> (i32, i32)) -> Option<i32> {
    if *flag_867504 != 0 {
        let (result, next_flag) = call(0);
        *flag_867504 = next_flag;
        Some(result)
    } else {
        None
    }
}

/// `sub_525180` (`0x00525180`): when `dword_87EE68 != 0`, calls
/// `sub_54B010(0, a2)` and stores the lost `ecx` result in `dword_87EE68`.
pub fn sub_525180(
    flag_87ee68: &mut i32,
    a2: i32,
    call: impl FnOnce(i32, i32) -> (i32, i32),
) -> Option<i32> {
    if *flag_87ee68 != 0 {
        let (result, next_flag) = call(0, a2);
        *flag_87ee68 = next_flag;
        Some(result)
    } else {
        None
    }
}

/// `sub_5115F0` (`0x005115F0`): `sub_534020(); sub_4F7340();
/// dword_828FDC = v0; sub_4F7340(); return sub_510A00();`
pub fn sub_5115F0(
    edx_value: i32,
    global_828fdc: &mut i32,
    mut on_call: impl FnMut(&'static str),
    last_510a00: impl FnOnce() -> i32,
) -> i32 {
    on_call("534020");
    on_call("4f7340");
    *global_828fdc = edx_value;
    on_call("4f7340");
    on_call("510a00");
    last_510a00()
}

/// `sub_5133A0` (`0x005133A0`): `if (dword_82581C == 0 &&
/// (u32)dword_8290A0 <= 1) return sub_513070();` otherwise the C result is
/// undefined, represented by `None`.
pub fn sub_5133A0(
    flag_82581c: i32,
    value_8290a0: u32,
    call_513070: impl FnOnce() -> i32,
) -> Option<i32> {
    if flag_82581c == 0 && value_8290a0 <= 1 {
        Some(call_513070())
    } else {
        None
    }
}

/// `sub_53C340` (`0x0053C340`): `sub_4E4F10(&unk_8AF1B0, this)` then
/// `sub_517360(28, nullptr, v1, sub_53C490)`.
pub fn sub_53C340(
    this: i32,
    v1: i32,
    mut on_store: impl FnMut(i32, i32),
    dispatch_517360: impl FnOnce(i32, i32, i32, i32) -> i32,
) -> i32 {
    on_store(0x008A_F1B0, this);
    dispatch_517360(28, 0, v1, 0x0053_C490)
}

/// `sub_505F10` (`0x00505F10`): `v1 = sub_4917C0(a1);
/// return sub_505530(v1, v2);` The lost `edx` value is an explicit input.
pub fn sub_505F10(
    a1: i32,
    resolve_4917c0: impl FnOnce(i32) -> i32,
    edx_value: i32,
    dispatch_505530: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    let v1 = resolve_4917c0(a1);
    dispatch_505530(v1, edx_value)
}

/// `sub_546BE0` (`0x00546BE0`): exit path: `off_5C3A28(); off_5C3A2C();`,
/// optional `dword_5C5FDC()`, then if `dword_9EED30 != 0` optional
/// `dword_5C5F94()`; otherwise `_DoneExceptionHandler_(); _FiniRtns();
/// off_5C5F88();`.  Finally `ExitProcess(v1)`, where `v1` is the `edx` value.
pub fn sub_546BE0(
    edx_exit_code: u32,
    dword_9eed30: u32,
    has_5c5fdc: bool,
    has_5c5f94: bool,
    mut on_call: impl FnMut(&'static str),
) -> u32 {
    on_call("5c3a28");
    on_call("5c3a2c");
    if has_5c5fdc {
        on_call("5c5fdc");
    }
    if dword_9eed30 != 0 {
        if has_5c5f94 {
            on_call("5c5f94");
        }
    } else {
        on_call("DoneExceptionHandler");
        on_call("FiniRtns");
        on_call("5c5f88");
    }
    on_call("ExitProcess");
    edx_exit_code
}

/// `sub_53CA20` (`0x0053CA20`): `sub_4E52A0(dword_8AF2D0, a1, a2)` and then
/// returns `sub_4E52A0(dword_8AF090, a1, v2)`.
pub fn sub_53CA20(
    global_a: i32,
    global_b: i32,
    a1: i32,
    a2: i32,
    v2: i32,
    mut dispatch: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    dispatch(global_a, a1, a2);
    dispatch(global_b, a1, v2)
}

/// `sub_545950` (`0x00545950`): the header lives 16 bytes before `a1`;
/// `v2 = *(u16*)(header + 2)`.  Only when `v2 & 0x100 != 0` it returns
/// `*(u32*)(header + 4) + v5 + sub_5455F0(v2)`, else 0.  `header` is the
/// 8 relevant bytes at `a1-16`; the lost `v5` register is explicit.
pub fn sub_545950(header: &[u8], v5: i32, decode_5455f0: impl FnOnce(u16) -> i32) -> i32 {
    if header.len() < 8 {
        return 0;
    }
    let v2 = u16::from_le_bytes([header[2], header[3]]);
    if v2 & 0x100 == 0 {
        return 0;
    }
    let addend = i32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    addend.wrapping_add(v5).wrapping_add(decode_5455f0(v2))
}

/// `sub_546BB4` (`0x00546BB4`): `off_5C3A28();
/// if ((BYTE)dword_9EED30 == 0) _FiniRtns(); sub_546BE0();`
pub fn sub_546BB4(dword_9eed30: u32, mut on_call: impl FnMut(&'static str)) {
    on_call("5c3a28");
    if dword_9eed30 as u8 == 0 {
        on_call("FiniRtns");
    }
    on_call("546be0");
}

/// `sub_5115C0` (`0x005115C0`): fixed call chain ending in
/// `return sub_511210()`.
pub fn sub_5115C0(mut on_call: impl FnMut(&'static str), last_511210: impl FnOnce() -> i32) -> i32 {
    on_call("46cf00");
    on_call("wcpp_unwind_leave_27");
    on_call("522370");
    on_call("539cc0");
    on_call("528ce0");
    on_call("4cd6b0");
    on_call("542510");
    on_call("511210");
    last_511210()
}

/// `sub_521030` (`0x00521030`): when `dword_7C4BE4 <= 1`, sets
/// `dword_5BF26C = dword_5BF270 = 1`, calls `sub_5239F0(); sub_51CC50();`
/// and returns `sub_521830()`.
pub fn sub_521030(
    dword_7c4be4: i32,
    globals_5bf26c_5bf270: &mut [i32; 2],
    mut on_call: impl FnMut(&'static str),
    last_521830: impl FnOnce() -> i32,
) -> Option<i32> {
    if dword_7c4be4 <= 1 {
        globals_5bf26c_5bf270[0] = 1;
        globals_5bf26c_5bf270[1] = 1;
        on_call("5239f0");
        on_call("51cc50");
        on_call("521830");
        Some(last_521830())
    } else {
        None
    }
}

/// `sub_5211A0` (`0x005211A0`): when `dword_82581C == 0 &&
/// dword_7C4BE4 <= 1`, sets the same two globals, calls `sub_523B00()` and
/// returns `sub_51CC90(v0)`; `v0` is the lost `ecx` register, explicit here.
pub fn sub_5211A0(
    dword_82581c: i32,
    dword_7c4be4: i32,
    this_arg: i32,
    globals_5bf26c_5bf270: &mut [i32; 2],
    mut on_call: impl FnMut(&'static str),
    last_51cc90: impl FnOnce(i32) -> i32,
) -> Option<i32> {
    if dword_82581c == 0 && dword_7c4be4 <= 1 {
        globals_5bf26c_5bf270[0] = 1;
        globals_5bf26c_5bf270[1] = 1;
        on_call("523b00");
        on_call("51cc90");
        Some(last_51cc90(this_arg))
    } else {
        None
    }
}

/// `sub_541840` (`0x00541840`): `sub_5400A0(1, 2); sub_53FBD0(2); return a1;`
pub fn sub_541840(a1: i32, log: &mut Vec<String>) -> i32 {
    log.push("5400a0(1,2)".to_string());
    log.push("53fbd0(2)".to_string());
    a1
}

/// `sub_541880` (`0x00541880`): `sub_5400A0(1, 3); sub_53FBD0(3); return a1;`
pub fn sub_541880(a1: i32, log: &mut Vec<String>) -> i32 {
    log.push("5400a0(1,3)".to_string());
    log.push("53fbd0(3)".to_string());
    a1
}

/// `sub_5418C0` (`0x005418C0`): `sub_5400A0(1, 4); sub_53FBD0(4); return a1;`
pub fn sub_5418C0(a1: i32, log: &mut Vec<String>) -> i32 {
    log.push("5400a0(1,4)".to_string());
    log.push("53fbd0(4)".to_string());
    a1
}

/// `sub_511620` (`0x00511620`): `sub_5197D0(a1); sub_46C9B0();
/// sub_4CD930(); sub_4E6EB0(); sub_5286B0(); return sub_4307C0();`
pub fn sub_511620(a1: i32, log: &mut Vec<String>, last_4307c0: impl FnOnce() -> i32) -> i32 {
    log.push(format!("5197d0({a1})"));
    log.push("46c9b0".to_string());
    log.push("4cd930".to_string());
    log.push("4e6eb0".to_string());
    log.push("5286b0".to_string());
    log.push("4307c0".to_string());
    last_4307c0()
}

/// `sub_50D6B0` (`0x0050D6B0`): `sub_4F0240(dword_7C3D34 != 0);
/// sub_4F0260(&dword_5BA2FC); return sub_4F0370(a1);`
pub fn sub_50D6B0(
    a1: i32,
    dword_7c3d34: i32,
    mut on_call: impl FnMut(String),
    set_color_4f0370: impl FnOnce(i32) -> i32,
) -> i32 {
    on_call(format!("4f0240({})", dword_7c3d34 != 0));
    on_call("4f0260(5ba2fc)".to_string());
    on_call(format!("4f0370({a1})"));
    set_color_4f0370(a1)
}

/// `sub_517980` (`0x00517980`): `sub_4EC880(0);`, optional
/// `sub_484B80()` when `a1 != 0`, then polls `sub_49EA40(1)` until it
/// returns 0, calling `sub_54A790(a1)` after every non-zero poll.
pub fn sub_517980(a1: i32, polls: &[i32], mut on_call: impl FnMut(String)) -> i32 {
    on_call("4ec880(0)".to_string());
    if a1 != 0 {
        on_call("484b80".to_string());
    }
    for &poll in polls {
        if poll == 0 {
            return 0;
        }
        on_call(format!("54a790({a1})"));
    }
    0
}

/// `sub_511540` (`0x00511540`): `_wcpp_1_unwind_leave__25();` then the
/// alternating `sub_4F7340` sequence around 522300/539CA0/4CE720/528C20 and
/// a final `return sub_4F7340()`.
pub fn sub_511540(last_4f7340: i32, mut on_call: impl FnMut(&'static str)) -> i32 {
    on_call("wcpp_unwind_leave_25");
    on_call("4f7340");
    on_call("522300");
    on_call("4f7340");
    on_call("539ca0");
    on_call("4f7340");
    on_call("4ce720");
    on_call("4f7340");
    on_call("528c20");
    on_call("4f7340");
    last_4f7340
}

/// `sub_5057C0` (`0x005057C0`): clears the two `word_5BE938/93A` words,
/// `v1 = sub_492490(this); sub_505530(v1, v2);`, then reads the object
/// pointer from `off_5BEB50 + 14`, writes `*(u16*)(object + 118) = 2` and
/// returns the pointer.  The target word and pointer are explicit.
pub fn sub_5057C0(
    this: i32,
    words_5be938_93a: &mut [u16; 2],
    v2: i32,
    resolve_492490: impl FnOnce(i32) -> i32,
    dispatch_505530: impl FnOnce(i32, i32),
    target_word_118: &mut u16,
    target_pointer: i32,
) -> i32 {
    words_5be938_93a[0] = 0;
    words_5be938_93a[1] = 0;
    let v1 = resolve_492490(this);
    dispatch_505530(v1, v2);
    *target_word_118 = 2;
    target_pointer
}

/// `sub_513C50` (`0x00513C50`): zeroes the 5696-byte buffer (1424 dwords),
/// stores `a1` at index 1424, `1` at index 0, `sub_513BF0` at index 1414,
/// calls `sub_466E10(buffer, v2)` and returns 0.
pub fn sub_513C50(
    a1: i32,
    buffer: &mut [u32; 1425],
    v2: i32,
    dispatch_466e10: impl FnOnce(&mut [u32; 1425], i32),
) -> i32 {
    for word in buffer.iter_mut() {
        *word = 0;
    }
    buffer[1424] = a1 as u32;
    buffer[0] = 1;
    buffer[1414] = 0x0051_3BF0;
    dispatch_466e10(buffer, v2);
    0
}

/// `sub_522620` (`0x00522620`): `v3 = dword_7C4CF0; a1.byte[4] = 1;
/// sub_4F4590(a1, a2, v3, a3); a1.dword[240] = a1.dword[248]; return a1;`
/// The 64-dword record covers offsets up to 248.
pub fn sub_522620(
    a1: &mut [u32; 64],
    a2: i32,
    a3: f32,
    dword_7c4cf0: i32,
    compute_4f4590: impl FnOnce(&mut [u32; 64], i32, i32, f32),
) -> usize {
    a1[1] = (a1[1] & 0xFFFF_FF00) | 1;
    compute_4f4590(a1, a2, dword_7c4cf0, a3);
    a1[60] = a1[62];
    a1.as_ptr() as usize
}

/// Single-record accounting extracted from `sub_549D80` (`0x00549D80`):
/// if `amount > remaining`, carry the excess and clamp `amount` to
/// `remaining`; `used += amount; remaining -= amount`; when
/// `used >= limit` call `sub_549CD8(record[1])`.  The caller repeats with the
/// returned carry for the next record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub549d80Record {
    pub id: u32,
    pub used: u32,
    pub limit: u32,
    pub remaining: u32,
}

pub fn sub_549D80(
    record: &mut Sub549d80Record,
    mut amount: u32,
    mut on_full: impl FnMut(u32),
) -> u32 {
    let carry = if amount > record.remaining {
        let excess = amount - record.remaining;
        amount = record.remaining;
        excess
    } else {
        0
    };
    record.used = record.used.wrapping_add(amount);
    record.remaining -= amount;
    if record.used >= record.limit {
        on_full(record.id);
    }
    carry
}

/// `sub_52F7B0` (`0x0052F7B0`): only when `dword_898B24 == 0` it computes
/// `v6 = sub_52FA80()` and calls `sub_52F670(a1, (int)((double)a2 - v6), a3)`.
pub fn sub_52F7B0(
    a1: &mut [u8],
    a2: i32,
    a3: i32,
    dword_898b24: i32,
    probe_52fa80: impl FnOnce() -> f32,
    dispatch_52f670: impl FnOnce(&mut [u8], i32, i32),
) -> bool {
    if dword_898b24 != 0 {
        return false;
    }
    let v6 = f64::from(probe_52fa80());
    let adjusted = (f64::from(a2) - v6) as i32;
    dispatch_52f670(a1, adjusted, a3);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_string()).collect()
    }

    #[derive(Clone, Default)]
    struct Log(std::rc::Rc<std::cell::RefCell<Vec<String>>>);

    impl Log {
        fn new() -> Self {
            Self::default()
        }

        fn push(&self, value: impl Into<String>) {
            self.0.borrow_mut().push(value.into());
        }

        fn take(&self) -> Vec<String> {
            std::mem::take(&mut *self.0.borrow_mut())
        }
    }

    #[test]
    fn voice_slots_match_sub_493490_mode_table_and_clamp() {
        let (mask, count) = sub_493490_voice_slots(0, 0, 5);
        assert_eq!(mask, [1u8; 8]);
        assert_eq!(count, 5);

        let (mask, count) = sub_493490_voice_slots(1, 0, 8);
        assert_eq!(mask, [1, 1, 1, 1, 1, 1, 1, 0]);
        assert_eq!(count, 6);

        let (mask, count) = sub_493490_voice_slots(2, 0, 9);
        assert_eq!(mask, [1, 1, 1, 1, 1, 1, 1, 0]);
        assert_eq!(count, 6);

        let (mask, count) = sub_493490_voice_slots(4, 3, 8);
        assert_eq!(mask, [1, 1, 1, 1, 1, 1, 0, 0]);
        assert_eq!(count, 5);

        let (_, count) = sub_493490_voice_slots(4, 3, -1);
        assert_eq!(count, 0);
    }

    #[test]
    fn gate_4e2960_requires_every_decompiled_precondition() {
        assert!(sub_4e2960_accepts(1, 5, false, 0, 7, 0, 10));
        assert!(!sub_4e2960_accepts(2, 5, false, 0, 7, 0, 10));
        assert!(!sub_4e2960_accepts(1, 0, false, 0, 7, 0, 10));
        assert!(!sub_4e2960_accepts(1, 5, true, 0, 7, 0, 10));
        assert!(!sub_4e2960_accepts(1, 5, false, 1, 7, 0, 10));
        assert!(!sub_4e2960_accepts(1, 5, false, 0, 0, 0, 10));
        assert!(!sub_4e2960_accepts(1, 5, false, 0, 7, 1, 10));
        assert!(!sub_4e2960_accepts(1, 5, false, 0, 7, 0, 11));
        assert_eq!(sub_4e2960_table_index(2, 0x25), 477);
        assert_eq!(sub_4e2960_table_index(0, 0xFF), 279);
    }

    #[test]
    fn gate_4f5b20_and_pitch_scale_match_pairfinal_constants() {
        assert_eq!(0x3fef_1c71_c71c_71c7_u64, 0.9722222222222222_f64.to_bits());
        assert_eq!(0x4080_0000_u32, 4.0_f32.to_bits());
        assert!(sub_4f5b20_first_gate(-0.5, true, 1, 1.0));
        assert!(!sub_4f5b20_first_gate(-0.5, true, 1, 0.9722222));
        assert!(!sub_4f5b20_first_gate(0.0, true, 1, 1.0));
        assert!(!sub_4f5b20_first_gate(-0.5, false, 1, 1.0));
        assert!(!sub_4f5b20_first_gate(-0.5, true, 0, 1.0));
        assert_eq!(sub_4f5b20_pitch_scale(f32::from_bits(0xC000_0000)), 8.0);
        assert_eq!(sub_4f5b20_pitch_scale(-0.25), 1.0);
    }

    #[test]
    fn history_copy_block_matches_sub_4fcad0_decompiled_offsets() {
        let mut target = [0u32; 93];
        for (i, cell) in target.iter_mut().enumerate() {
            *cell = 0x1000 + i as u32;
        }
        assert!(sub_4fcad0_copy_history(&mut target, true, false));
        assert_eq!(target[3], 0x1004);
        assert_eq!(target[91], 0x105C);
        for i in 0..8 {
            assert_eq!(target[22 + i], 0x1000 + (30 + i) as u32);
            assert_eq!(target[38 + i], 0x1000 + (46 + i) as u32);
            assert_eq!(target[54 + i], 0x1000 + (62 + i) as u32);
        }
        let before = target;
        assert!(!sub_4fcad0_copy_history(&mut target, true, true));
        assert_eq!(target, before);
        assert!(!sub_4fcad0_copy_history(&mut target, false, false));
        assert_eq!(target, before);
    }

    #[test]
    fn reset_branch_4ffa20_subtracts_150_and_clamps_to_floor() {
        let mut state = Sub4ffa20State {
            progress_1248: 400,
            flag_1252: 1,
            flag_1256: 1,
        };
        assert_eq!(sub_4ffa20_reset_branch(&mut state, 100, 1), Some(0.0));
        assert_eq!(state.progress_1248, 250);
        assert_eq!((state.flag_1252, state.flag_1256), (0, 0));

        let mut state = Sub4ffa20State {
            progress_1248: 200,
            flag_1252: 1,
            flag_1256: 1,
        };
        assert_eq!(sub_4ffa20_reset_branch(&mut state, 100, 1), Some(0.0));
        assert_eq!(state.progress_1248, 100);

        let mut state = Sub4ffa20State {
            progress_1248: 400,
            flag_1252: 3,
            flag_1256: 4,
        };
        assert_eq!(sub_4ffa20_reset_branch(&mut state, 100, 0), None);
        assert_eq!(
            state,
            Sub4ffa20State {
                progress_1248: 400,
                flag_1252: 3,
                flag_1256: 4,
            }
        );
    }

    #[test]
    fn sub_534030_has_no_observable_effect() {
        sub_534030();
    }

    #[test]
    fn sub_510a50_reads_and_rewrites_dword_828fd0() {
        let mut global = 0x1234;
        let mut seen = 0;
        let result = sub_510A50(&mut global, |value| {
            seen = value;
            (7, 99)
        });
        assert_eq!(seen, 0x1234);
        assert_eq!(result, 7);
        assert_eq!(global, 99);
    }

    #[test]
    fn sub_53c8f0_orders_the_two_4e4f10_calls() {
        let mut log = Vec::new();
        sub_53C8F0(0x008A_F2D0, 0x008A_F090, 0x1111, 0x2222, |a, b| {
            log.push((a, b));
        });
        assert_eq!(log, [(0x008A_F2D0, 0x1111), (0x008A_F090, 0x2222)]);
    }

    #[test]
    fn sub_549d64_selects_node_by_low_byte_and_forwards_pointer() {
        let table = [0u32, 0, 0, 2];
        let nodes = [[9u32, 0xDEAD_BEEF], [4, 5], [0xAA, 0xCAFE]];
        let mut calls = Vec::new();
        assert!(sub_549D64(0x1234_AB03, 0xFF4, &table, &nodes, |a, b| {
            calls.push((a, b));
        }));
        assert_eq!(calls, [(0xCAFE, 0xFF4)]);
        let mut called = false;
        assert!(!sub_549D64(0x04, 0xFF4, &table, &nodes, |_, _| called = true));
        assert!(!called);
    }

    #[test]
    fn sub_517220_posts_init_then_alternating_tick_and_frame() {
        let log = Log::new();
        let first = sub_517220(
            || {
                log.push("5469b0");
                0x1234
            },
            3,
            || log.push("546a20"),
            || log.push("517400"),
        );
        assert_eq!(first, 0x1234);
        assert_eq!(
            log.take(),
            strings(&["5469b0", "546a20", "517400", "546a20", "517400", "546a20", "517400"])
        );
    }

    #[test]
    fn sub_5223c0_and_sub_525180_only_run_when_enabled() {
        let mut flag = 0;
        let mut called = false;
        assert_eq!(
            sub_5223C0(&mut flag, |_| {
                called = true;
                (1, 2)
            }),
            None
        );
        assert!(!called);
        let mut flag = 5;
        let mut arg = None;
        assert_eq!(
            sub_5223C0(&mut flag, |value| {
                arg = Some(value);
                (77, 88)
            }),
            Some(77)
        );
        assert_eq!(arg, Some(0));
        assert_eq!(flag, 88);

        let mut flag = 0;
        assert_eq!(sub_525180(&mut flag, 9, |_, _| (1, 2)), None);
        let mut flag = 6;
        let mut args = None;
        assert_eq!(
            sub_525180(&mut flag, 9, |a, b| {
                args = Some((a, b));
                (55, 66)
            }),
            Some(55)
        );
        assert_eq!(args, Some((0, 9)));
        assert_eq!(flag, 66);
    }

    #[test]
    fn sub_5115f0_orders_calls_and_writes_828fdc() {
        let log = Log::new();
        let mut global = 0;
        let result = sub_5115F0(
            0xABCD,
            &mut global,
            |name| log.push(name),
            || {
                log.push("last");
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(global, 0xABCD);
        assert_eq!(
            log.take(),
            strings(&["534020", "4f7340", "4f7340", "510a00", "last"])
        );
    }

    #[test]
    fn sub_5133a0_gate_matches_both_conditions() {
        assert_eq!(sub_5133A0(0, 0, || 5), Some(5));
        assert_eq!(sub_5133A0(0, 1, || 5), Some(5));
        assert_eq!(sub_5133A0(0, 2, || 5), None);
        assert_eq!(sub_5133A0(1, 0, || 5), None);
    }

    #[test]
    fn sub_53c340_and_sub_53ca20_forward_arguments() {
        let mut stored = Vec::new();
        let returned = sub_53C340(
            0x1234,
            0x5678,
            |a, b| stored.push((a, b)),
            |a, b, c, d| {
                assert_eq!((a, b, c, d), (28, 0, 0x5678, 0x0053_C490));
                0x99
            },
        );
        assert_eq!(returned, 0x99);
        assert_eq!(stored, [(0x008A_F1B0, 0x1234)]);

        let mut calls = Vec::new();
        let result = sub_53CA20(0x008A_F2D0, 0x008A_F090, 11, 22, 33, |a, b, c| {
            calls.push((a, b, c));
            44
        });
        assert_eq!(result, 44);
        assert_eq!(calls, [(0x008A_F2D0, 11, 22), (0x008A_F090, 11, 33)]);
    }

    #[test]
    fn sub_505f10_forwards_sub_4917c0_result_and_edx() {
        let mut resolved = None;
        let mut dispatched = None;
        let result = sub_505F10(
            0x42,
            |value| {
                resolved = Some(value);
                0x1234
            },
            0x55,
            |v1, v2| {
                dispatched = Some((v1, v2));
                0x88
            },
        );
        assert_eq!(resolved, Some(0x42));
        assert_eq!(dispatched, Some((0x1234, 0x55)));
        assert_eq!(result, 0x88);
    }

    #[test]
    fn sub_546be0_runs_shutdown_hooks_and_returns_exit_code() {
        let mut log = Vec::new();
        let code = sub_546BE0(0xDEAD_BEEF, 1, true, true, |name| log.push(name));
        assert_eq!(code, 0xDEAD_BEEF);
        assert_eq!(
            log,
            strings(&["5c3a28", "5c3a2c", "5c5fdc", "5c5f94", "ExitProcess"])
        );

        let mut log = Vec::new();
        let code = sub_546BE0(7, 0, false, false, |name| log.push(name));
        assert_eq!(code, 7);
        assert_eq!(
            log,
            strings(&[
                "5c3a28",
                "5c3a2c",
                "DoneExceptionHandler",
                "FiniRtns",
                "5c5f88",
                "ExitProcess"
            ])
        );

        let mut log = Vec::new();
        let _ = sub_546BE0(1, 1, false, false, |name| log.push(name));
        assert!(!log.contains(&"5c5f94"));
    }

    #[test]
    fn sub_545950_checks_bit_0x100_and_adds_three_terms() {
        let mut header = [0u8; 8];
        header[2..4].copy_from_slice(&0x0103u16.to_le_bytes());
        header[4..8].copy_from_slice(&40i32.to_le_bytes());
        let mut decoded = None;
        let result = sub_545950(&header, 2, |v2| {
            decoded = Some(v2);
            5
        });
        assert_eq!(result, 47);
        assert_eq!(decoded, Some(0x0103));

        let mut plain = [0u8; 8];
        plain[2..4].copy_from_slice(&0x0003u16.to_le_bytes());
        let mut called = false;
        assert_eq!(
            sub_545950(&plain, 2, |_| {
                called = true;
                5
            }),
            0
        );
        assert!(!called);
        assert_eq!(sub_545950(&[0u8; 4], 2, |_| 5), 0);
    }

    #[test]
    fn sub_546bb4_checks_low_byte_before_fini_rtns() {
        let mut log = Vec::new();
        sub_546BB4(0, |name| log.push(name));
        assert_eq!(log, strings(&["5c3a28", "FiniRtns", "546be0"]));
        let mut log = Vec::new();
        sub_546BB4(0x100, |name| log.push(name));
        assert_eq!(log, strings(&["5c3a28", "FiniRtns", "546be0"]));
        let mut log = Vec::new();
        sub_546BB4(1, |name| log.push(name));
        assert_eq!(log, strings(&["5c3a28", "546be0"]));
    }

    #[test]
    fn sub_5115c0_and_sub_511540_keep_decompiled_call_order() {
        let log = Log::new();
        let result = sub_5115C0(
            |name| log.push(name),
            || {
                log.push("last");
                0x33
            },
        );
        assert_eq!(result, 0x33);
        assert_eq!(
            log.take(),
            strings(&[
                "46cf00",
                "wcpp_unwind_leave_27",
                "522370",
                "539cc0",
                "528ce0",
                "4cd6b0",
                "542510",
                "511210",
                "last"
            ])
        );

        let mut log = Vec::new();
        assert_eq!(sub_511540(0x44, |name| log.push(name)), 0x44);
        assert_eq!(
            log,
            strings(&[
                "wcpp_unwind_leave_25",
                "4f7340",
                "522300",
                "4f7340",
                "539ca0",
                "4f7340",
                "4ce720",
                "4f7340",
                "528c20",
                "4f7340"
            ])
        );
    }

    #[test]
    fn sub_521030_and_sub_5211a0_set_globals_and_gate_on_mode() {
        let mut globals = [0, 0];
        let log = Log::new();
        let result = sub_521030(
            1,
            &mut globals,
            |name| log.push(name),
            || {
                log.push("last");
                0x66
            },
        );
        assert_eq!(result, Some(0x66));
        assert_eq!(globals, [1, 1]);
        assert_eq!(log.take(), strings(&["5239f0", "51cc50", "521830", "last"]));

        let mut globals = [0, 0];
        let log = Log::new();
        assert_eq!(
            sub_521030(2, &mut globals, |name| log.push(name), || 1),
            None
        );
        assert_eq!(globals, [0, 0]);
        assert!(log.take().is_empty());

        let mut globals = [0, 0];
        let log = Log::new();
        let mut this_arg = None;
        let result = sub_5211A0(
            0,
            1,
            0x7777,
            &mut globals,
            |name| log.push(name),
            |value| {
                log.push("last");
                this_arg = Some(value);
                0x88
            },
        );
        assert_eq!(result, Some(0x88));
        assert_eq!(this_arg, Some(0x7777));
        assert_eq!(globals, [1, 1]);
        assert_eq!(log.take(), strings(&["523b00", "51cc90", "last"]));

        let mut globals = [0, 0];
        assert_eq!(sub_5211A0(1, 0, 0, &mut globals, |_| {}, |_| 0), None);
        let mut globals = [0, 0];
        assert_eq!(sub_5211A0(0, 2, 0, &mut globals, |_| {}, |_| 0), None);
    }

    #[test]
    fn three_5418xx_wrappers_emit_their_level_and_return_a1() {
        let mut log = Vec::new();
        assert_eq!(sub_541840(0xABC, &mut log), 0xABC);
        assert_eq!(log, strings(&["5400a0(1,2)", "53fbd0(2)"]));
        let mut log = Vec::new();
        assert_eq!(sub_541880(0xDEF, &mut log), 0xDEF);
        assert_eq!(log, strings(&["5400a0(1,3)", "53fbd0(3)"]));
        let mut log = Vec::new();
        assert_eq!(sub_5418C0(0x123, &mut log), 0x123);
        assert_eq!(log, strings(&["5400a0(1,4)", "53fbd0(4)"]));
    }

    #[test]
    fn sub_511620_logs_a1_then_fixed_sequence() {
        let mut log = Vec::new();
        let result = sub_511620(0x55, &mut log, || 0x77);
        assert_eq!(result, 0x77);
        assert_eq!(
            log,
            strings(&[
                "5197d0(85)",
                "46c9b0",
                "4cd930",
                "4e6eb0",
                "5286b0",
                "4307c0",
            ])
        );
    }

    #[test]
    fn sub_50d6b0_orders_lighting_calls_and_returns_color_result() {
        let mut log = Vec::new();
        let result = sub_50D6B0(
            0xA0A9EF,
            1,
            |name| log.push(name),
            |a1| {
                assert_eq!(a1, 0xA0A9EF);
                119
            },
        );
        assert_eq!(result, 119);
        assert_eq!(
            log,
            strings(&["4f0240(true)", "4f0260(5ba2fc)", "4f0370(10529263)"])
        );

        let mut log = Vec::new();
        let _ = sub_50D6B0(1, 0, |name| log.push(name), |_| 0);
        assert!(log[0].starts_with("4f0240(false)"));
    }

    #[test]
    fn sub_517980_polls_until_zero_and_calls_54a790_per_nonzero() {
        let mut log = Vec::new();
        assert_eq!(sub_517980(7, &[3, 1, 0], |name| log.push(name)), 0);
        assert_eq!(
            log,
            strings(&["4ec880(0)", "484b80", "54a790(7)", "54a790(7)"])
        );
        let mut log = Vec::new();
        assert_eq!(sub_517980(0, &[0], |name| log.push(name)), 0);
        assert_eq!(log, strings(&["4ec880(0)"]));
    }

    #[test]
    fn sub_5057c0_clears_words_calls_492490_and_writes_word_118() {
        let mut words = [9u16, 9u16];
        let mut resolved = None;
        let mut dispatched = None;
        let mut target_word = 0x7777u16;
        let result = sub_5057C0(
            0x1234,
            &mut words,
            0x55,
            |value| {
                resolved = Some(value);
                77
            },
            |v1, v2| dispatched = Some((v1, v2)),
            &mut target_word,
            0x0102_0304,
        );
        assert_eq!(words, [0, 0]);
        assert_eq!(resolved, Some(0x1234));
        assert_eq!(dispatched, Some((77, 0x55)));
        assert_eq!(target_word, 2);
        assert_eq!(result, 0x0102_0304);
    }

    #[test]
    fn sub_513c50_builds_1425_word_buffer_with_callback_slot() {
        let mut buffer = [0xFFFF_FFFFu32; 1425];
        let mut seen = None;
        let result = sub_513C50(0xABCD, &mut buffer, 0x55, |buf, v2| {
            assert_eq!(buf[0], 1);
            assert_eq!(buf[1414], 0x0051_3BF0);
            assert_eq!(buf[1424], 0xABCD);
            assert_eq!(v2, 0x55);
            assert_eq!(buf[1423], 0);
            seen = Some(v2);
        });
        assert_eq!(result, 0);
        assert_eq!(seen, Some(0x55));
        assert!(buffer[..1424].iter().enumerate().all(|(i, w)| {
            if i == 0 {
                *w == 1
            } else if i == 1414 {
                *w == 0x0051_3BF0
            } else {
                *w == 0
            }
        }));
    }

    #[test]
    fn sub_522620_sets_byte_and_copies_240_from_248() {
        let mut record = [0u32; 64];
        record[1] = 0xAABB_CCDD;
        record[62] = 0xDEAD_BEEF;
        let address = record.as_ptr() as usize;
        let mut args = None;
        let returned = sub_522620(&mut record, 0x11, 0.25, 0x99, |rec, a2, v3, a3| {
            args = Some((rec[1], a2, v3, a3));
        });
        assert_eq!(returned, address);
        assert_eq!(record[1], 0xAABB_CC01);
        assert_eq!(record[60], 0xDEAD_BEEF);
        assert_eq!(args, Some((0xAABB_CC01, 0x11, 0x99, 0.25)));
    }

    #[test]
    fn sub_549d80_charges_used_and_remaining_with_carry() {
        let mut record = Sub549d80Record {
            id: 0x99,
            used: 10,
            limit: 100,
            remaining: 30,
        };
        let mut full = Vec::new();
        assert_eq!(sub_549D80(&mut record, 45, |id| full.push(id)), 15);
        assert_eq!(record.used, 40);
        assert_eq!(record.remaining, 0);
        assert!(full.is_empty());

        let mut record = Sub549d80Record {
            id: 0x99,
            used: 10,
            limit: 100,
            remaining: 100,
        };
        assert_eq!(sub_549D80(&mut record, 80, |id| full.push(id)), 0);
        assert_eq!(record.used, 90);
        assert_eq!(record.remaining, 20);
        assert!(full.is_empty());

        assert_eq!(sub_549D80(&mut record, 20, |id| full.push(id)), 0);
        assert_eq!(record.used, 110);
        assert_eq!(record.remaining, 0);
        assert_eq!(full, [0x99]);
    }

    #[test]
    fn sub_52f7b0_gates_on_flag_and_truncates_double_difference() {
        let mut data = [1u8, 2, 3];
        let mut called = false;
        assert!(!sub_52F7B0(
            &mut data,
            10,
            0x55,
            1,
            || {
                called = true;
                2.75
            },
            |_, _, _| {}
        ));
        assert!(!called);

        let mut args = None;
        assert!(sub_52F7B0(
            &mut data,
            10,
            0x55,
            0,
            || 2.75,
            |buf, value, a3| {
                buf[0] = 9;
                args = Some((value, a3));
            }
        ));
        assert_eq!(data[0], 9);
        assert_eq!(args, Some((7, 0x55)));

        let mut args = None;
        assert!(sub_52F7B0(
            &mut data,
            -3,
            0x56,
            0,
            || 0.5,
            |_, value, a3| args = Some((value, a3))
        ));
        assert_eq!(args, Some((-3, 0x56)));
    }
}
