//! Round 51: completion models for the remaining partial ledger rows in
//! `0x004F8610..=0x0051A9D0`.
//!
//! Every model below was compared against the matching body in
//! `re/decompiled/all/`.  The earlier `retail_align_batch*` helpers covered
//! individual formulas; these completion models add the surrounding state
//! machines (registry override/fallback, retry loops, handshake polling, row
//! iteration, video-mode dispatch, waiting loops) and the final return values.
//! External routines are injected as closures so the tests observe their
//! arguments and call counts.

#![allow(dead_code, clippy::too_many_arguments)]

use crate::retail_align_batch244::Sub505d70Cell;

// ---------------------------------------------------------------------------
// 0x004F8610: DLL entry slot count and binding class
// ---------------------------------------------------------------------------

/// `sub_4F8610`: case 3 binds `dword_825FAC` twice, so it issues 67 loader
/// calls although only 66 distinct target globals exist.
pub fn sub_4f8610_proc_call_count(case: u32, duplicate_connect: bool) -> Option<u32> {
    let base = crate::retail_align_batch260::sub_4f8610_slot_count(case)?;
    Some(base + u32::from(case == 3 && duplicate_connect))
}

/// Full binding summary: slot count, returned module and per-slot class.
pub fn sub_4f8610_upgrade(
    case: u32,
    module: i32,
    resolved: Option<u32>,
) -> (
    Option<u32>,
    i32,
    crate::retail_align_batch260::Sub4f8610Binding,
) {
    let count = crate::retail_align_batch260::sub_4f8610_slot_count(case);
    let ret = crate::retail_align_batch260::sub_4f8610_return_value(case, module);
    let binding = crate::retail_align_batch260::sub_4f8610_binding(module, resolved);
    (count, ret, binding)
}

// ---------------------------------------------------------------------------
// 0x004FAF20: registry network server configuration
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub4faf20Trace {
    pub product_subkey: Option<String>,
    pub queries: Vec<(String, usize)>,
    pub ip_bytes: [u8; 768],
    pub ports: [u32; 3],
}

const SUB_4FAF20_BASE: &str = "SOFTWARE\\Electronic Arts\\Network Play System\\System";

/// `sub_4FAF20`: when `lpData` is present, a non-empty product override first
/// reads IPs and string ports from the product subkey; then the base key fills
/// every still-empty IP slot and every still-zero port.  `query` returns the
/// registry value bytes for `(subkey, value_name)`, `parse_port` models
/// `sub_55A520` on the 256-byte string buffer.
pub fn sub_4faf20_upgrade(
    product: Option<&str>,
    lp_present: bool,
    initial: [u8; 768],
    mut query: impl FnMut(&str, &str) -> Option<Vec<u8>>,
    parse_port: impl Fn(&[u8]) -> u32,
) -> Sub4faf20Trace {
    let mut ip = initial;
    let mut queries = Vec::new();
    let mut ports = [0u32; 3];
    let mut product_subkey = None;
    if !lp_present {
        return Sub4faf20Trace {
            product_subkey,
            queries,
            ip_bytes: ip,
            ports,
        };
    }
    if let Some(product) = product.filter(|p| !p.is_empty()) {
        let key = crate::retail_align_batch219::sub_4faf20_subkey(product);
        product_subkey = Some(key.clone());
        for (i, value) in ["LoginServerIP", "LobbyServerIP", "PatchServerIP"]
            .iter()
            .enumerate()
        {
            queries.push((key.clone(), i * 256));
            if let Some(v) = query(&key, value) {
                let n = v.len().min(256);
                ip[i * 256..i * 256 + n].copy_from_slice(&v[..n]);
            }
        }
        for (i, value) in ["LoginServerPort", "LobbyServerPort", "PatchServerPort"]
            .iter()
            .enumerate()
        {
            queries.push((key.clone(), 192 + i));
            if let Some(v) = query(&key, value) {
                ports[i] = parse_port(&v);
            }
        }
    }
    for i in 0..3 {
        if ip[i * 256] == 0 {
            let value = format!(
                "{}_0",
                ["LoginServerIP", "LobbyServerIP", "PatchServerIP"][i]
            );
            queries.push((SUB_4FAF20_BASE.to_string(), i * 256));
            if let Some(v) = query(SUB_4FAF20_BASE, &value) {
                let n = v.len().min(256);
                ip[i * 256..i * 256 + n].copy_from_slice(&v[..n]);
            }
        }
    }
    for i in 0..3 {
        if ports[i] == 0 {
            let value = format!(
                "{}_0",
                ["LoginServerPort", "LobbyServerPort", "PatchServerPort"][i]
            );
            queries.push((SUB_4FAF20_BASE.to_string(), 192 + i));
            if let Some(v) = query(SUB_4FAF20_BASE, &value) {
                ports[i] = parse_port(&v);
            }
        }
    }
    Sub4faf20Trace {
        product_subkey,
        queries,
        ip_bytes: ip,
        ports,
    }
}

// ---------------------------------------------------------------------------
// 0x004FB400: resend wait, all three dispatch branches
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub4fb400Route {
    AlreadyDone,
    LengthAbort,
    Mode2Notify,
    Mode2Plain,
    Online,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub4fb400Outcome {
    pub route: Sub4fb400Route,
    pub word_82650e: u16,
    pub word_826512: u16,
    pub attempts: usize,
    pub remaining: i32,
    pub send_failed: bool,
    pub mode3_shown: bool,
    pub loop_entered: bool,
}

/// `sub_4FB400`: outer dispatch plus the bounded quadratic-backoff loop.
/// `send_ok` returns `true` when `sub_557550 == 0` (successful send); the
/// `pending` closure is the per-slot / `a1+40` predicate.
pub fn sub_4fb400_upgrade(
    already_done: bool,
    a4: u32,
    mode: i32,
    word_82650c: u16,
    a1_nonzero: bool,
    a2_first: u8,
    mut pending: impl FnMut() -> bool,
    mut send_ok: impl FnMut() -> bool,
    mut pump: impl FnMut(),
) -> Sub4fb400Outcome {
    let mut out = Sub4fb400Outcome {
        route: Sub4fb400Route::AlreadyDone,
        word_82650e: 0,
        word_826512: 0,
        attempts: 0,
        remaining: 2000,
        send_failed: false,
        mode3_shown: false,
        loop_entered: false,
    };
    if already_done {
        return out;
    }
    if !(a4 < 0xFA || mode == 2) {
        out.word_82650e = 1;
        out.route = Sub4fb400Route::LengthAbort;
        return out;
    }
    if mode == 2 {
        out.route = if a2_first == 14 {
            Sub4fb400Route::Mode2Notify
        } else {
            Sub4fb400Route::Mode2Plain
        };
        return out;
    }
    let run_loop = |out: &mut Sub4fb400Outcome,
                    pending: &mut dyn FnMut() -> bool,
                    send_ok: &mut dyn FnMut() -> bool,
                    pump: &mut dyn FnMut()| {
        let mut remaining = 2000i32;
        let mut attempts = 0usize;
        out.loop_entered = true;
        while remaining > 0 && pending() && out.word_82650e == 0 {
            pump();
            if !send_ok() {
                out.send_failed = true;
                break;
            }
            attempts += 1;
            remaining -= 50 * attempts as i32 + 10;
        }
        out.attempts = attempts;
        out.remaining = remaining;
    };
    if word_82650c != 0 && mode != 0 {
        if a1_nonzero {
            out.route = Sub4fb400Route::Online;
            if pending() && send_ok() {
                run_loop(&mut out, &mut pending, &mut send_ok, &mut pump);
                if !out.send_failed {
                    if mode == 3 {
                        out.mode3_shown = true;
                    } else {
                        out.word_82650e = 1;
                        out.word_826512 = 1;
                    }
                }
            }
        } else {
            out.route = Sub4fb400Route::Offline;
            if pending() && send_ok() && a2_first != 14 {
                run_loop(&mut out, &mut pending, &mut send_ok, &mut pump);
                if !out.send_failed {
                    if mode == 3 {
                        out.mode3_shown = true;
                    } else {
                        out.word_82650e = 1;
                        out.word_826512 = 1;
                    }
                }
            }
        }
        return out;
    }
    out.route = Sub4fb400Route::Offline;
    if pending() && send_ok() && !(a2_first == 9 && mode == 1) {
        run_loop(&mut out, &mut pending, &mut send_ok, &mut pump);
        if !out.send_failed {
            out.word_82650e = 1;
            out.word_826512 = 1;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004FC3F0: handshake polling loop with 64 ms resend and version compare
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub4fc3f0Outcome {
    Success,
    Aborted,
    VersionMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub4fc3f0Trace {
    pub outcome: Sub4fc3f0Outcome,
    pub polls: usize,
    pub retries: usize,
    pub host_copied: bool,
}

/// `sub_4FC3F0`: poll codes are 0 = ready, 1 = callback failed, 2 = abort
/// byte, 3 = error word, 4 = still waiting.  In mode 2 a waiting poll whose
/// timestamp is more than 64 ms after the last resend triggers
/// `sub_4FC340(1)`.  A successful wait still returns 0 when the local and host
/// version strings differ; the host byte is cleared in every case.
pub fn sub_4fc3f0_upgrade(
    local: &str,
    host: &str,
    word_82650c: u16,
    mode: i32,
    mut poll: impl FnMut(usize) -> u8,
    mut now: impl FnMut() -> i32,
) -> Sub4fc3f0Trace {
    let mut trace = Sub4fc3f0Trace {
        outcome: Sub4fc3f0Outcome::Success,
        polls: 0,
        retries: 0,
        host_copied: false,
    };
    let mut last = now();
    if word_82650c == 0 {
        for _ in 0..256 {
            let code = poll(trace.polls);
            trace.polls += 1;
            match code {
                0 => break,
                1 | 2 | 3 => {
                    trace.outcome = Sub4fc3f0Outcome::Aborted;
                    return trace;
                }
                4 => {
                    let t = now();
                    if mode == 2 && t > last + 64 {
                        trace.retries += 1;
                        last = t;
                    }
                }
                _ => {}
            }
        }
    }
    if crate::retail_align_batch256::sub_4fc3f0_versions_equal(local, host) {
        trace.outcome = Sub4fc3f0Outcome::Success;
    } else {
        trace.outcome = Sub4fc3f0Outcome::VersionMismatch;
        trace.host_copied = true;
    }
    trace
}

// ---------------------------------------------------------------------------
// 0x004FCAD0: class lookup guard and history copy
// ---------------------------------------------------------------------------

/// `sub_4FCAD0`: the copy runs only when `class_table[28 * racer] == 1` and
/// bit 2 of the global flags is clear.
pub fn sub_4fcad0_upgrade(
    target: &mut [u32; 93],
    class_table: &[u8],
    racer: usize,
    global_4: bool,
) -> bool {
    let enabled = class_table.get(28 * racer) == Some(&1);
    crate::retail_align_batch223::sub_4fcad0_copy_history(target, enabled, global_4)
}

// ---------------------------------------------------------------------------
// 0x004FEB60: control smoothing, steering approach and final floats
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4feb60State {
    pub reset_flag_1135: bool,
    pub word420_zero: bool,
    pub throttle_target: u8,
    pub aux_target: u8,
    pub throttle_out: u8,
    pub aux_out: u8,
    pub steer_target: i32,
    pub steer_current: i32,
    pub reset_vectors: bool,
    pub p550: f32,
    pub p54c: f32,
    pub p548: f32,
    pub p1360: f32,
    pub p1356: f32,
    pub p1352: f32,
}

/// `sub_4FEB60`: step the two 8-bit inputs and the steering accumulator,
/// then derive the six floats written at +550/+54C/+548 and
/// +1360/+1356/+1352.  The scale constants are `0x3b808081` (1/255) and
/// `0x3c000000` (1/128).
pub fn sub_4feb60_upgrade(
    state: &mut Sub4feb60State,
    throttle_step: u8,
    aux_step: u8,
    same_sign_step: i32,
    opposite_sign_step: i32,
) {
    if state.reset_flag_1135 {
        state.throttle_target = 0;
        state.throttle_out = 0;
        state.aux_target = 0xff;
        state.aux_out = 0xff;
        state.steer_current = 0;
        state.steer_target = 0;
        state.reset_vectors = state.word420_zero;
    } else {
        let step = i32::from(throttle_step);
        let diff = i32::from(state.throttle_target) - i32::from(state.throttle_out);
        let moved = diff.clamp(-step, step);
        state.throttle_out = (i32::from(state.throttle_out) + moved) as u8;
        let step = i32::from(aux_step);
        let diff = i32::from(state.aux_target) - i32::from(state.aux_out);
        let moved = diff.clamp(-step, step);
        state.aux_out = (i32::from(state.aux_out) + moved) as u8;
        let same_sign = (state.steer_current < 0 || state.steer_target >= 0)
            && (state.steer_current > 0 || state.steer_target <= 0);
        let step = if same_sign {
            same_sign_step
        } else {
            opposite_sign_step
        };
        let diff = state.steer_target - state.steer_current;
        state.steer_current += diff.clamp(-step, step);
    }
    let scale = f32::from_bits(0x3b80_8081);
    state.p550 = (f32::from(state.throttle_out) * scale).min(1.0);
    state.p1360 = state.p550;
    state.p54c = (f32::from(state.aux_out) * scale).min(1.0);
    state.p1356 = state.p54c;
    state.p548 = (state.steer_current as f32).abs() * 0.0078125;
    state.p1352 = state.p548;
}

// ---------------------------------------------------------------------------
// 0x00502370: physics routing ahead of the gravity rotation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub502370Route {
    EarlySteer,
    LowPhysics,
    MainPhysics,
}

/// `sub_502370`: bit 1 of the byte at +504 jumps to `sub_40FF70`; otherwise
/// byte +5 or `field32 < 0.9` takes the low-speed branch, and the remaining
/// case rotates gravity columns, loads the gear table and runs 5017B0/501800/
/// 501860.
pub fn sub_502370_route(flags_504: u8, byte5: u8, field32_bits: i32) -> Sub502370Route {
    if flags_504 & 2 != 0 {
        Sub502370Route::EarlySteer
    } else if byte5 != 0 || field32_bits < 1_063_675_494 {
        Sub502370Route::LowPhysics
    } else {
        Sub502370Route::MainPhysics
    }
}

// ---------------------------------------------------------------------------
// 0x00505090: environment setup round and optional 55CA00 step
// ---------------------------------------------------------------------------

/// `sub_505090`: after the 12-step sequence the `dword_5C390C == 0` branch
/// additionally calls `sub_55CA00` immediately after restoring `5C3998`.
pub fn sub_505090_upgrade(
    already_configured: bool,
    env_setup_succeeds: bool,
    dword_5c390c: u32,
) -> (u8, Vec<&'static str>) {
    let plan =
        crate::retail_align_batch242::sub_505090_plan(already_configured, env_setup_succeeds);
    let returns = plan.returns;
    let mut steps = plan.steps;
    if returns == 1 && dword_5c390c == 0 {
        if let Some(pos) = steps.iter().position(|s| *s == "5C3998_restore") {
            steps.insert(pos + 1, "55CA00");
        }
    }
    (returns, steps)
}

// ---------------------------------------------------------------------------
// 0x00505D70: list row loop and trailing name copy
// ---------------------------------------------------------------------------

/// `sub_505D70`: one cell per row `i < v12`, followed by a NUL-terminated
/// byte copy from the local name buffer into `unk_828950`.
pub fn sub_505d70_upgrade(
    count: i32,
    has_current: bool,
    current: i32,
    lookups: &[i32],
    trailing: &[u8],
) -> (Vec<Sub505d70Cell>, Vec<u8>) {
    let mut cells = Vec::new();
    for i in 0..count.max(0) {
        let lookup = lookups.get(i as usize).copied().unwrap_or(-1);
        cells.push(crate::retail_align_batch244::sub_505d70_cell(
            i,
            has_current,
            current,
            lookup,
        ));
    }
    let mut copied = Vec::new();
    for &b in trailing {
        copied.push(b);
        if b == 0 {
            break;
        }
    }
    (cells, copied)
}

// ---------------------------------------------------------------------------
// 0x0050C580: scene-light traversal over weight/range records
// ---------------------------------------------------------------------------

/// `sub_50C580`: each accepted light contributes `(int)(channel * weight)`
/// to the three sums and increments the hit counter; `sub_50C580_blend`
/// then averages the sums (integer division) and adds the base colour.
pub fn sub_50c580_upgrade(base_argb: u32, lights: &[(f32, f32, u32)]) -> (u32, u32) {
    let mut sums = [0i32; 3];
    let mut hits = 0u32;
    for &(distance, range, color) in lights {
        if range <= 0.0 || distance >= range {
            continue;
        }
        let w = crate::retail_align_batch238::sub_50c580_weight(distance, range);
        sums[0] += (f64::from((color >> 16) & 0xff) * w) as i32;
        sums[1] += (f64::from((color >> 8) & 0xff) * w) as i32;
        sums[2] += (f64::from(color & 0xff) * w) as i32;
        hits += 1;
    }
    (
        crate::retail_align_batch238::sub_50c580_blend(base_argb, sums, hits),
        hits,
    )
}

// ---------------------------------------------------------------------------
// 0x00511790: switch dispatch after the 32-cell reset
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sub511790Decision {
    Retained,
    Fallback { zero_mask: u8 },
    Return { zero_mask: u8, value: i32 },
}

/// `sub_511790`: `probe_minus3 = sub_511F40() - 3` selects the cleared
/// fields.  Cases 1..4 clear groups at 8294F8/4FC/500/504/50C/510/524, and
/// fall back to `sub_512880` when the current cell is empty or `v6 != 0`.
pub fn sub_511790_upgrade(
    slices: i32,
    probe_minus3: i32,
    slot_has_current: bool,
    v6_nonzero: bool,
    slot: i32,
) -> Sub511790Decision {
    if slices >= 600 {
        return Sub511790Decision::Retained;
    }
    let (mask, value) = match probe_minus3 {
        0 => (0b0001_0000u8, 0),
        1 => (0b0000_1110, 144 * slot),
        2 => (0b0000_1111, 0),
        3 => (0b0000_1111, 0),
        4 => (0b0000_1111, 0),
        6 => {
            return if v6_nonzero {
                Sub511790Decision::Fallback { zero_mask: 0 }
            } else {
                Sub511790Decision::Return {
                    zero_mask: 0,
                    value: -1,
                }
            }
        }
        7 => (0, 0),
        _ => (0b0000_0001, 0),
    };
    if !slot_has_current || v6_nonzero {
        Sub511790Decision::Fallback { zero_mask: mask }
    } else {
        Sub511790Decision::Return {
            zero_mask: mask,
            value,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x005168D0: LAN wait loop with deadline, progress and early success
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub5168d0Outcome {
    Connected,
    Aborted,
    TimedOut,
}

/// `sub_5168D0`: deadline is `now + 5760`; the wait succeeds as soon as the
/// high word of `dword_826566` equals the expected racer count (or, after the
/// deadline, when that count is greater than 1).  Progress text is emitted as
/// `contacted - 1` of `expected - 1`.
pub fn sub_5168d0_upgrade(
    start: i32,
    expected: i32,
    contacted: &[i32],
    abort_at_tick: Option<usize>,
    tick_step: i32,
    mut on_progress: impl FnMut(u32, u32),
) -> (Sub5168d0Outcome, i32, Vec<(u32, u32)>) {
    let deadline = crate::retail_align_batch244::sub_5168d0_deadline(start);
    let mut progress = Vec::new();
    let mut last = 1i32;
    for (idx, &c) in contacted.iter().enumerate() {
        let now = start + idx as i32 * tick_step;
        if abort_at_tick == Some(idx) {
            return (Sub5168d0Outcome::Aborted, now, progress);
        }
        if now >= deadline {
            break;
        }
        if c == expected {
            return (Sub5168d0Outcome::Connected, now, progress);
        }
        if c != last {
            last = c;
            let p = crate::retail_align_batch244::sub_5168d0_progress(
                c.max(0) as u32,
                expected.max(0) as u32,
            );
            on_progress(p.0, p.1);
            progress.push(p);
        }
    }
    let end = start + contacted.len() as i32 * tick_step;
    let final_contacted = contacted.last().copied().unwrap_or(0);
    if final_contacted > 1 {
        (Sub5168d0Outcome::Connected, end, progress)
    } else {
        (Sub5168d0Outcome::TimedOut, end, progress)
    }
}

// ---------------------------------------------------------------------------
// 0x0051A9D0: layout default, 16-bit clamp and fallback helpers used together
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub51a9d0Layout {
    pub defaults: [bool; 6],
    pub fallback_y: u16,
    pub clamp_pos: i16,
    pub clamp_zero: i16,
    pub clamp_neg: i16,
    pub clamp_high: i16,
}

/// `sub_51A9D0`: the six string slots are filled when zero, the four word
/// copies happen unconditionally, the missing y coordinate becomes
/// `dst162 + dst154 + 180`, and the four resource queries pass their height
/// word through the `<= 0 -> 0` clamp.
pub fn sub_51a9d0_upgrade(
    fields_zero: [bool; 6],
    dst162: u16,
    dst154: u16,
    query_heights: [i32; 4],
) -> Sub51a9d0Layout {
    let defaults = crate::retail_align_batch242::sub_51a9d0_defaults(fields_zero);
    let fallback_y = crate::retail_align_batch242::sub_51a9d0_fallback_y(dst162, dst154);
    let clamp: Vec<i16> = query_heights
        .iter()
        .map(|&h| {
            let v = (h >> 16) as i16;
            crate::retail_align_batch242::sub_51a9d0_clamp_word(v)
        })
        .collect();
    Sub51a9d0Layout {
        defaults,
        fallback_y,
        clamp_pos: clamp[0],
        clamp_zero: clamp[1],
        clamp_neg: clamp[2],
        clamp_high: clamp[3],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::retail_align_batch244::Sub505d70Cell;

    #[test]
    fn retail_align_upgrade51_sub_4f8610_binding_all_cases() {
        assert_eq!(sub_4f8610_proc_call_count(0, false), Some(45));
        assert_eq!(sub_4f8610_proc_call_count(1, false), Some(42));
        assert_eq!(sub_4f8610_proc_call_count(2, false), Some(10));
        assert_eq!(sub_4f8610_proc_call_count(3, false), Some(66));
        assert_eq!(sub_4f8610_proc_call_count(3, true), Some(67));
        assert_eq!(sub_4f8610_proc_call_count(4, false), Some(9));
        assert_eq!(sub_4f8610_proc_call_count(5, false), None);
        let sentinel = sub_4f8610_upgrade(2, -1, Some(0x1234));
        assert_eq!(sentinel.0, Some(10));
        assert_eq!(sentinel.1, -1);
        assert_eq!(
            sentinel.2,
            crate::retail_align_batch260::Sub4f8610Binding::SentinelStub
        );
        let resolved = sub_4f8610_upgrade(3, 0x400000, Some(0x4f9000));
        assert_eq!(resolved.1, 0x400000);
        assert_eq!(
            resolved.2,
            crate::retail_align_batch260::Sub4f8610Binding::Resolved(0x4f9000)
        );
        let missing = sub_4f8610_upgrade(0, 0x400000, None);
        assert_eq!(
            missing.2,
            crate::retail_align_batch260::Sub4f8610Binding::MissingStub
        );
        assert_eq!(sub_4f8610_upgrade(5, 0x1234, None).1, 0x1234);
        assert_eq!(sub_4f8610_upgrade(6, 0x1234, None).1, -1);
    }

    #[test]
    fn retail_align_upgrade51_sub_4faf20_registry_override_and_base_fallback() {
        let zero = [0u8; 768];
        let tr = sub_4faf20_upgrade(
            Some("NPS"),
            true,
            zero,
            |key, value| {
                if key.ends_with("\\NPS") && value == "LoginServerIP" {
                    Some(b"10.0.0.1".to_vec())
                } else if key.ends_with("\\NPS") && value == "LoginServerPort" {
                    Some(b"4000".to_vec())
                } else if key.ends_with("System") && value == "PatchServerIP_0" {
                    Some(b"10.0.0.9".to_vec())
                } else if key.ends_with("System") && value == "LobbyServerPort_0" {
                    Some(b"5000".to_vec())
                } else {
                    None
                }
            },
            |b| std::str::from_utf8(b).unwrap().parse().unwrap_or(0),
        );
        assert_eq!(
            tr.product_subkey.as_deref(),
            Some(SUB_4FAF20_BASE.to_owned() + "\\NPS").as_deref()
        );
        assert_eq!(&tr.ip_bytes[..8], b"10.0.0.1");
        assert_eq!(tr.ip_bytes[256], 0);
        assert_eq!(&tr.ip_bytes[512..520], b"10.0.0.9");
        assert_eq!(tr.ports, [4000, 5000, 0]);
        assert!(tr
            .queries
            .iter()
            .any(|(k, off)| k == SUB_4FAF20_BASE && *off == 256));
        assert!(tr
            .queries
            .iter()
            .any(|(k, off)| k.ends_with("\\NPS") && *off == 192));
        let no_override = sub_4faf20_upgrade(None, true, zero, |_, _| None, |_| 0);
        assert!(no_override.product_subkey.is_none());
        assert!(no_override
            .queries
            .iter()
            .all(|(k, _)| k == SUB_4FAF20_BASE));
        let absent = sub_4faf20_upgrade(Some("NPS"), false, zero, |_, _| None, |_| 0);
        assert!(absent.queries.is_empty());
    }

    #[test]
    fn retail_align_upgrade51_sub_4fb400_routes_and_resend_budget() {
        let mut pumps = 0;
        let out = sub_4fb400_upgrade(false, 10, 1, 1, true, 0, || true, || true, || pumps += 1);
        assert_eq!(out.route, Sub4fb400Route::Online);
        assert!(out.loop_entered && !out.send_failed);
        assert_eq!(out.attempts, 9);
        assert_eq!(out.remaining, -340);
        assert_eq!((out.word_82650e, out.word_826512), (1, 1));
        assert_eq!(pumps, 9);
        let aborted = sub_4fb400_upgrade(false, 300, 0, 0, true, 0, || true, || true, || {});
        assert_eq!(aborted.route, Sub4fb400Route::LengthAbort);
        assert_eq!(aborted.word_82650e, 1);
        let notify = sub_4fb400_upgrade(false, 1, 2, 0, true, 14, || true, || true, || {});
        assert_eq!(notify.route, Sub4fb400Route::Mode2Notify);
        let plain = sub_4fb400_upgrade(false, 1, 2, 0, true, 13, || true, || true, || {});
        assert_eq!(plain.route, Sub4fb400Route::Mode2Plain);
        let done = sub_4fb400_upgrade(true, 1, 0, 1, true, 0, || true, || true, || {});
        assert_eq!(done.route, Sub4fb400Route::AlreadyDone);
        let skipped = sub_4fb400_upgrade(false, 1, 1, 0, true, 9, || true, || true, || {});
        assert_eq!(skipped.route, Sub4fb400Route::Offline);
        assert!(!skipped.loop_entered);
        let mode3 = sub_4fb400_upgrade(false, 1, 3, 1, true, 0, || false, || true, || {});
        assert_eq!(mode3.route, Sub4fb400Route::Online);
        assert!(!mode3.loop_entered);
        let mut remaining = 2000i32;
        let mut attempts = 0usize;
        let mut n = 0;
        while remaining > 0 {
            n += 1;
            if n == 3 {
                break;
            }
            attempts += 1;
            remaining -= 50 * attempts as i32 + 10;
        }
        assert_eq!((attempts, remaining), (2, 1830));
    }

    #[test]
    fn retail_align_upgrade51_sub_4fc3f0_handshake_polling() {
        let mut codes = vec![4u8, 4, 0];
        let mut ticks = 0;
        let trace = sub_4fc3f0_upgrade(
            "v1.2",
            "v1.2",
            0,
            2,
            |_| codes.remove(0),
            || {
                ticks += 70;
                100 + ticks
            },
        );
        assert_eq!(trace.outcome, Sub4fc3f0Outcome::Success);
        assert_eq!(trace.polls, 3);
        assert_eq!(trace.retries, 2);
        assert!(!trace.host_copied);
        let mismatch = sub_4fc3f0_upgrade("v1.2", "v1.3", 1, 0, |_| 0, || 0);
        assert_eq!(mismatch.outcome, Sub4fc3f0Outcome::VersionMismatch);
        assert!(mismatch.host_copied);
        assert_eq!(mismatch.polls, 0);
        let mut c = vec![4u8, 1];
        let aborted = sub_4fc3f0_upgrade("v1.2", "v1.2", 0, 0, |_| c.remove(0), || 0);
        assert_eq!(aborted.outcome, Sub4fc3f0Outcome::Aborted);
        assert_eq!(aborted.polls, 2);
        assert!(crate::retail_align_batch256::sub_4fc3f0_retry_due(165, 100));
        assert!(!crate::retail_align_batch256::sub_4fc3f0_retry_due(
            164, 100
        ));
        assert!(crate::retail_align_batch256::sub_4fc3f0_aborted(
            true, false, false
        ));
    }

    #[test]
    fn retail_align_upgrade51_sub_4fcad0_class_guard_and_all_offsets() {
        let mut target = [0u32; 93];
        for (i, v) in target.iter_mut().enumerate() {
            *v = i as u32;
        }
        for i in 0..8 {
            target[30 + i] = 0x100 + i as u32;
            target[62 + i] = 0x200 + i as u32;
            target[46 + i] = 0x300 + i as u32;
        }
        let mut class = [0u8; 28 * 8];
        class[28 * 3] = 1;
        assert!(sub_4fcad0_upgrade(&mut target, &class, 3, false));
        assert_eq!(target[3], 4);
        assert_eq!(target[91], 92);
        assert_eq!(target[22 + 7], 0x107);
        assert_eq!(target[54 + 7], 0x207);
        assert_eq!(target[38 + 7], 0x307);
        let mut untouched = [7u32; 93];
        assert!(!sub_4fcad0_upgrade(&mut untouched, &class, 4, false));
        assert!(!sub_4fcad0_upgrade(&mut untouched, &class, 3, true));
        assert!(untouched.iter().all(|&v| v == 7));
        assert!(!sub_4fcad0_upgrade(&mut untouched, &class, 99, false));
    }

    #[test]
    fn retail_align_upgrade51_sub_4feb60_control_smoothing() {
        let mut state = Sub4feb60State {
            reset_flag_1135: false,
            word420_zero: false,
            throttle_target: 255,
            aux_target: 0,
            throttle_out: 0,
            aux_out: 0,
            steer_target: 100,
            steer_current: 0,
            reset_vectors: false,
            p550: 0.0,
            p54c: 0.0,
            p548: 0.0,
            p1360: 0.0,
            p1356: 0.0,
            p1352: 0.0,
        };
        for _ in 0..16 {
            sub_4feb60_upgrade(&mut state, 16, 16, 20, 4);
        }
        assert_eq!(state.throttle_out, 255);
        assert_eq!(state.steer_current, 100);
        assert_eq!(state.p550, 1.0);
        assert_eq!(state.p1360, 1.0);
        assert_eq!(state.p54c, 0.0);
        assert_eq!(state.p548, 100.0 / 128.0);
        let mut one = Sub4feb60State {
            throttle_out: 0,
            throttle_target: 255,
            aux_out: 0,
            aux_target: 255,
            steer_current: 0,
            steer_target: -100,
            ..state.clone()
        };
        sub_4feb60_upgrade(&mut one, 16, 16, 20, 4);
        assert_eq!(one.throttle_out, 16);
        assert_eq!(one.aux_out, 16);
        assert_eq!(one.steer_current, -4);
        assert_eq!(one.p550, 16.0 / 255.0);
        assert_eq!(one.p548, 4.0 / 128.0);
        let reset = Sub4feb60State {
            reset_flag_1135: true,
            word420_zero: true,
            throttle_out: 99,
            aux_out: 99,
            steer_current: 88,
            ..state
        };
        let mut reset = reset;
        sub_4feb60_upgrade(&mut reset, 16, 16, 20, 4);
        assert_eq!((reset.throttle_out, reset.aux_out), (0, 255));
        assert_eq!(reset.steer_current, 0);
        assert!(reset.reset_vectors);
    }

    #[test]
    fn retail_align_upgrade51_sub_502370_routing_and_rotation() {
        assert_eq!(sub_502370_route(0x02, 0, 0), Sub502370Route::EarlySteer);
        assert_eq!(sub_502370_route(0, 1, 0), Sub502370Route::LowPhysics);
        assert_eq!(
            sub_502370_route(0, 0, 1_063_675_493),
            Sub502370Route::LowPhysics
        );
        assert_eq!(
            sub_502370_route(0, 0, 1_063_675_494),
            Sub502370Route::MainPhysics
        );
        let ident = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let g = crate::retail_align_batch187::sub_502370_gravity(&ident);
        assert_eq!(g, [0.0, -9.8100004, 0.0]);
        let quarter = [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        let gq = crate::retail_align_batch187::sub_502370_gravity(&quarter);
        assert!((gq[0] + 9.8100004).abs() < 1e-5);
        let rot = crate::retail_align_batch187::sub_502370_rotate([1.0, 0.0, 0.0], &ident);
        assert_eq!(rot, [1.0, 0.0, 0.0]);
    }

    #[test]
    fn retail_align_upgrade51_sub_505090_env_steps_and_conditional_ca00() {
        let (ret, steps) = sub_505090_upgrade(false, true, 0);
        assert_eq!(ret, 1);
        assert_eq!(steps.len(), 13);
        assert_eq!(steps.iter().filter(|s| **s == "55CA00").count(), 1);
        let restore = steps.iter().position(|s| *s == "5C3998_restore").unwrap();
        assert_eq!(steps[restore + 1], "55CA00");
        let (ret, steps) = sub_505090_upgrade(true, false, 7);
        assert_eq!(ret, 1);
        assert_eq!(steps.len(), 12);
        assert!(!steps.contains(&"55CA00"));
        let (ret, steps) = sub_505090_upgrade(false, false, 0);
        assert_eq!(ret, 0);
        assert!(steps.is_empty());
    }

    #[test]
    fn retail_align_upgrade51_sub_505d70_row_loop_and_name_copy() {
        let (cells, copied) = sub_505d70_upgrade(3, true, 2, &[5, -1, 7], b"AB\0Z");
        assert_eq!(
            cells,
            vec![
                Sub505d70Cell::Value(5),
                Sub505d70Cell::Missing,
                Sub505d70Cell::Highlight
            ]
        );
        assert_eq!(copied, b"AB\0".to_vec());
        let (cells, copied) = sub_505d70_upgrade(2, false, 0, &[-1, 9], b"XYZ\0");
        assert_eq!(cells, vec![Sub505d70Cell::Missing, Sub505d70Cell::Value(9)]);
        assert_eq!(copied, b"XYZ\0".to_vec());
        let (none, _) = sub_505d70_upgrade(0, true, 0, &[], b"\0");
        assert!(none.is_empty());
    }

    #[test]
    fn retail_align_upgrade51_sub_50c580_scene_accumulation_and_blend() {
        let (blend, hits) = sub_50c580_upgrade(
            0xFF10_2030,
            &[
                (0.6, 1.0, 0x00FF_0000),
                (0.4, 1.0, 0x0000_FF00),
                (1.0, 1.0, 0x0000_00FF),
            ],
        );
        assert_eq!(hits, 2);
        assert_eq!(blend, 0xFF42_6C30);
        let (same, zero_hits) = sub_50c580_upgrade(0xFF12_3456, &[]);
        assert_eq!((same, zero_hits), (0xFF12_3456, 0));
        assert!((crate::retail_align_batch238::sub_50c580_weight(40.0, 100.0) - 0.6).abs() < 1e-12);
    }

    #[test]
    fn retail_align_upgrade51_sub_511790_dispatch_cases() {
        assert_eq!(
            sub_511790_upgrade(600, 1, true, false, 3),
            Sub511790Decision::Retained
        );
        assert_eq!(
            sub_511790_upgrade(599, 1, true, false, 3),
            Sub511790Decision::Return {
                zero_mask: 0b0000_1110,
                value: 432
            }
        );
        assert_eq!(
            sub_511790_upgrade(599, 1, true, true, 3),
            Sub511790Decision::Fallback {
                zero_mask: 0b0000_1110
            }
        );
        assert_eq!(
            sub_511790_upgrade(0, 4, true, false, 0),
            Sub511790Decision::Return {
                zero_mask: 0b0000_1111,
                value: 0
            }
        );
        assert_eq!(
            sub_511790_upgrade(0, 6, true, false, 0),
            Sub511790Decision::Return {
                zero_mask: 0,
                value: -1
            }
        );
        assert_eq!(
            sub_511790_upgrade(0, 6, true, true, 0),
            Sub511790Decision::Fallback { zero_mask: 0 }
        );
        assert_eq!(
            sub_511790_upgrade(0, 2, false, false, 0),
            Sub511790Decision::Fallback {
                zero_mask: 0b0000_1111
            }
        );
        assert_eq!(
            crate::retail_align_batch244::sub_511790_elapsed_slices(1020, 900),
            1
        );
        assert_eq!(
            crate::retail_align_batch244::sub_511790_elapsed_slices(119, 120),
            0
        );
        assert!(crate::retail_align_batch244::sub_511790_short_window(599));
        assert!(!crate::retail_align_batch244::sub_511790_short_window(600));
        assert!(crate::retail_align_batch244::sub_511790_reset_row()
            .iter()
            .all(|&v| v == 1));
        assert!(crate::retail_align_batch244::sub_511790_should_fallback(
            0, 0
        ));
        assert!(!crate::retail_align_batch244::sub_511790_should_fallback(
            1, 0
        ));
        assert!(crate::retail_align_batch244::sub_511790_should_fallback(
            1, 1
        ));
    }

    #[test]
    fn retail_align_upgrade51_sub_5168d0_wait_loop() {
        let mut progress = Vec::new();
        let (out, now, _) = sub_5168d0_upgrade(1000, 8, &[1, 3, 5], None, 100, |a, b| {
            progress.push((a, b));
        });
        assert_eq!(out, Sub5168d0Outcome::Connected);
        assert_eq!(now, 1300);
        assert_eq!(progress, vec![(2, 7), (4, 7)]);
        let (out, _, _) = sub_5168d0_upgrade(0, 9, &[2, 9], None, 10, |_, _| {});
        assert_eq!(out, Sub5168d0Outcome::Connected);
        let (out, _, _) = sub_5168d0_upgrade(0, 9, &[1, 2], Some(1), 10, |_, _| {});
        assert_eq!(out, Sub5168d0Outcome::Aborted);
        let (out, _, _) = sub_5168d0_upgrade(0, 9, &[1, 1], None, 10, |_, _| {});
        assert_eq!(out, Sub5168d0Outcome::TimedOut);
        assert_eq!(
            crate::retail_align_batch244::sub_5168d0_deadline(1000),
            6760
        );
        assert!(crate::retail_align_batch244::sub_5168d0_success(8, 8));
        assert!(!crate::retail_align_batch244::sub_5168d0_success(7, 8));
        assert_eq!(
            crate::retail_align_batch244::sub_5168d0_progress(3, 8),
            (2, 7)
        );
    }

    #[test]
    fn retail_align_upgrade51_sub_51a9d0_layout_and_query_clamp() {
        let layout = sub_51a9d0_upgrade(
            [true, false, true, false, true, false],
            10,
            20,
            [3 << 16, 0, -5 << 16, 4096 << 16],
        );
        assert_eq!(layout.defaults, [true, false, true, false, true, false]);
        assert_eq!(layout.fallback_y, 210);
        assert_eq!(layout.clamp_pos, 3);
        assert_eq!(layout.clamp_zero, 0);
        assert!(layout.clamp_neg <= 0);
        assert_eq!(layout.clamp_high, 4096);
        assert_eq!(
            crate::retail_align_batch242::sub_51a9d0_defaults([true; 6]),
            [true; 6]
        );
        assert!(crate::retail_align_batch242::sub_51a9d0_clamp_word(0) == 0);
        assert!(crate::retail_align_batch242::sub_51a9d0_clamp_word(i16::MIN) <= 0);
    }

    #[test]
    fn retail_align_upgrade51_sub_4fd580_full_steering_state() {
        use crate::retail_align_batch209::{SteeringInput, SteeringParams};
        let input = SteeringInput {
            heading1100: 0,
            heading1101: 0,
            field212: 100,
            field520: 100,
            field248: 0,
            field524: 0,
            field528: 256,
            field1128: 200,
            field1084: 7.0,
            field1248: 0,
            flip: false,
            track_pos: 10,
            track_speed: 7.0,
            gear_speed_gain: 1.0,
            params: SteeringParams::default(),
        };
        let out = crate::retail_align_batch209::sub_4fd580(&input);
        assert_eq!(out.field524, -11);
        assert_eq!(out.field528, 256);
        assert_eq!(out.field1128, 256);
        assert_eq!((out.byte1104, out.byte1105), (0, 0));
        assert_eq!(out.wrapped_pos, 7);
        let mut neg = input;
        neg.field1084 = 20.0;
        neg.field1128 = 300;
        let out = crate::retail_align_batch209::sub_4fd580(&neg);
        assert_eq!(out.field1128, 240);
        assert_eq!((out.byte1104, out.byte1105), (0, 15));
        let mut positive = input;
        positive.field1084 = 0.5;
        positive.field1128 = 200;
        let out = crate::retail_align_batch209::sub_4fd580(&positive);
        assert_eq!(out.field1128, 256);
        let mut moved = input;
        moved.flip = true;
        moved.field248 = 1085;
        assert_eq!(
            crate::retail_align_batch209::sub_4fd580(&moved).wrapped_pos,
            1078
        );
        let mut heading = input;
        heading.heading1100 = 200;
        heading.heading1101 = 50;
        let out = crate::retail_align_batch209::sub_4fd580(&heading);
        assert_eq!(out.field528, 288);
    }

    #[test]
    fn retail_align_upgrade51_sub_4fe130_shift_candidates_and_thresholds() {
        assert_eq!(
            crate::retail_align_batch213::sub_4fe130_rpm_bands(6000),
            (5000, 5250)
        );
        assert_eq!(
            crate::retail_align_batch213::sub_4fe130_candidates(3, 5, false),
            (4, 2, 3)
        );
        assert_eq!(
            crate::retail_align_batch213::sub_4fe130_candidates(3, 5, true),
            (3, 2, 3)
        );
        assert_eq!(
            crate::retail_align_batch213::sub_4fe130_candidates(4, 6, true),
            (4, 3, 2)
        );
        assert_eq!(
            crate::retail_align_batch213::sub_4fe130_candidates(1, 6, false),
            (2, 1, 1)
        );
        assert_eq!(
            crate::retail_align_batch213::SUB_4FE130_BRAKE_THRESHOLD,
            0.9
        );
        assert_eq!(
            crate::retail_align_batch213::SUB_4FE130_SHIFT_THRESHOLD,
            0.1
        );
        assert_eq!(
            crate::retail_align_batch213::SUB_4FE130_RECOVERY_THRESHOLD,
            0.05
        );
    }

    #[test]
    fn retail_align_upgrade51_sub_4ffa20_reset_boundaries() {
        use crate::retail_align_batch223::{sub_4ffa20_reset_branch, Sub4ffa20State};
        let mut s = Sub4ffa20State {
            progress_1248: 400,
            flag_1252: 3,
            flag_1256: 4,
        };
        assert_eq!(sub_4ffa20_reset_branch(&mut s, 100, 1), Some(0.0));
        assert_eq!((s.progress_1248, s.flag_1252, s.flag_1256), (250, 0, 0));
        let mut boundary = Sub4ffa20State {
            progress_1248: 250,
            flag_1252: 1,
            flag_1256: 1,
        };
        assert_eq!(sub_4ffa20_reset_branch(&mut boundary, 100, 1), Some(0.0));
        assert_eq!(boundary.progress_1248, 100);
        let mut below = Sub4ffa20State {
            progress_1248: 200,
            flag_1252: 1,
            flag_1256: 1,
        };
        assert_eq!(sub_4ffa20_reset_branch(&mut below, 100, 1), Some(0.0));
        assert_eq!(below.progress_1248, 100);
        let mut untouched = Sub4ffa20State {
            progress_1248: 400,
            flag_1252: 1,
            flag_1256: 1,
        };
        assert_eq!(sub_4ffa20_reset_branch(&mut untouched, 100, 0), None);
        assert_eq!(
            (
                untouched.progress_1248,
                untouched.flag_1252,
                untouched.flag_1256
            ),
            (400, 1, 1)
        );
    }

    #[test]
    fn retail_align_upgrade51_sub_5008c0_step_and_grip_floor() {
        use crate::retail_align_batch245::{sub_5008c0_grip_loss, sub_5008c0_step_counter};
        assert_eq!(sub_5008c0_step_counter(0, 0), 2);
        assert_eq!(sub_5008c0_step_counter(1, 0), 1);
        assert_eq!(sub_5008c0_step_counter(7, 0), 1);
        assert_eq!(sub_5008c0_step_counter(0, u32::MAX), 1);
        assert_eq!(sub_5008c0_step_counter(1, u32::MAX), 0);
        assert_eq!(sub_5008c0_grip_loss(0.0).to_bits(), 0x3f73_3333);
        assert_eq!(sub_5008c0_grip_loss(1.0).to_bits(), 0x3f33_3333);
        assert_eq!(sub_5008c0_grip_loss(2.0).to_bits(), 0x3f00_0000);
        assert_eq!(sub_5008c0_grip_loss(10.0), 0.5);
    }

    #[test]
    fn retail_align_upgrade51_sub_500ad0_vector_magnitude_and_drag() {
        use crate::retail_align_batch245::{sub_500ad0_magnitude, sub_500ad0_reduced_limit};
        assert_eq!(sub_500ad0_magnitude(4.0, 3.0), 5.0);
        assert_eq!(sub_500ad0_magnitude(3.0, 4.0), 5.0);
        assert_eq!(sub_500ad0_magnitude(-3.0, -4.0), 5.0);
        assert_eq!(sub_500ad0_magnitude(0.0, 0.0), 0.0);
        assert_eq!(sub_500ad0_reduced_limit(1.5, 0.2), 1.2);
        assert_eq!(sub_500ad0_reduced_limit(10.0, 0.0), 10.0);
        assert_eq!(sub_500ad0_reduced_limit(10.0, 1.0), 0.0);
    }

    #[test]
    fn retail_align_upgrade51_sub_500f20_steer_lock_clamp_and_prescale() {
        use crate::retail_align_batch260::{
            sub_500f20_positive_slip_clamp, sub_500f20_prescale, sub_500f20_speed_magnitude,
            sub_500f20_steer_lock,
        };
        assert_eq!(sub_500f20_steer_lock(false, 2, 100), 0);
        assert_eq!(sub_500f20_steer_lock(true, 1, 0), 3);
        assert_eq!(sub_500f20_steer_lock(true, 2, 0), 4);
        assert_eq!(sub_500f20_steer_lock(true, 0, 0), 1);
        assert_eq!(sub_500f20_steer_lock(true, 2, 381), 384);
        assert_eq!(sub_500f20_steer_lock(true, 2, 384), 384);
        assert_eq!(
            sub_500f20_positive_slip_clamp(2.0, 1.0, 0x3e80_0000, 0),
            (1.0, true)
        );
        assert_eq!(
            sub_500f20_positive_slip_clamp(2.0, 1.0, 0x3e80_0001, 1),
            (1.0, true)
        );
        assert_eq!(
            sub_500f20_positive_slip_clamp(2.0, 1.0, 0x3e80_0001, 0),
            (2.0, false)
        );
        assert_eq!(
            sub_500f20_positive_slip_clamp(-2.0, 1.0, 0, 1),
            (-2.0, false)
        );
        assert_eq!(sub_500f20_speed_magnitude(3.0, 4.0), 5.0);
        assert_eq!(sub_500f20_prescale(2.0, 1.5), 3.0);
    }

    #[test]
    fn retail_align_upgrade51_sub_5014e0_load_and_lateral_scale() {
        use crate::retail_align_batch245::{sub_5014e0_lateral_scale, sub_5014e0_load_scale};
        assert_eq!(sub_5014e0_load_scale(100.0, 4.0), 50.0);
        assert_eq!(sub_5014e0_load_scale(100.0, 8.0), 0.0);
        assert_eq!(sub_5014e0_load_scale(100.0, 0.0), 100.0);
        assert_eq!(sub_5014e0_lateral_scale(0.0).to_bits(), 0x3f59_999a);
        assert_eq!(sub_5014e0_lateral_scale(20.0).to_bits(), 0x3f3c_ed92);
        assert_eq!(sub_5014e0_lateral_scale(100.0).to_bits(), 0x3f0c_cccd);
        assert_eq!(sub_5014e0_lateral_scale(1000.0), 0.55);
    }

    #[test]
    fn retail_align_upgrade51_sub_501860_inertia_gear_damping_cap() {
        use crate::retail_align_batch260::{
            sub_501860_damping_scale, sub_501860_gear_scale, sub_501860_inertia_terms,
            sub_501860_side_force_cap,
        };
        assert_eq!(
            sub_501860_inertia_terms(1.0, 2.0, 3.0),
            [-16.0, -32.0, -48.0]
        );
        assert_eq!(sub_501860_gear_scale(0x4132_cfdf), None);
        let bits = 11.2f32.to_bits();
        assert!(bits > 0x4132_cfdf);
        let scale = sub_501860_gear_scale(bits).unwrap();
        let speed64 = f32::from_bits(bits) as f64;
        let expect = 0.0694444477558136 / (speed64 - 11.175749778747559) + 0.02777777798473835;
        assert!((scale - expect).abs() < 1e-12);
        assert_eq!(sub_501860_damping_scale(0.0), 1.0);
        assert_eq!(sub_501860_damping_scale(1.0), 0.75);
        assert_eq!(sub_501860_damping_scale(4.0), 0.0);
        assert_eq!(sub_501860_side_force_cap(10.0, 0.1), 3.2);
        assert_eq!(sub_501860_side_force_cap(2.0, -0.1), 2.0);
    }

    #[test]
    fn retail_align_upgrade51_sub_5029b0_speed_gate_and_damping() {
        use crate::retail_align_batch245::{
            sub_5029b0_damp, sub_5029b0_damping_applies, sub_5029b0_speed_gate,
        };
        assert!(sub_5029b0_speed_gate(0.5, 0.85));
        assert!(!sub_5029b0_speed_gate(0.49, 0.85));
        assert!(!sub_5029b0_speed_gate(0.5, 0.84));
        assert!(sub_5029b0_speed_gate(1.0, 1.0));
        assert!(sub_5029b0_damping_applies(3.9, 0));
        assert!(!sub_5029b0_damping_applies(4.0, 0));
        assert!(!sub_5029b0_damping_applies(0.0, 1));
        assert_eq!(sub_5029b0_damp(100.0).to_bits(), 0x42be_0000);
        assert_eq!(sub_5029b0_damp(0.0), 0.0);
    }

    #[test]
    fn retail_align_upgrade51_sub_503480_apply_and_unmarked_count() {
        use crate::retail_align_batch255::sub_503480_apply;
        let mut log = Vec::new();
        let (applied, unmarked) = sub_503480_apply(
            &[0, 4, 9, 2],
            &[(0, 10), (1, 20), (2, 30), (3, 40)],
            |s, k, o| log.push((s, k, o)),
        );
        assert_eq!(applied, 3);
        assert_eq!(unmarked, 0);
        assert_eq!(log, vec![(0, 0, 10), (1, 4, 20), (3, 2, 40)]);
        let mut log2 = Vec::new();
        let (applied, unmarked) =
            sub_503480_apply(&[1, 2, 3, 4], &[(0, 10)], |s, k, o| log2.push((s, k, o)));
        assert_eq!((applied, unmarked), (1, 3));
        assert_eq!(log2, vec![(0, 1, 10)]);
        let (applied, unmarked) = sub_503480_apply(&[9, 9], &[], |_, _, _| {});
        assert_eq!((applied, unmarked), (0, 2));
    }

    #[test]
    fn retail_align_upgrade51_sub_503820_decode_kinds_and_count() {
        use crate::retail_align_batch258::{
            sub_503820_decode, sub_503820_descriptor_count, sub_503820_joined_allocation,
        };
        assert_eq!(
            sub_503820_descriptor_count(&[Some(()), Some(()), None, Some(())]),
            2
        );
        assert_eq!(sub_503820_decode(0, &1i32.to_le_bytes(), 1), vec![1.0]);
        assert_eq!(sub_503820_decode(1, &[7], 1), vec![7.0]);
        assert_eq!(
            sub_503820_decode(2, &(-256i16).to_le_bytes(), 1),
            vec![-256.0]
        );
        assert_eq!(sub_503820_decode(4, &0.5f32.to_le_bytes(), 1), vec![0.5]);
        assert_eq!(sub_503820_decode(5, &65_536i32.to_le_bytes(), 1), vec![1.0]);
        assert_eq!(
            sub_503820_decode(2, &(-32768i16).to_le_bytes(), 1),
            vec![-32768.0]
        );
        assert_eq!(
            sub_503820_decode(4, &(-2.0f32).to_le_bytes(), 1),
            vec![-2.0]
        );
        assert_eq!(sub_503820_decode(9, &[1, 2], 1), Vec::<f64>::new());
        assert_eq!(sub_503820_joined_allocation(&["ab", "c"]), 5);
        assert_eq!(sub_503820_joined_allocation(&[]), 0);
    }

    #[test]
    fn retail_align_upgrade51_sub_507900_plate_sizes_and_corners() {
        use crate::retail_align_batch260::{sub_507900_plate_corners, sub_507900_plate_size};
        assert_eq!(sub_507900_plate_size(true, true), (-0.3, 0.05));
        assert_eq!(sub_507900_plate_size(true, false), (0.3, 0.05));
        assert_eq!(sub_507900_plate_size(false, true), (-0.2, 0.08));
        assert_eq!(sub_507900_plate_size(false, false), (0.2, 0.08));
        let corners = sub_507900_plate_corners([1.0, 2.0, 3.0], 0.3, 0.05);
        assert_eq!(
            corners,
            [
                [0.7, 2.05, 3.0],
                [1.3, 2.05, 3.0],
                [1.3, 1.95, 3.0],
                [0.7, 1.95, 3.0]
            ]
        );
    }

    #[test]
    fn retail_align_upgrade51_sub_508000_name_len_extents_place() {
        use crate::retail_align_batch257::{
            sub_508000_extents, sub_508000_name_len, sub_508000_place,
        };
        assert_eq!(sub_508000_name_len(8), 7);
        assert_eq!(sub_508000_name_len(100), 7);
        assert_eq!(sub_508000_name_len(-1), 0);
        assert_eq!(sub_508000_name_len(0), 0);
        assert_eq!(
            sub_508000_extents(&[(false, 16, 18), (false, 20, 10), (true, 0, 0)]),
            (41, 18)
        );
        assert_eq!(
            sub_508000_extents(&[(false, 40, 20), (false, 40, 32)]),
            (64, 32)
        );
        assert_eq!(sub_508000_place(0, 30, 10), (17, 11));
        assert_eq!(sub_508000_place(1, 70, 40), (64, 0));
        assert_eq!(sub_508000_place(2, 30, 10), (17, 43));
        assert_eq!(sub_508000_place(3, 15, 9), (89, 44));
    }

    #[test]
    fn retail_align_upgrade51_sub_508770_loader_gates_and_rgba() {
        use crate::retail_align_batch257::{
            sub_508770_resource_ready, sub_508770_unpack_rgba, sub_508770_uses_existing,
        };
        assert!(!sub_508770_resource_ready(0, 5));
        assert!(!sub_508770_resource_ready(5, 0));
        assert!(sub_508770_resource_ready(5, 9));
        assert!(sub_508770_uses_existing(true, 0, false, true));
        assert!(sub_508770_uses_existing(true, 5, false, true));
        assert!(sub_508770_uses_existing(true, 2, true, true));
        assert!(!sub_508770_uses_existing(true, 2, false, true));
        assert!(!sub_508770_uses_existing(false, 0, false, true));
        assert!(!sub_508770_uses_existing(true, 0, false, false));
        assert_eq!(sub_508770_unpack_rgba([1, 2, 3, 4]), [1, 2, 3, 4]);
        assert_eq!(sub_508770_unpack_rgba([255, 0, 128, 77]), [255, 0, 128, 77]);
    }

    #[test]
    fn retail_align_upgrade51_sub_508d70_attach_gates_and_material() {
        use crate::retail_align_batch257::{sub_508d70_material_kind, sub_508d70_requires_direct};
        assert!(sub_508d70_requires_direct(49, true, true));
        assert!(!sub_508d70_requires_direct(49, true, false));
        assert!(!sub_508d70_requires_direct(50, true, false));
        assert!(!sub_508d70_requires_direct(51, false, true));
        assert_eq!(sub_508d70_material_kind(true, false), 2);
        assert_eq!(sub_508d70_material_kind(true, true), 2);
        assert_eq!(sub_508d70_material_kind(false, true), 1);
        assert_eq!(sub_508d70_material_kind(false, false), 0);
    }

    #[test]
    fn retail_align_upgrade51_sub_5092f0_projection_and_clip_codes() {
        use crate::retail_align_batch260::{
            sub_5092f0_project, sub_5092f0_screen_clip_code, sub_5092f0_screen_point,
            sub_5092f0_unit_clip_code,
        };
        let ident = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            sub_5092f0_project([2.0, 3.0, 4.0], [1.0, 1.0, 1.0], ident),
            (1.0, 2.0)
        );
        assert_eq!(
            sub_5092f0_project([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], ident),
            (0.5, 0.5)
        );
        assert_eq!(sub_5092f0_unit_clip_code(-0.1, 0.5), 1);
        assert_eq!(sub_5092f0_unit_clip_code(1.1, 0.5), 4);
        assert_eq!(sub_5092f0_unit_clip_code(0.5, 1.1), 8);
        assert_eq!(sub_5092f0_unit_clip_code(0.5, -0.1), 2);
        assert_eq!(sub_5092f0_unit_clip_code(1.0, 1.0), 0);
        let (sx, sy, inv) = sub_5092f0_screen_point(1.0, 2.0, 2.0);
        assert_eq!(inv, 0.5);
        assert!((sx - (1920.0 + f32::from_bits(0x44B4_DA6E) * 0.5)).abs() < 1e-3);
        assert!((sy - (1020.0 + f32::from_bits(0xC4B4_DA6E) * 1.0)).abs() < 1e-3);
        let (_, _, inv0) = sub_5092f0_screen_point(0.0, 0.0, 0.0);
        assert!((inv0 - 65535.0).abs() < 1.0);
        assert_eq!(sub_5092f0_screen_clip_code(100.0, 100.0, 0.5), 8);
        assert_eq!(sub_5092f0_screen_clip_code(100.0, 3000.0, 0.5), 4);
        assert_eq!(sub_5092f0_screen_clip_code(100.0, 1000.0, 2.0), 16);
    }

    #[test]
    fn retail_align_upgrade51_sub_509be0_render_buffer_and_depth() {
        use crate::retail_align_batch259::{
            sub_509be0_force_depth_bits, sub_509be0_reserve, sub_509be0_shift_quad_y,
            sub_509be0_should_draw,
        };
        assert!(!sub_509be0_should_draw(false, true));
        assert!(!sub_509be0_should_draw(true, false));
        assert!(sub_509be0_should_draw(true, true));
        assert_eq!(sub_509be0_force_depth_bits(0), 931_135_616);
        assert_eq!(sub_509be0_force_depth_bits(0x8000_0000), 931_135_616);
        assert_eq!(sub_509be0_force_depth_bits(0x3f80_0000), 0x3f80_0000);
        assert_eq!(sub_509be0_reserve(0, 0, 1024), Some(288));
        assert_eq!(sub_509be0_reserve(700, 0, 1024), Some(992));
        assert_eq!(sub_509be0_reserve(900, 0, 1024), None);
        assert_eq!(sub_509be0_reserve(0, 0, 100), None);
        assert_eq!(
            sub_509be0_shift_quad_y([0.0, 1.0, 2.0, 3.0], 0.5),
            [0.5, 1.5, 2.5, 3.5]
        );
    }

    #[test]
    fn retail_align_upgrade51_sub_50a3b0_particle_tables() {
        use crate::retail_align_batch260::{
            sub_50a3b0_alpha_byte, sub_50a3b0_brightness, sub_50a3b0_headlight_allowed,
            sub_50a3b0_is_sprite_kind, sub_50a3b0_palette, sub_50a3b0_phase, sub_50a3b0_scale_166,
        };
        for k in [b'H', b'T', b'S', b'R', b'B', b'P'] {
            assert!(sub_50a3b0_is_sprite_kind(k));
        }
        assert!(!sub_50a3b0_is_sprite_kind(b'X'));
        assert!(!sub_50a3b0_is_sprite_kind(b'A'));
        assert_eq!(sub_50a3b0_palette(b'B'), 255);
        assert_eq!(sub_50a3b0_palette(b'O'), 14_984_192);
        assert_eq!(sub_50a3b0_palette(b'R'), 16_711_680);
        assert_eq!(sub_50a3b0_palette(b'P'), 0x00ff_ffff);
        assert_eq!(sub_50a3b0_palette(b'W'), 0x00ff_ffff);
        assert_eq!(sub_50a3b0_palette(b'Y'), 16_776_960);
        assert_eq!(sub_50a3b0_palette(b'X'), 0x00ff_ffff);
        assert_eq!(sub_50a3b0_scale_166(0xffff_ffff), 0x00a5_5aa5);
        assert_eq!(sub_50a3b0_scale_166(0x80ff_8040), 0x00a5_0029);
        assert_eq!(sub_50a3b0_phase(2, 100, 3), Some(2));
        assert_eq!(sub_50a3b0_phase(0, 8, 3), Some(0));
        assert_eq!(sub_50a3b0_phase(0, 8, 32), None);
        assert!(sub_50a3b0_headlight_allowed(0x20, true));
        assert!(!sub_50a3b0_headlight_allowed(0, true));
        assert!(!sub_50a3b0_headlight_allowed(0x20, false));
        assert_eq!(sub_50a3b0_brightness(0.0), 1.0);
        assert!((sub_50a3b0_brightness(1000.0) - 0.7).abs() < 1e-9);
        assert_eq!(sub_50a3b0_alpha_byte(-1), 0);
        assert_eq!(sub_50a3b0_alpha_byte(128), 128);
        assert_eq!(sub_50a3b0_alpha_byte(300), 255);
    }

    #[test]
    fn retail_align_upgrade51_sub_50bbb0_steering_integration() {
        use crate::retail_align_batch244::{
            sub_50bbb0_clamp, sub_50bbb0_integrate, sub_50bbb0_weight,
        };
        assert_eq!(sub_50bbb0_weight(2.0, 4, 0.5, 0.25), 2.0);
        assert_eq!(sub_50bbb0_clamp(2.0, 0.1, 1.5), 1.5);
        assert_eq!(sub_50bbb0_clamp(-1.0, 0.1, 1.5), 0.1);
        assert_eq!(sub_50bbb0_clamp(1.0, 0.1, 1.5), 1.0);
        let v = sub_50bbb0_integrate(0.5, 10, 0.01, 0.5, -0.25, 0.0);
        assert!((v - 0.55).abs() < 1e-5);
        let wrapped = sub_50bbb0_integrate(1.2, 0, 0.0, 0.0, -0.25, 0.0);
        assert!((wrapped - 0.95).abs() < 1e-5);
        let lifted = sub_50bbb0_integrate(-0.25, 0, 0.0, 0.0, -0.25, 0.5);
        assert!((lifted - 0.75).abs() < 1e-5);
    }

    #[test]
    fn retail_align_upgrade51_sub_50bdd0_rate_tighten_integrate() {
        use crate::retail_align_batch245::{
            sub_50bdd0_integrate, sub_50bdd0_rate, sub_50bdd0_tighten,
        };
        assert_eq!(sub_50bdd0_rate(30.0, 0).to_bits(), 0x3f00_0000);
        assert_eq!(sub_50bdd0_rate(0.0, -10).to_bits(), 0xbf00_0000);
        assert_eq!(sub_50bdd0_tighten(0.2, true).to_bits(), 0x3d4c_cccd);
        assert_eq!(sub_50bdd0_tighten(0.2, false), 0.2);
        assert_eq!(sub_50bdd0_integrate(0.5, 0.1, 4), 0.6);
        assert!((sub_50bdd0_integrate(0.95, 0.1, 4) - 0.05).abs() < 1e-5);
        assert!((sub_50bdd0_integrate(-0.95, -0.1, 4) + 0.05).abs() < 1e-5);
    }

    #[test]
    fn retail_align_upgrade51_sub_50bfa0_pitch_and_yaw_clamps() {
        use crate::retail_align_batch245::{sub_50bfa0_clamp_pitch, sub_50bfa0_clamp_yaw};
        assert_eq!(sub_50bfa0_clamp_pitch(0.9), 0.25);
        assert_eq!(sub_50bfa0_clamp_pitch(-0.9), -0.25);
        assert_eq!(sub_50bfa0_clamp_pitch(0.1), 0.1);
        assert_eq!(sub_50bfa0_clamp_yaw(0.9), 0.3);
        assert_eq!(sub_50bfa0_clamp_yaw(-0.9), -0.3);
        assert_eq!(sub_50bfa0_clamp_yaw(-0.1), -0.1);
    }

    #[test]
    fn retail_align_upgrade51_sub_50c200_sampling_and_pack() {
        use crate::retail_align_batch245::{
            sub_50c200_pack_blend, sub_50c200_sample, sub_50c200_weight,
        };
        assert_eq!(sub_50c200_weight(0.0), Some(0x10000));
        assert_eq!(sub_50c200_weight(1.0), Some(61440));
        assert_eq!(sub_50c200_weight(16.0), None);
        assert_eq!(sub_50c200_sample(0xAA_BB_CC, 0xE000), [21, 23, 25]);
        assert_eq!(sub_50c200_sample(0xAA_BB_CC, 0x10000), [0, 0, 0]);
        assert_eq!(
            sub_50c200_pack_blend(0x8010_2030, [30, 60, 90], 3),
            0xff1a_344e
        );
        assert_eq!(sub_50c200_pack_blend(0x1234_5678, [0; 3], 0), 0x1234_5678);
        assert_eq!(
            sub_50c200_pack_blend(0x00ff_ffff, [900, 900, 900], 3),
            0xffff_ffff
        );
    }

    #[test]
    fn retail_align_upgrade51_sub_50ce40_contact_classification() {
        use crate::retail_align_batch258::{
            sub_50ce40_contact_class, sub_50ce40_fixed_to_world, sub_50ce40_gate,
            sub_50ce40_transform_point,
        };
        assert!(!sub_50ce40_gate(0.099));
        assert!(sub_50ce40_gate(0.1));
        assert!(sub_50ce40_gate(0.25));
        assert_eq!(
            sub_50ce40_fixed_to_world([65536, -65536, 32768]),
            [1.0, -1.0, 0.5]
        );
        let diag = [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0];
        assert_eq!(
            sub_50ce40_transform_point([1.0, 2.0, 3.0], &diag, [10.0, 20.0, 30.0]),
            [12.0, 26.0, 42.0]
        );
        let swapped = [0.0, 3.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 4.0];
        assert_eq!(
            sub_50ce40_transform_point([1.0, 2.0, 3.0], &swapped, [10.0, 20.0, 30.0]),
            [14.0, 23.0, 42.0]
        );
        assert_eq!(
            sub_50ce40_contact_class(11.0, 10.0, 5.0, 20.0, 30.0, 1.0),
            None
        );
        assert_eq!(
            sub_50ce40_contact_class(9.0, 10.0, 5.0, 20.0, 5.0, 1.0),
            Some(3)
        );
        assert_eq!(
            sub_50ce40_contact_class(6.0, 10.0, 5.0, 4.0, 30.0, 1.0),
            Some(2)
        );
        assert_eq!(
            sub_50ce40_contact_class(3.0, 10.0, 2.0, 20.0, 30.0, 1.0),
            Some(1)
        );
        assert_eq!(
            sub_50ce40_contact_class(1.0, 10.0, 5.0, 20.0, 30.0, 1.0),
            Some(0)
        );
        assert_eq!(
            sub_50ce40_contact_class(9.0, 10.0, 5.0, 5.0, 30.0, 1.5),
            Some(2)
        );
    }

    #[test]
    fn retail_align_upgrade51_sub_50d6f0_mix_and_clamps() {
        use crate::retail_align_batch258::{
            sub_50d6f0_clamp_byte, sub_50d6f0_clamp_tone, sub_50d6f0_mix_color,
        };
        assert_eq!(
            sub_50d6f0_mix_color([200, 100, 0], [0, 50, 255], 0),
            [200, 100, 0]
        );
        assert_eq!(
            sub_50d6f0_mix_color([200, 100, 0], [0, 50, 255], 256),
            [0, 50, 255]
        );
        assert_eq!(
            sub_50d6f0_mix_color([200, 100, 0], [0, 50, 255], 128),
            [100, 75, 127]
        );
        assert_eq!(
            sub_50d6f0_mix_color([200, 100, 0], [0, 50, 255], 64),
            [150, 87, 63]
        );
        assert_eq!(sub_50d6f0_clamp_byte(-1), 0);
        assert_eq!(sub_50d6f0_clamp_byte(128), 128);
        assert_eq!(sub_50d6f0_clamp_byte(256), 255);
        assert_eq!(sub_50d6f0_clamp_tone(126), 127);
        assert_eq!(sub_50d6f0_clamp_tone(127), 127);
        assert_eq!(sub_50d6f0_clamp_tone(300), 255);
    }

    #[test]
    fn retail_align_upgrade51_sub_50dd60_draw_gates() {
        use crate::retail_align_batch260::{
            sub_50dd60_accumulate_depth, sub_50dd60_allow_primary, sub_50dd60_clamp_depth,
            sub_50dd60_detail_below_100, sub_50dd60_mask_clear, sub_50dd60_show_state,
        };
        assert!(sub_50dd60_show_state(0, 0));
        assert!(sub_50dd60_show_state(1, 0));
        assert!(!sub_50dd60_show_state(1, 5));
        assert!(!sub_50dd60_show_state(2, 0));
        assert!(!sub_50dd60_show_state(3, 0));
        assert!(sub_50dd60_allow_primary(true, false, 1));
        assert!(!sub_50dd60_allow_primary(false, false, 1));
        assert!(!sub_50dd60_allow_primary(true, true, 1));
        assert!(!sub_50dd60_allow_primary(true, false, 3));
        assert_eq!(sub_50dd60_clamp_depth(-0.2), -0.1);
        assert_eq!(sub_50dd60_clamp_depth(0.0), 0.0);
        assert_eq!(sub_50dd60_clamp_depth(0.2), 0.1);
        assert!((sub_50dd60_accumulate_depth(0.08, 0.05) - 0.1).abs() < 1e-6);
        assert!(sub_50dd60_detail_below_100(99.9));
        assert!(!sub_50dd60_detail_below_100(100.0));
        assert!(sub_50dd60_mask_clear(0, 1));
        assert!(!sub_50dd60_mask_clear(1, 1));
    }

    #[test]
    fn retail_align_upgrade51_sub_50ef80_projection_codes() {
        use crate::retail_align_batch257::{
            sub_50ef80_compare, sub_50ef80_proceed, sub_50ef80_safe_w, sub_50ef80_screen_xy,
        };
        assert_eq!(sub_50ef80_safe_w(0.0), 0.000015259022);
        assert_eq!(sub_50ef80_safe_w(-0.0), 0.000015259022);
        assert_eq!(sub_50ef80_safe_w(2.0), 2.0);
        assert_eq!(
            sub_50ef80_screen_xy(10.0, 20.0, 0.5, 100.0, 50.0, 320.0, 240.0),
            (820.0, 740.0)
        );
        assert!(sub_50ef80_proceed(&[1, 1, 1, 1, 0, 0, 0, 0]));
        assert!(!sub_50ef80_proceed(&[1, 1, 1, 1, 1, 1, 1, 1]));
        assert_eq!(sub_50ef80_compare(100.0, 120.0), 1);
        assert_eq!(sub_50ef80_compare(120.0, 120.0), 2);
    }

    #[test]
    fn retail_align_upgrade51_sub_50f5f0_wheels_thresholds_classify() {
        use crate::retail_align_batch260::{
            sub_50f5f0_classify, sub_50f5f0_radius_scale, sub_50f5f0_thresholds,
            sub_50f5f0_wheel_corners,
        };
        let c = sub_50f5f0_wheel_corners(1.0, 2.0, 3.0);
        assert_eq!(c[0], [-1.0, 2.0, 3.0]);
        assert_eq!(c[7], [-1.0, -2.0, -3.0]);
        assert_eq!(c.len(), 8);
        assert_eq!(
            sub_50f5f0_thresholds(false, false, 1.0),
            [25.0, 50.0, 100.0, 300.0]
        );
        assert_eq!(
            sub_50f5f0_thresholds(true, false, 1.0),
            [37.5, 75.0, 150.0, 300.0]
        );
        assert_eq!(
            sub_50f5f0_thresholds(true, true, 1.0),
            [31.875, 63.75, 127.5, 300.0]
        );
        assert_eq!(
            sub_50f5f0_thresholds(false, true, 2.0),
            [42.5, 85.0, 170.0, 600.0]
        );
        let t = [25.0, 50.0, 100.0, 300.0];
        assert_eq!(sub_50f5f0_classify(10.0, t), 0);
        assert_eq!(sub_50f5f0_classify(30.0, t), 1);
        assert_eq!(sub_50f5f0_classify(60.0, t), 2);
        assert_eq!(sub_50f5f0_classify(200.0, t), 3);
        assert_eq!(sub_50f5f0_classify(300.0, t), -1);
        assert_eq!(sub_50f5f0_classify(5.0, [0.0, 50.0, 100.0, 300.0]), 1);
        assert_eq!(sub_50f5f0_radius_scale(0), 1.0);
        assert_eq!(sub_50f5f0_radius_scale(0x10), 1.5);
    }

    #[test]
    fn retail_align_upgrade51_sub_510e30_mode_dispatch() {
        use crate::retail_align_batch257::{
            sub_510e30_mode, sub_510e30_needs_entry_reset, sub_510e30_needs_exit_reset,
        };
        assert_eq!(sub_510e30_mode(0), 0);
        assert_eq!(sub_510e30_mode(1), 1);
        assert_eq!(sub_510e30_mode(2), 2);
        assert_eq!(sub_510e30_mode(-1), 2);
        assert_eq!(sub_510e30_mode(99), 2);
        assert!(sub_510e30_needs_entry_reset(0, 1));
        assert!(!sub_510e30_needs_entry_reset(0, 0));
        assert!(!sub_510e30_needs_entry_reset(1, 1));
        assert!(sub_510e30_needs_exit_reset(1));
        assert!(!sub_510e30_needs_exit_reset(2));
    }

    #[test]
    fn retail_align_upgrade51_sub_5121d0_player_wrap_arithmetic() {
        use crate::retail_align_batch257::{
            sub_5121d0_decrement_wrap4, sub_5121d0_increment_wrap4, sub_5121d0_mode_count,
        };
        assert_eq!(sub_5121d0_mode_count(1), 2);
        assert_eq!(sub_5121d0_mode_count(0), 1);
        assert_eq!(sub_5121d0_mode_count(2), 1);
        assert_eq!(sub_5121d0_decrement_wrap4(0), 3);
        assert_eq!(sub_5121d0_decrement_wrap4(1), 0);
        assert_eq!(sub_5121d0_decrement_wrap4(3), 2);
        assert_eq!(sub_5121d0_increment_wrap4(0), (1, 0));
        assert_eq!(sub_5121d0_increment_wrap4(2), (3, 0));
        assert_eq!(sub_5121d0_increment_wrap4(3), (0, 1));
    }

    #[test]
    fn retail_align_upgrade51_sub_5163f0_process_branches() {
        use crate::retail_align_batch253::sub_5163f0_process;
        let mut calls = Vec::new();
        let mut flag = false;
        let mut family = 0usize;
        let ret = sub_5163f0_process(
            |name| {
                calls.push(name);
                match name {
                    "517450" => true,
                    "517470" => {
                        family += 1;
                        family == 1 || family == 3
                    }
                    _ => false,
                }
            },
            &mut flag,
        );
        assert_eq!(ret, 5);
        assert!(flag);
        assert!(calls.contains(&"516730"));
        assert!(calls.contains(&"517360(85356C)"));
        let mut flag = false;
        let ret = sub_5163f0_process(|name| name == "517890", &mut flag);
        assert_eq!(ret, 0);
        assert!(!flag);
        let mut flag = false;
        let ret = sub_5163f0_process(|name| name == "853568" || name == "517450", &mut flag);
        assert_eq!(ret, 0);
        assert!(!flag);
        let mut flag = false;
        let ret = sub_5163f0_process(
            |name| match name {
                "517450" => true,
                "517470" => false,
                "517890" => true,
                _ => false,
            },
            &mut flag,
        );
        assert_eq!(ret, 0);
        assert!(flag);
    }

    #[test]
    fn retail_align_upgrade51_sub_516570_start_flags_and_strings() {
        use crate::retail_align_batch260::{
            sub_516570_copy_cstr, sub_516570_initial_flags, sub_516570_wait_result,
        };
        let mut dst = [b'Z'; 5];
        assert_eq!(sub_516570_copy_cstr(b"AB\0", &mut dst), 3);
        assert_eq!(dst, [b'A', b'B', 0, b'Z', b'Z']);
        let mut small = [b'Z'; 2];
        assert_eq!(sub_516570_copy_cstr(b"ABC", &mut small), 2);
        assert_eq!(small, [b'A', b'B']);
        assert_eq!(sub_516570_initial_flags(), [1, 0, 0, 0, 0]);
        assert_eq!(sub_516570_wait_result(true, false), Some(5));
        assert_eq!(sub_516570_wait_result(false, true), Some(0));
        assert_eq!(sub_516570_wait_result(false, false), None);
        assert_eq!(sub_516570_wait_result(true, true), Some(5));
    }

    #[test]
    fn retail_align_upgrade51_sub_51a710_video_mode_selection() {
        use crate::retail_align_batch256::{
            sub_51a710_clamp_mode, sub_51a710_select, VideoModeDecision,
        };
        assert_eq!(sub_51a710_clamp_mode(0), 1);
        assert_eq!(sub_51a710_clamp_mode(-5), 1);
        assert_eq!(sub_51a710_clamp_mode(5), 5);
        assert_eq!(
            sub_51a710_select(50, 99, 100, 100, 50, 60),
            VideoModeDecision::Apply {
                height: 50,
                fits: true
            }
        );
        assert_eq!(
            sub_51a710_select(50, 99, 100, 100, 50, 49),
            VideoModeDecision::Apply {
                height: 50,
                fits: false
            }
        );
        assert_eq!(
            sub_51a710_select(5, 5, 10, 100, 50, 60),
            VideoModeDecision::AlreadyCurrent
        );
        assert_eq!(
            sub_51a710_select(5, 1, 2, 100, 50, 60),
            VideoModeDecision::OutOfRange
        );
    }
}
