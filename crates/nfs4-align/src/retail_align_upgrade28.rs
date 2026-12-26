//! Complete retail models for 25 partial ledger rows below `0x004D0000`.
//!
//! Every model is derived from the full instruction stream exported from the
//! retail IDA database (not only from the generated C listing, which drops
//! registers and x87 values around several helpers).  The models keep the
//! branch gates, exact constants, write ordering, callback arguments and
//! return value of each function.  Every model has a fresh test below.

#![allow(dead_code, clippy::too_many_arguments)]

use nfs4_engine::retail_math::{
    retail_mat3_mul, retail_rotation_x_inverse, retail_rotation_y_inverse,
};

/// One observed external call of a retail model: the target address plus the
/// arguments in the order fixed by the disassembly (`eax`, `edx`, `ebx`, ...).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetailCall {
    pub target: u32,
    pub args: Vec<i64>,
}

/// Generic external-call hook.  The closure records the call (if the test
/// wants a trace) and returns the value that the real callee would leave in
/// `eax`.  Keeping returns in the closure lets the model reproduce branches
/// that depend on helper results without inventing game state.
pub type RetailHook<'a> = dyn FnMut(u32, &[i64]) -> i64 + 'a;

fn note(calls: &mut Vec<RetailCall>, target: u32, args: &[i64]) {
    calls.push(RetailCall {
        target,
        args: args.to_vec(),
    });
}

// ---------------------------------------------------------------------------
// 0x004380E0 - two-axis interpolation matrix
// ---------------------------------------------------------------------------

/// pairfinal `flt_5928C5` / `flt_5928C9` = 0x37800000 (2^-16).
pub const SUB_4380E0_UNIT: f32 = f32::from_bits(0x3780_0000);

/// The composite y angle built at 0x4380F8..0x438113:
/// `-(a3*unit)*(1 - a1*unit) - (a2*unit)*(a1*unit)`.  From the instruction
/// stream `var_18 = a2*unit`, `var_C = a3*unit`, `var_8 = a1*unit`; the
/// signed combination is stored once to a 32-bit float.
pub fn sub_4380e0_angle(a1: i32, a2: i32, a3: i32) -> f32 {
    let unit = f64::from(SUB_4380E0_UNIT);
    let v18 = (f64::from(a2) * unit) as f32;
    let vc = (f64::from(a3) * unit) as f32;
    let v8 = (f64::from(a1) * unit) as f32;
    let v1c = (1.0_f64 - f64::from(v8)) as f32;
    ((-f64::from(vc) * f64::from(v1c)) + (-f64::from(v18) * f64::from(v8))) as f32
}

/// `sub_4380E0`: build `R_y_inv(angle)` and `R_y_inv((float)a3)` from the
/// three integer register arguments and return
/// `R_y_inv(angle) * input * R_y_inv((float)a3)` (the two
/// `sub_54B9E0` products at 0x43814x, destination `input`).  `a4` is the
/// matrix pointer itself, not a fourth scalar.
pub fn sub_4380e0_upgrade(a1: i32, a2: i32, a3: i32, input: [f32; 9]) -> [f32; 9] {
    let left = retail_rotation_y_inverse(sub_4380e0_angle(a1, a2, a3));
    let right = retail_rotation_y_inverse(a3 as f32);
    retail_mat3_mul(retail_mat3_mul(left, input), right)
}

// ---------------------------------------------------------------------------
// 0x004381A0 - single-axis rotation composition
// ---------------------------------------------------------------------------

/// `sub_4381A0`: `R_y_inv(-a1*unit) * R_x_inv(0.25) * R_y_inv(a2*unit)`.
/// The first `sub_546C50(0.25)` writes into the destination matrix at
/// 0x4381C2..0x4381D4; the two `sub_546CB0` calls fill the y matrices and the
/// two `sub_54B9E0` calls compose left-to-right into that destination.
pub fn sub_4381a0_upgrade(a1: i32, a2: i32) -> [f32; 9] {
    let unit = f64::from(SUB_4380E0_UNIT);
    let x = (f64::from(a1) * unit) as f32;
    let y = (f64::from(a2) * unit) as f32;
    let rx = retail_rotation_x_inverse(0.25);
    let left = retail_rotation_y_inverse(-x);
    let right = retail_rotation_y_inverse(y);
    retail_mat3_mul(retail_mat3_mul(left, rx), right)
}

// ---------------------------------------------------------------------------
// 0x00401CD0 - gear ratio, signed visual bias and centre offset
// ---------------------------------------------------------------------------

/// pairfinal `dbl_591057` = 0x3f4ffffa1a9c4774.
pub const SUB_401CD0_RATIO: f64 = f64::from_bits(0x3f4f_fffa_1a9c_4774);
/// pairfinal `dbl_59105F` = 1/1024.
pub const SUB_401CD0_RECIP: f64 = 1.0 / 1024.0;
/// pairfinal `dbl_591067` = 0.5.
pub const SUB_401CD0_HALF: f64 = 0.5;

/// The racer fields touched by `sub_401CD0`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub401cd0State {
    /// signed ratio source at +0x208.
    pub field208: i32,
    /// y-rotation matrix written at +0x93C.
    pub matrix_93c: [f32; 9],
    /// three floats at +0x148.
    pub vec_148: [f32; 3],
    /// position at +8 (three floats).
    pub pos_8: [f32; 3],
    /// three floats at +0x960, where the shifted position is stored.
    pub out_960: [f32; 3],
    /// scalar at +0x94 subtracted from `out_960[1]`.
    pub scalar_94: f32,
}

impl Default for Sub401cd0State {
    fn default() -> Self {
        Self {
            field208: 0,
            matrix_93c: [0.0; 9],
            vec_148: [0.0; 3],
            pos_8: [0.0; 3],
            out_960: [0.0; 3],
            scalar_94: 0.0,
        }
    }
}

/// `sub_401CD0`: `ratio = field208 > 0 ? field208*0.0009765597544 :
/// (field208+512)/1024 + 0.5` (all in double, stored to f32).  `a2 != 0`
/// selects the negative bias (-2.0, -0.2), otherwise (+2.0, +0.2).  The
/// matrix at +0x93C becomes `R_y_inv(ratio + bias)`, the three floats at
/// +0x148 are scaled by the +/-2.0 value and subtracted from the position at
/// +8 into +0x960, then `scalar_94` is subtracted from `out_960[1]`.
pub fn sub_401cd0_upgrade(state: &mut Sub401cd0State, reverse: bool) {
    let ratio = if state.field208 > 0 {
        (f64::from(state.field208) * SUB_401CD0_RATIO) as f32
    } else {
        ((f64::from(state.field208) + 512.0) * SUB_401CD0_RECIP + SUB_401CD0_HALF) as f32
    };
    let (visual, bias) = if reverse {
        (-2.0_f32, -0.2_f32)
    } else {
        (2.0_f32, 0.2_f32)
    };
    state.matrix_93c = retail_rotation_y_inverse(ratio + bias);
    for i in 0..3 {
        let scaled = (f64::from(state.vec_148[i]) * f64::from(visual)) as f32;
        state.out_960[i] = (f64::from(state.pos_8[i]) - f64::from(scaled)) as f32;
    }
    state.out_960[1] = state.out_960[1] - state.scalar_94;
}

// ---------------------------------------------------------------------------
// 0x00413DA0 - random sound selection ladder
// ---------------------------------------------------------------------------

/// `sub_413DA0` draws at most two unsigned `% 100` rolls and calls
/// `sub_413550(a1, code)` zero to three times.  `dword_5CCE24` is read as an
/// unsigned mode: 0 seeds the codes (3, 11), 1 seeds (4, 12); for values > 1
/// the original leaves the stack pair uninitialised, so the caller passes
/// those two words explicitly.  `a2 != 0` uses only code 10 after an optional
/// first emission from the pair; `a2 == 0` uses code 13 and has an early
/// single-emission return when the first roll exceeds 50.
pub fn sub_413da0_upgrade(
    mode: u32,
    a1: i32,
    a2: bool,
    uninitialised_pair: (i32, i32),
    mut rng: impl FnMut() -> u32,
) -> Vec<i32> {
    let mut emitted = Vec::new();
    let (v12, v13) = match mode {
        0 => (3, 11),
        1 => (4, 12),
        _ => uninitialised_pair,
    };
    let mut roll = || rng() % 100;
    if a2 {
        if roll() > 50 && a1 != 0 {
            emitted.push(v12);
        }
        emitted.push(10);
    } else {
        if roll() > 50 {
            emitted.push(v13);
            return emitted;
        }
        if roll() > 50 {
            emitted.push(v12);
        }
        emitted.push(13);
    }
    emitted
}

// ---------------------------------------------------------------------------
// 0x00424A70 - top-of-interval random emission
// ---------------------------------------------------------------------------

/// `sub_424A70`: increment `a2` at 0x424A81 and, only while `field_f8` is in
/// `652..=945`, draw `rng() % 4000`.  A remainder `<= 3990` returns with the
/// division quotient in eax; a remainder in `3991..=3999` draws two
/// `(rng & 0x3f) + 64` values, chooses the mode-1 slot value (`0xc000` if
/// `a3 != 0`, else `0x3fff`) or otherwise `rng % 0xffff`, and performs the
/// five-argument `sub_42E1F0` call with the mask `3`.
pub fn sub_424a70_upgrade(
    field_f8: i32,
    mode: i32,
    a3: i32,
    a2: i32,
    source: i64,
    mut rng: impl FnMut() -> u32,
    mut emit: impl FnMut(i64, i32, i32, i32, i32) -> i32,
) -> (i32, Option<i32>) {
    if field_f8 < 652 || field_f8 > 945 {
        return (a2.wrapping_add(1), None);
    }
    let roll = rng();
    let quotient = (roll / 4000) as i32;
    let rem = roll % 4000;
    if rem <= 3990 {
        return (a2.wrapping_add(1), Some(quotient));
    }
    let first = ((rng() & 0x3F) + 64) as i32;
    let ecx = ((rng() & 0x3F) + 64) as i32;
    let edx = if mode == 1 {
        if a3 != 0 {
            0xC000
        } else {
            0x3FFF
        }
    } else {
        (rng() % 0xFFFF) as i32
    };
    let ret = emit(source, edx, ecx, 3, first);
    (a2.wrapping_add(1), Some(ret))
}

// ---------------------------------------------------------------------------
// 0x0040FD90 - speed-routing ladder with tail hooks
// ---------------------------------------------------------------------------

/// Result convention of `sub_40FD90`: early gated calls return the state
/// pointer in eax, while the other branches return the value from the last
/// helper call.  `Pointer` marks the former.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub40fd90Return {
    Pointer,
    Value(i64),
}

/// pairfinal `dbl_591798` = 13.4109.
pub const SUB_40FD90_SPEED_LIMIT: f64 = f64::from_bits(0x402a_d261_7c1b_da51);
/// pairfinal `flt_5917A0` = 4.0.
pub const SUB_40FD90_FAST_FACTOR: f32 = 4.0;
/// pairfinal `flt_5917A4` = 0.2 (bits 0x3e4ccccd).
pub const SUB_40FD90_SLOW_ARG_BITS: i64 = 0x3E4C_CCCD;
/// `dword_7C4BEC`-style branch constant at +0x834.
pub const SUB_40FD90_SPECIAL_FIELD_804: u32 = 0x428F_0CB3;

/// `sub_40FD90` full routing.  `this` is the opaque state pointer recorded as
/// the first argument of state-taking hooks.  The hook targets in order are
/// `0x4F39C0` (no args), `0x40E340`, `0x40D2E0`, `0x40FE70` (float bits
/// 0x3e4ccccd), `0x40D080`, `0x40DFA0`, `0x40EBA0`, `0x40E610` and `0x40E0A0`.
pub fn sub_40fd90_upgrade(
    word_420: u16,
    field_68_bits: i32,
    byte_1135: u8,
    field_834: i32,
    field_824: f32,
    field_804_bits: u32,
    global_5ccb44: &mut f32,
    this: i64,
    calls: &mut Vec<RetailCall>,
    hook: &mut RetailHook<'_>,
) -> Sub40fd90Return {
    if word_420 != 0 {
        return Sub40fd90Return::Pointer;
    }
    if field_68_bits < 0x3E99_999A {
        note(calls, 0x4F39C0, &[]);
        return Sub40fd90Return::Value(hook(0x4F39C0, &[]));
    }
    if byte_1135 != 0 {
        note(calls, 0x40E340, &[this]);
        hook(0x40E340, &[this]);
        note(calls, 0x40D2E0, &[this]);
        return Sub40fd90Return::Value(hook(0x40D2E0, &[this]));
    }
    note(calls, 0x40FE70, &[SUB_40FD90_SLOW_ARG_BITS]);
    hook(0x40FE70, &[SUB_40FD90_SLOW_ARG_BITS]);
    for target in [0x40D2E0u32, 0x40D080, 0x40DFA0] {
        note(calls, target, &[this]);
        hook(target, &[this]);
    }
    if field_834 == 1 || f64::from(field_824) < SUB_40FD90_SPEED_LIMIT {
        note(calls, 0x40EBA0, &[this]);
        hook(0x40EBA0, &[this]);
    } else {
        note(calls, 0x40E610, &[this]);
        hook(0x40E610, &[this]);
        if field_804_bits == SUB_40FD90_SPECIAL_FIELD_804 {
            *global_5ccb44 *= SUB_40FD90_FAST_FACTOR;
        }
    }
    note(calls, 0x40E0A0, &[this]);
    Sub40fd90Return::Value(hook(0x40E0A0, &[this]))
}

// ---------------------------------------------------------------------------
// 0x004684A0 - text baseline recomputation
// ---------------------------------------------------------------------------

/// Text record owned by the `dword_684A44` table: the selected record is at
/// `dword_684A54 + 280 * index`; the name is copied to +0x60 by `strncpy_`
/// and the 16-bit baseline is stored at +0x68.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4684a0Record {
    pub name: Vec<u8>,
    pub baseline: i16,
}

/// `sub_4684A0`: if `sub_480060(a1, a3)` accepts, copy at most `a3` bytes of
/// `name` to the record.  `line_eff = a2 > 0 ? a2 : 255`; the baseline is
/// `trunc(width("W") as i16 * line_eff + width("_") as i16 + 5.0)` and is
/// capped at 240 (`movsxd + sar 16` of the dword at +0x66 re-reads the stored
/// word at +0x68).  `sub_49F4B0(0)` is represented by resetting the selector.
pub fn sub_4684a0_upgrade(
    record: &mut Sub4684a0Record,
    name: &[u8],
    a2: i32,
    a3: i32,
    accepted: bool,
    measured_w: i32,
    measured_under: i32,
    selector: &mut i32,
) -> () {
    if accepted {
        let count = a3.max(0) as usize;
        let mut dst = vec![0u8; count.min(0x60)];
        for (i, slot) in dst.iter_mut().enumerate() {
            *slot = *name.get(i).unwrap_or(&0);
        }
        record.name = dst;
    }
    let line_eff = if a2 > 0 { a2 } else { 255 };
    let w = (measured_w as i16) as f64;
    let u = (measured_under as i16) as f64;
    let value = (w * f64::from(line_eff) + u + 5.0) as i16;
    record.baseline = if value > 240 { 240 } else { value };
    *selector = 0;
}

// ---------------------------------------------------------------------------
// 0x0047CF40 - name compare, fifteen ticks and optional reset
// ---------------------------------------------------------------------------

/// `sub_47CF40`: the gate is the word at `dword_68C638`.  When the looked-up
/// preset name (`sub_530080(0x2F3)`) equals the stored name, return 0
/// immediately.  Otherwise copy five dwords from `record+0x30`, call
/// `sub_481FF0(0x216, 0)`, call `sub_492760` exactly fifteen times, then
/// `sub_4F1C50(&copied)`: if it is non-zero call `sub_481E20()`, one more
/// `sub_492760()` and return 5; otherwise return 0.
pub fn sub_47cf40_upgrade(
    active: bool,
    preset_name: &str,
    stored_name: &str,
    copied_record: &[u8; 20],
    mut begin: impl FnMut(i32, i32),
    mut tick: impl FnMut(),
    mut check: impl FnMut(&[u8; 20]) -> bool,
    mut reset: impl FnMut(),
) -> i32 {
    if !active {
        return 0;
    }
    if preset_name == stored_name {
        return 0;
    }
    begin(0x216, 0);
    for _ in 0..15 {
        tick();
    }
    if check(copied_record) {
        reset();
        tick();
        5
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x0042EC20 - per-slot scheduler state machine
// ---------------------------------------------------------------------------

/// Persistent slot fields touched by `sub_42EC20`.  `active` is
/// `dword_5CF348[slot]`, `state` is `dword_5CF360[slot]`, `timer68` is
/// `dword_5AED68[slot]` and `timer50` is `dword_5AED50[slot]`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub42ec20State {
    pub active: bool,
    pub state: i32,
    pub timer68: i32,
    pub timer50: i32,
}

/// `sub_42EC20`: no-op when the slot is already active.  Otherwise set
/// `active = true` and:
///   * `a2 != 0` -> state=1, timer68=-1, call `sub_42EA40`;
///   * mode in {0,1,4,5} -> state=1, timer68=-1, call `sub_42EAF0`;
///   * otherwise draw `rng()%100`: >50 -> state=1, timer68=`rng()%60+120`,
///     call `sub_42E9C0`; <=50 -> timer50=`rng()%120+240`, state=0,
///     call `sub_42E8C0`.
/// The returned word is the target of the one helper called on this step.
pub fn sub_42ec20_upgrade(
    state: &mut Sub42ec20State,
    a2: bool,
    mode: i32,
    mut rng: impl FnMut() -> u32,
) -> Option<u32> {
    if state.active {
        return None;
    }
    state.active = true;
    if a2 {
        state.state = 1;
        state.timer68 = -1;
        return Some(0x42EA40);
    }
    if matches!(mode, 0 | 1 | 4 | 5) {
        state.state = 1;
        state.timer68 = -1;
        return Some(0x42EAF0);
    }
    if rng() % 100 > 50 {
        state.state = 1;
        state.timer68 = (rng() % 60) as i32 + 120;
        Some(0x42E9C0)
    } else {
        state.timer50 = (rng() % 120) as i32 + 240;
        state.state = 0;
        Some(0x42E8C0)
    }
}

// ---------------------------------------------------------------------------
// 0x004302A0 - flare particle initialisation
// ---------------------------------------------------------------------------

/// Fields initialised by `sub_4302A0`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub4302a0State {
    pub alpha: i32,
    pub expiry_tick: i32,
    pub scale: f32,
    pub matrix: [f32; 9],
    pub owner: i32,
    pub field30: f32,
    pub field34: i32,
    pub field44: f32,
    pub field98: i32,
    pub output: [f32; 9],
}

impl Default for Sub4302a0State {
    fn default() -> Self {
        Self {
            alpha: 0,
            expiry_tick: 0,
            scale: 0.0,
            matrix: [0.0; 9],
            owner: 0,
            field30: 0.0,
            field34: 0,
            field44: 0.0,
            field98: 0,
            output: [0.0; 9],
        }
    }
}

/// `sub_4302A0`: initialise the identity matrix, `alpha=0`,
/// `expiry=now+0x186A0`, `scale=1`, owner/field34 from `a3/a5`, `field30 =
/// a4 + 0.2`; when the shared flare FCE handle is zero, load `.art` then
/// `.fce` through `sub_4FC9D0`/`sub_548540`, run `sub_4EF280` and
/// `sub_4EF730(fce, art)`; always store the FCE handle at +0x98, copy
/// `field30` to +0x44 and call `sub_439350(a6, &output)`, whose return is the
/// function's return value.
pub fn sub_4302a0_upgrade(
    state: &mut Sub4302a0State,
    now_tick: i32,
    a3: i32,
    a4: f32,
    a5: i32,
    a6: i64,
    flare_art: &mut i64,
    flare_fce: &mut i64,
    this: i64,
    calls: &mut Vec<RetailCall>,
    hook: &mut RetailHook<'_>,
) -> i64 {
    state.alpha = 0;
    state.expiry_tick = now_tick.wrapping_add(0x186A0);
    state.scale = 1.0;
    state.matrix = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    state.owner = a3;
    state.field30 = a4 + 0.2;
    state.field34 = a5;
    if *flare_fce == 0 {
        let prefix1 = hook(0x4FC9D0, &[3]);
        note(calls, 0x4FC9D0, &[3]);
        let art = hook(0x548540, &[prefix1, 0x10]);
        note(calls, 0x548540, &[prefix1, 0x10]);
        *flare_art = art;
        let prefix2 = hook(0x4FC9D0, &[3]);
        note(calls, 0x4FC9D0, &[3]);
        let fce = hook(0x548540, &[prefix2, 0x20]);
        note(calls, 0x548540, &[prefix2, 0x20]);
        *flare_fce = fce;
        note(calls, 0x4EF280, &[]);
        hook(0x4EF280, &[]);
        note(calls, 0x4EF730, &[*flare_fce, *flare_art]);
        hook(0x4EF730, &[*flare_fce, *flare_art]);
    }
    state.field98 = *flare_fce as i32;
    state.field44 = state.field30;
    let out_ptr = this + 0x48;
    note(calls, 0x439350, &[a6, out_ptr]);
    hook(0x439350, &[a6, out_ptr])
}

// ---------------------------------------------------------------------------
// 0x00460DE0 - wrapped y-rotation and half-angle pair
// ---------------------------------------------------------------------------

/// pairfinal `dbl_5A9E78` (0x3fc45f308dcd99b8).
pub const SUB_460DE0_TURN: f64 = f64::from_bits(0x3fc4_5f30_8dcd_99b8);

fn retail_atan2_turns(y: f32, x: f32) -> f32 {
    ((f64::from(y)).atan2(f64::from(x)) * SUB_460DE0_TURN) as f32
}

/// `sub_460DE0`: `w = -a2; if w < 0 { w += 1 }`; multiply the input matrix
/// by `R_y_inv(w)` at 0x460E34; take `t = product[6]`, `v = 1 - t*t` and
/// `root = sqrt(v)`.  If `root` is non-zero divide product[7], [8], [3], [0]
/// by it; otherwise use `(-product[5], product[4], 0, 1)`.  The two outputs
/// are `-atan2(b, a) * 0.159154958` and `-atan2(d, c) * 0.159154958`
/// (both x87 double results stored as f32).
pub fn sub_460de0_upgrade(matrix: [f32; 9], a2: f32) -> [f32; 2] {
    let mut w = -a2;
    if w < 0.0 {
        w += 1.0;
    }
    let rotated = retail_mat3_mul(matrix, retail_rotation_y_inverse(w));
    let t = rotated[6];
    let v = 1.0_f32 - t * t;
    let root = f64::from(v).sqrt() as f32;
    let (a, b, c, d) = if root.to_bits() != 0 {
        let inv = 1.0_f32 / root;
        (
            (f64::from(rotated[7]) * f64::from(inv)) as f32,
            (f64::from(rotated[8]) * f64::from(inv)) as f32,
            (f64::from(rotated[3]) * f64::from(inv)) as f32,
            (f64::from(rotated[0]) * f64::from(inv)) as f32,
        )
    } else {
        (-rotated[5], rotated[4], 0.0, 1.0)
    };
    [-retail_atan2_turns(b, a), -retail_atan2_turns(d, c)]
}

// ---------------------------------------------------------------------------
// 0x0043BE50 - transform gate ladder and matrix copy
// ---------------------------------------------------------------------------

/// Static inputs of `sub_43BE50` (`a1` fields plus the pointed-to object).
#[derive(Clone, Debug, PartialEq)]
pub struct Sub43be50Input {
    pub this: i64,
    pub vec_a1_5: [f32; 3],
    pub field_cc: i32,
    pub field_d0: i32,
    pub field_e4: i32,
    pub field_7c: i32,
    pub edge: [f32; 3],
    pub field128: f32,
    pub raw_matrix: [f32; 9],
    pub object_52_ptr: i64,
}

pub const SUB_43BE50_A2_PTR: i64 = 0x200;
pub const SUB_43BE50_A4_PTR: i64 = 0x300;

/// `sub_43BE50`: copy `vec_a1_5` to `a4`; call `sub_43AEA0`; if
/// `field_cc != 0`, run 43B700, 43B820, 43B500(this, a4, edge*3), 43B390 and
/// — unless `field_cc == 2 && field128 >= 0.5` — 43B940; if `field_d0 != 0`
/// call 43B0E0(a4, field_7c, `third_arg`); if `field_e4 != 0` call 43BB50;
/// when `a3 == 1` call 43A8A0(object_52_ptr, a2), otherwise copy the raw nine
/// float matrix to `a2`; finally return `sub_43AEA0(this, a4)`.
pub fn sub_43be50_upgrade(
    input: &Sub43be50Input,
    a3: i32,
    third_arg: i64,
    a2: &mut [f32; 9],
    a4: &mut [f32; 3],
    calls: &mut Vec<RetailCall>,
    hook: &mut RetailHook<'_>,
) -> i64 {
    *a4 = input.vec_a1_5;
    note(calls, 0x43AEA0, &[input.this, SUB_43BE50_A4_PTR]);
    hook(0x43AEA0, &[input.this, SUB_43BE50_A4_PTR]);
    if input.field_cc != 0 {
        for target in [0x43B700u32, 0x43B820] {
            note(calls, target, &[input.this, SUB_43BE50_A4_PTR]);
            hook(target, &[input.this, SUB_43BE50_A4_PTR]);
        }
        let edge_bits = [
            f32::to_bits(input.edge[0]) as i64,
            f32::to_bits(input.edge[1]) as i64,
            f32::to_bits(input.edge[2]) as i64,
        ];
        note(
            calls,
            0x43B500,
            &[
                input.this,
                SUB_43BE50_A4_PTR,
                edge_bits[0],
                edge_bits[1],
                edge_bits[2],
            ],
        );
        hook(
            0x43B500,
            &[
                input.this,
                SUB_43BE50_A4_PTR,
                edge_bits[0],
                edge_bits[1],
                edge_bits[2],
            ],
        );
        note(calls, 0x43B390, &[input.this, SUB_43BE50_A4_PTR]);
        hook(0x43B390, &[input.this, SUB_43BE50_A4_PTR]);
        if input.field_cc != 2 || input.field128 < 0.5 {
            note(calls, 0x43B940, &[input.this, SUB_43BE50_A4_PTR]);
            hook(0x43B940, &[input.this, SUB_43BE50_A4_PTR]);
        }
    }
    if input.field_d0 != 0 {
        note(
            calls,
            0x43B0E0,
            &[SUB_43BE50_A4_PTR, i64::from(input.field_7c), third_arg],
        );
        hook(
            0x43B0E0,
            &[SUB_43BE50_A4_PTR, i64::from(input.field_7c), third_arg],
        );
    }
    if input.field_e4 != 0 {
        note(calls, 0x43BB50, &[input.this, SUB_43BE50_A4_PTR]);
        hook(0x43BB50, &[input.this, SUB_43BE50_A4_PTR]);
    }
    if a3 == 1 {
        note(calls, 0x43A8A0, &[input.object_52_ptr, SUB_43BE50_A2_PTR]);
        hook(0x43A8A0, &[input.object_52_ptr, SUB_43BE50_A2_PTR]);
    } else {
        a2.copy_from_slice(&input.raw_matrix);
    }
    note(calls, 0x43AEA0, &[input.this, SUB_43BE50_A4_PTR]);
    hook(0x43AEA0, &[input.this, SUB_43BE50_A4_PTR])
}

// ---------------------------------------------------------------------------
// 0x004A7780 - menu state-change sync and P1/P2 widget publish
// ---------------------------------------------------------------------------

/// Fields of the menu object read by `sub_4A7780`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4a7780State {
    pub field64: i32,
    pub field68: i32,
    pub word5c: u16,
    pub word7a: u16,
    pub field18_ptr: i64,
    pub field74_first: i64,
    pub field5a: i32,
}

pub const SUB_4A7780_RNET_ID: i64 = 0x524E_4554;
pub const SUB_4A7780_NAME_P1: i64 = 1;
pub const SUB_4A7780_NAME_P2: i64 = 2;

/// `sub_4A7780`: `changed = field64 != field68`; a non-zero
/// `sub_47ED80(field18_ptr, "rnet", a2)` suppresses the change.  Always copy
/// field68 to field64, clear word7a, call `sub_4731F0(field74_first,
/// field5a>>16, field68)` and `sub_4A7A60(this)`.  When changed, word5c==0
/// looks up `CAR_SELECT_OBJ3DP1` via `sub_492550` + `sub_47EE80` and writes
/// byte 1 at +0x106; word5c==1 does the same for `CAR_SELECT_OBJ3DP2`.
/// Returns the last handle produced by 4A7A60 or 47EE80.
pub fn sub_4a7780_upgrade(
    state: &mut Sub4a7780State,
    a2: i64,
    this: i64,
    writes: &mut Vec<(i64, u32, u8)>,
    calls: &mut Vec<RetailCall>,
    hook: &mut RetailHook<'_>,
) -> i64 {
    let mut changed = state.field64 != state.field68;
    let r = hook(0x47ED80, &[state.field18_ptr, SUB_4A7780_RNET_ID, a2]);
    note(
        calls,
        0x47ED80,
        &[state.field18_ptr, SUB_4A7780_RNET_ID, a2],
    );
    if r != 0 {
        changed = false;
    }
    state.field64 = state.field68;
    state.word7a = 0;
    let a = [
        state.field74_first,
        i64::from(state.field5a >> 16),
        i64::from(state.field68),
    ];
    note(calls, 0x4731F0, &a);
    hook(0x4731F0, &a);
    note(calls, 0x4A7A60, &[this]);
    let mut ret = hook(0x4A7A60, &[this]);
    if changed {
        if state.word5c == 0 {
            let s = hook(0x492550, &[]);
            note(calls, 0x492550, &[]);
            let name = SUB_4A7780_NAME_P1;
            let w = hook(0x47EE80, &[s, name]);
            note(calls, 0x47EE80, &[s, name]);
            writes.push((w, 0x106, 1));
            ret = w;
        }
        if state.word5c == 1 {
            let s = hook(0x492550, &[]);
            note(calls, 0x492550, &[]);
            let name = SUB_4A7780_NAME_P2;
            let w = hook(0x47EE80, &[s, name]);
            note(calls, 0x47EE80, &[s, name]);
            writes.push((w, 0x106, 1));
            ret = w;
        }
    }
    ret
}

// ---------------------------------------------------------------------------
// 0x004496D0 - boost flag ladder and clamp to 0.8
// ---------------------------------------------------------------------------

/// `sub_4496D0`: when `dword_661A7C != 0` call `sub_430450`.  Continue only
/// when `field80 > 0.9`, `word1a4 == 0`, `sub_401530` is non-zero and
/// `sub_527010` returns a non-zero mask (with its out-word passed to
/// `sub_526D90`).  Set bit 0 of byte 1449, OR the mask into dword 2572, call
/// `sub_4103E0`; when `dword_7C4CD4` is 0 or 2, raise every selected
/// `+0x568` lane to at least 0.8 (NaN follows the lower lane because the
/// compare is unordered).
pub fn sub_4496d0_upgrade(
    field80: f32,
    word1a4: u16,
    flag_661a7c: bool,
    pred_401530: bool,
    mask: i32,
    out_word: i64,
    mode_7c4cd4: i32,
    flags_5a9: &mut u8,
    dword_a0c: &mut u32,
    lanes: &mut [f32; 4],
    this: i64,
    calls: &mut Vec<RetailCall>,
    hook: &mut RetailHook<'_>,
) -> bool {
    if flag_661a7c {
        note(calls, 0x430450, &[this]);
        hook(0x430450, &[this]);
    }
    if !(field80 > 0.9) || word1a4 != 0 || !pred_401530 || mask == 0 {
        return false;
    }
    note(calls, 0x527010, &[this]);
    let returned = hook(0x527010, &[this]);
    let _ = returned;
    note(calls, 0x526D90, &[out_word]);
    hook(0x526D90, &[out_word]);
    *flags_5a9 |= 1;
    *dword_a0c |= mask as u32;
    note(calls, 0x4103E0, &[this]);
    hook(0x4103E0, &[this]);
    if mode_7c4cd4 == 0 || mode_7c4cd4 == 2 {
        for (i, lane) in lanes.iter_mut().enumerate() {
            if mask & (1 << i) != 0 {
                if !(*lane >= 0.8) {
                    *lane = 0.8;
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0048C220 - forty-widget positioning and visibility flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub48c220Widget {
    pub x: i16,
    pub y: i16,
    pub flags: u8,
}

/// `sub_48C220`: for all 40 table slots look up the widget (by the table name
/// pointers off_5B7C94); when found add 0x114/0x8A to the two signed 16-bit
/// coordinates.  `mode = (dword_7C4BEC == 1)` then chooses the 48C800 or
/// 48C330 mode callback.  The second pass sets bit 7 on every found widget
/// unless `dword_728C24[i] == 1`, which clears it.  Returns 0.
pub fn sub_48c220_upgrade(
    mode_is_one: bool,
    coords_x: &[i16; 40],
    coords_y: &[i16; 40],
    selector: &[i32; 40],
    widgets: &mut [Option<Sub48c220Widget>; 40],
    calls: &mut Vec<RetailCall>,
    hook: &mut RetailHook<'_>,
) -> i32 {
    for (i, widget) in widgets.iter_mut().enumerate() {
        if let Some(w) = widget {
            w.x = coords_x[i].wrapping_add(0x114);
            w.y = coords_y[i].wrapping_add(0x8A);
        }
    }
    let target = if mode_is_one { 0x48C800 } else { 0x48C330 };
    note(calls, target, &[]);
    hook(target, &[]);
    for (i, widget) in widgets.iter_mut().enumerate() {
        if let Some(w) = widget {
            if selector[i] == 1 {
                w.flags &= 0x7F;
            } else {
                w.flags |= 0x80;
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00489B80 - index buffer rebuild and optional sort pipeline
// ---------------------------------------------------------------------------

/// `sub_489B80`: calls 489520, 488450, 488490 in that order; fills
/// `buffer[i] = i` for every `i < sub_487C50(this)` (the count hook is
/// re-invoked once per iteration, including the terminating comparison);
/// when `field_8c != -2`, stores `this` in `dword_728B0C`, keeps the final
/// count, sorts the prefix through `qsort_(buffer, count, 4, 0x489980)` and
/// runs 488390, 4883E0, 489550 and 489580(this, edx, ebx).  Always returns 1.
pub fn sub_489b80_upgrade(
    this: i64,
    field_8c: i32,
    buffer: &mut [u32],
    global_728b0c: &mut i64,
    sort: impl FnOnce(&mut [u32]),
    calls: &mut Vec<RetailCall>,
    hook: &mut RetailHook<'_>,
) -> i32 {
    note(calls, 0x489520, &[this]);
    let v10 = hook(0x489520, &[this]) as i32;
    note(calls, 0x488450, &[this, v10 as i64]);
    let vc = hook(0x488450, &[this, v10 as i64]) as i32;
    note(calls, 0x488490, &[this, vc as i64]);
    let v4 = hook(0x488490, &[this, vc as i64]) as i32;
    let mut i = 0usize;
    loop {
        note(calls, 0x487C50, &[this]);
        let count = hook(0x487C50, &[this]) as i32;
        if count <= i as i32 {
            break;
        }
        buffer[i] = i as u32;
        i += 1;
    }
    if field_8c != -2 {
        *global_728b0c = this;
        note(calls, 0x487C50, &[this]);
        let count = hook(0x487C50, &[this]) as usize;
        sort(&mut buffer[..count]);
        note(calls, 0x488390, &[this, v4 as i64]);
        let vc2 = hook(0x488390, &[this, v4 as i64]) as i32;
        note(calls, 0x4883E0, &[this, vc2 as i64]);
        let v10b = hook(0x4883E0, &[this, vc2 as i64]) as i32;
        note(calls, 0x489550, &[this]);
        let vb = hook(0x489550, &[this]);
        note(calls, 0x489580, &[this, v10b as i64, vb]);
        hook(0x489580, &[this, v10b as i64, vb]);
    }
    1
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "{a} != {b}");
    }

    #[test]
    fn retail_align_upgrade28_sub_4380e0_angle_and_matrix_order() {
        assert_eq!(sub_4380e0_angle(16384, 8192, 32768), -0.40625);
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        // a1=65536 => v8=1, a2=0 => v18=0, a3=0 => vc=0, so the angle is
        // 0 and only the input matrix survives the two identity rotations.
        assert_eq!(sub_4380e0_upgrade(65536, 0, 0, identity), identity);
        // a1=a2=65536 => v8=v18=1, a3=0 => angle -1 (exact bits).
        let got = sub_4380e0_upgrade(65536, 65536, 0, identity);
        let expected = retail_rotation_y_inverse(-1.0);
        for i in 0..9 {
            assert_eq!(got[i].to_bits(), expected[i].to_bits(), "negative one {i}");
        }
        // a3=0 makes the right rotation exactly identity; a1=a2=0.5 gives
        // angle = -(a2*unit)*(a1*unit) = -0.25.
        let got = sub_4380e0_upgrade(32768, 32768, 0, identity);
        let expected = retail_rotation_y_inverse(-0.25);
        for i in 0..9 {
            assert_eq!(got[i].to_bits(), expected[i].to_bits(), "entry {i}");
        }
        let input = [0.5, 0.25, -0.5, 0.125, 1.5, 0.75, -0.25, 0.375, 2.0];
        let got = sub_4380e0_upgrade(16384, 8192, 32768, input);
        let left = retail_rotation_y_inverse(-0.40625);
        let right = retail_rotation_y_inverse(32768.0);
        let expected = retail_mat3_mul(retail_mat3_mul(left, input), right);
        for i in 0..9 {
            assert_close(got[i], expected[i], 1e-5);
        }
        // Swapping the two rotations produces a different matrix here.
        let other = retail_mat3_mul(retail_mat3_mul(right, input), left);
        assert!(expected
            .iter()
            .zip(other.iter())
            .any(|(a, b)| (a - b).abs() > 1e-3));
        // With a3 != 0 the right rotation uses the raw float value of a3,
        // not a3*unit: 16384.0 turns with identity input.
        let got = sub_4380e0_upgrade(0, 0, 16384, identity);
        let expected = retail_mat3_mul(
            retail_rotation_y_inverse(-0.25),
            retail_rotation_y_inverse(16384.0),
        );
        let _ = got;
        let got = sub_4380e0_upgrade(0, 0, 16384, identity);
        for i in 0..9 {
            assert_close(got[i], expected[i], 1e-4);
        }
    }

    #[test]
    fn retail_align_upgrade28_sub_4381a0_single_axis_composition() {
        let got = sub_4381a0_upgrade(0, 0);
        let rx = retail_rotation_x_inverse(0.25);
        for i in 0..9 {
            assert_eq!(got[i].to_bits(), rx[i].to_bits(), "identity-y entry {i}");
        }
        let got = sub_4381a0_upgrade(65536, 0);
        let expected = retail_mat3_mul(retail_rotation_y_inverse(-1.0), rx);
        for i in 0..9 {
            assert_eq!(got[i].to_bits(), expected[i].to_bits(), "x entry {i}");
        }
        let got = sub_4381a0_upgrade(0, 65536);
        let expected = retail_mat3_mul(rx, retail_rotation_y_inverse(1.0));
        for i in 0..9 {
            assert_eq!(got[i].to_bits(), expected[i].to_bits(), "y entry {i}");
        }
        // Composition order is observable: x then y differs from y then x.
        assert_ne!(sub_4381a0_upgrade(32768, 0), sub_4381a0_upgrade(0, 32768));
    }

    #[test]
    fn retail_align_upgrade28_sub_401cd0_ratio_bias_and_shift() {
        let mut st = Sub401cd0State {
            field208: 0,
            vec_148: [1.0, 2.0, 3.0],
            pos_8: [10.0, 20.0, 30.0],
            scalar_94: 0.5,
            ..Default::default()
        };
        sub_401cd0_upgrade(&mut st, false);
        // field208=0 -> 512/1024+0.5 = 1.0; plus bias 0.2 -> 1.2.
        let expected = retail_rotation_y_inverse(1.2);
        for i in 0..9 {
            assert_eq!(st.matrix_93c[i].to_bits(), expected[i].to_bits(), "{i}");
        }
        assert_eq!(st.out_960, [8.0, 15.5, 24.0]);
        assert_eq!(st.field208, 0);

        let mut st = Sub401cd0State {
            field208: 1024,
            vec_148: [1.0, 2.0, 3.0],
            pos_8: [10.0, 20.0, 30.0],
            scalar_94: -1.0,
            ..Default::default()
        };
        sub_401cd0_upgrade(&mut st, true);
        // 1024 * 0.0009765597544364305 = 1.0000 (double), bias -0.2.
        let ratio = (1024.0 * SUB_401CD0_RATIO) as f32;
        let expected = retail_rotation_y_inverse(ratio - 0.2);
        for i in 0..9 {
            assert_eq!(st.matrix_93c[i].to_bits(), expected[i].to_bits(), "{i}");
        }
        // reverse -> scale -2: pos - (-2*vec) => [12,24,36], then -scalar(-1).
        assert_eq!(st.out_960[0], 12.0);
        assert_eq!(st.out_960[1], 25.0);
        assert_eq!(st.out_960[2], 36.0);

        // Non-positive source uses (v+512)/1024 + 0.5; v=-512 -> 0.5.
        let mut st = Sub401cd0State {
            field208: -512,
            ..Default::default()
        };
        sub_401cd0_upgrade(&mut st, false);
        let expected = retail_rotation_y_inverse(0.5 + 0.2);
        for i in 0..9 {
            assert_eq!(st.matrix_93c[i].to_bits(), expected[i].to_bits(), "{i}");
        }
    }

    #[test]
    fn retail_align_upgrade28_sub_413da0_modes_and_random_ladder() {
        let script = |values: Vec<u32>| {
            let mut it = values.into_iter();
            move || it.next().unwrap_or(0)
        };
        // mode 0 seed (3, 11); a2!=0, a1!=0, roll>50 emits the seed then 10.
        assert_eq!(
            sub_413da0_upgrade(0, 5, true, (0, 0), script(vec![51])),
            vec![3, 10]
        );
        // roll exactly 50 is not >50, and a1==0 also suppresses the seed.
        assert_eq!(
            sub_413da0_upgrade(0, 5, true, (0, 0), script(vec![50])),
            vec![10]
        );
        assert_eq!(
            sub_413da0_upgrade(0, 0, true, (0, 0), script(vec![51])),
            vec![10]
        );
        // mode 1 seed (4, 12); roll is reduced modulo 100 first.
        assert_eq!(
            sub_413da0_upgrade(1, 5, true, (0, 0), script(vec![151])),
            vec![4, 10]
        );
        // mode >1 reads the uninitialised pair supplied by the caller.
        assert_eq!(
            sub_413da0_upgrade(2, 5, true, (7, 8), script(vec![51])),
            vec![7, 10]
        );
        // a2==0: first roll >50 returns the v13 seed alone.
        assert_eq!(
            sub_413da0_upgrade(0, 5, false, (0, 0), script(vec![51])),
            vec![11]
        );
        assert_eq!(
            sub_413da0_upgrade(1, 5, false, (0, 0), script(vec![51])),
            vec![12]
        );
        // a2==0 with first roll <=50 and second >50 emits v12 then 13.
        assert_eq!(
            sub_413da0_upgrade(0, 5, false, (0, 0), script(vec![50, 51])),
            vec![3, 13]
        );
        assert_eq!(
            sub_413da0_upgrade(0, 5, false, (0, 0), script(vec![50, 50])),
            vec![13]
        );
    }

    #[test]
    fn retail_align_upgrade28_sub_424a70_interval_remainders_and_arguments() {
        let mut emitted = Vec::new();
        let ret = sub_424a70_upgrade(
            652,
            0,
            0,
            7,
            0xAA,
            || 0,
            |a, b, c, d, e| {
                emitted.push((a, b, c, d, e));
                0x55
            },
        );
        assert_eq!(ret, (8, Some(0)));
        assert!(emitted.is_empty());

        // 651 and 946 are just outside the 652..=945 interval.
        let mut called = false;
        for f in [651, 946] {
            let r = sub_424a70_upgrade(
                f,
                0,
                0,
                0,
                0,
                || 0,
                |_, _, _, _, _| {
                    called = true;
                    0
                },
            );
            assert_eq!(r, (1, None));
        }
        assert!(!called);

        // 3990 is not in the top-of-interval band; 3991 is.
        let r = sub_424a70_upgrade(
            945,
            0,
            0,
            0,
            0,
            || 3990,
            |_, _, _, _, _| {
                called = true;
                0
            },
        );
        assert_eq!(r, (1, Some(0)));
        assert!(!called);

        let mut draws = vec![3991u32, 0x40 | 3, 0x40 | 5, 7].into_iter();
        let mut emitted = Vec::new();
        let r = sub_424a70_upgrade(
            700,
            0,
            0,
            0,
            0xAB,
            || draws.next().unwrap(),
            |a, b, c, d, e| {
                emitted.push((a, b, c, d, e));
                0x77
            },
        );
        assert_eq!(r, (1, Some(0x77)));
        assert_eq!(emitted, vec![(0xAB, 7, 69, 3, 67)]);

        // mode 1: a3 != 0 -> 0xc000, a3 == 0 -> 0x3fff, no fourth roll.
        for (a3, expect) in [(1, 0xC000), (0, 0x3FFF)] {
            let mut draws = vec![3999u32, 0, 1].into_iter();
            let mut got = None;
            let r = sub_424a70_upgrade(
                652,
                1,
                a3,
                0,
                0,
                || draws.next().unwrap(),
                |_, edx, _, d, _| {
                    got = Some((edx, d));
                    9
                },
            );
            assert_eq!(r, (1, Some(9)));
            assert_eq!(got, Some((expect, 3)));
        }
    }

    #[test]
    fn retail_align_upgrade28_sub_40fd90_route_sequences_and_global_scaling() {
        let mut calls = Vec::new();
        let mut hook = |t: u32, a: &[i64]| -> i64 {
            if !a.is_empty() && t != 0x40FE70 {
                assert_eq!(a[0], 0x1234);
            }
            i64::from(t) + 0x1000
        };
        let mut global = 1.5f32;
        // word420 != 0 -> pointer return, no calls, no multiply.
        let r = sub_40fd90_upgrade(
            1,
            0,
            0,
            0,
            20.0,
            0,
            &mut global,
            0x1234,
            &mut calls,
            &mut hook,
        );
        assert_eq!(r, Sub40fd90Return::Pointer);
        assert!(calls.is_empty());
        assert_eq!(global, 1.5);

        // field68 bits just below 0.3 (0x3e99999a) -> the low-speed helper.
        let r = sub_40fd90_upgrade(
            0,
            0x3E99_9999,
            0,
            0,
            20.0,
            0,
            &mut global,
            0x1234,
            &mut calls,
            &mut hook,
        );
        assert_eq!(r, Sub40fd90Return::Value(0x4F39C0 + 0x1000));
        assert_eq!(
            calls,
            vec![RetailCall {
                target: 0x4F39C0,
                args: vec![]
            }]
        );

        calls.clear();
        let r = sub_40fd90_upgrade(
            0,
            0x3E99_999A,
            1,
            0,
            20.0,
            0,
            &mut global,
            0x1234,
            &mut calls,
            &mut hook,
        );
        assert_eq!(r, Sub40fd90Return::Value(0x40D2E0 + 0x1000));
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(targets, vec![0x40E340, 0x40D2E0]);

        // Slow path, field834 == 1 -> EBA0 branch.
        calls.clear();
        let b = [1.0, 2.0, 3.0];
        let _ = b;
        let r = sub_40fd90_upgrade(
            0,
            0x3E99_999A,
            0,
            1,
            20.0,
            0,
            &mut global,
            0x1234,
            &mut calls,
            &mut hook,
        );
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(
            targets,
            vec![0x40FE70, 0x40D2E0, 0x40D080, 0x40DFA0, 0x40EBA0, 0x40E0A0]
        );
        assert_eq!(calls[0].args, vec![0x3E4C_CCCD]);
        assert_eq!(r, Sub40fd90Return::Value(0x40E0A0 + 0x1000));
        assert_eq!(global, 1.5);

        // Else path with field804 == 0x428f0cb3 multiplies the global by 4.
        calls.clear();
        let r = sub_40fd90_upgrade(
            0,
            0x3E99_999A,
            0,
            0,
            20.0,
            0x428F_0CB3,
            &mut global,
            0x1234,
            &mut calls,
            &mut hook,
        );
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(
            targets,
            vec![0x40FE70, 0x40D2E0, 0x40D080, 0x40DFA0, 0x40E610, 0x40E0A0]
        );
        assert_eq!(global, 6.0);
        assert_eq!(r, Sub40fd90Return::Value(0x40E0A0 + 0x1000));
        // Exact lower than 13.4109 switches to EBA0 even with 834 != 1.
        calls.clear();
        let r = sub_40fd90_upgrade(
            0,
            0x3E99_999A,
            0,
            0,
            13.42,
            0x428F_0CB3,
            &mut global,
            0x1234,
            &mut calls,
            &mut hook,
        );
        assert_eq!(global, 24.0);
        assert_eq!(r, Sub40fd90Return::Value(0x40E0A0 + 0x1000));
        calls.clear();
        let r = sub_40fd90_upgrade(
            0,
            0x3E99_999A,
            0,
            0,
            13.41,
            0,
            &mut global,
            0x1234,
            &mut calls,
            &mut hook,
        );
        assert_eq!(global, 24.0);
        assert_eq!(r, Sub40fd90Return::Value(0x40E0A0 + 0x1000));
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert!(targets.contains(&0x40EBA0));
        assert!(!targets.contains(&0x40E610));
    }

    #[test]
    fn retail_align_upgrade28_sub_4684a0_baseline_branch_and_cap() {
        let mut rec = Sub4684a0Record {
            name: b"old".to_vec(),
            baseline: -1,
        };
        let mut selector = 0x1234;
        sub_4684a0_upgrade(&mut rec, b"new-name", 2, 4, true, 3, 7, &mut selector);
        assert_eq!(rec.name, b"new-");
        assert_eq!(rec.baseline, 18); // 3*2 + 7 + 5
        assert_eq!(selector, 0);

        // a2 <= 0 takes 255; huge result is capped to 240.
        let mut rec2 = Sub4684a0Record {
            name: b"keep".to_vec(),
            baseline: 77,
        };
        let mut selector = 9;
        sub_4684a0_upgrade(&mut rec2, b"ignored", 0, 5, false, 3, 7, &mut selector);
        assert_eq!(rec2.name, b"keep");
        assert_eq!(rec2.baseline, 240);
        assert_eq!(selector, 0);

        // Negative glyph width uses the signed 16-bit width from sub_49F240.
        let mut rec3 = Sub4684a0Record {
            name: vec![],
            baseline: 0,
        };
        let mut selector = 0;
        sub_4684a0_upgrade(&mut rec3, b"", 3, 0, true, -2, 20, &mut selector);
        assert_eq!(rec3.name, Vec::<u8>::new());
        assert_eq!(rec3.baseline, 19); // -6 + 20 + 5
        assert_eq!(rec3.baseline, 19);

        // 210 does not trip the >240 cap.
        let mut rec4 = Sub4684a0Record {
            name: vec![],
            baseline: 0,
        };
        sub_4684a0_upgrade(&mut rec4, b"", 5, 0, false, 40, 5, &mut 0);
        assert_eq!(rec4.baseline, 210);

        // strncpy semantics: shorter source is zero padded to a3.
        let mut rec5 = Sub4684a0Record {
            name: vec![],
            baseline: 0,
        };
        sub_4684a0_upgrade(&mut rec5, b"ab", 1, 5, true, 1, 1, &mut 0);
        assert_eq!(rec5.name, b"ab\0\0\0");
    }

    #[test]
    fn retail_align_upgrade28_sub_47cf40_lookup_ticks_and_reset() {
        let mut begin = Vec::new();
        let mut ticks = 0usize;
        let mut resets = 0usize;
        let record = [7u8; 20];
        let ret = sub_47cf40_upgrade(
            true,
            "abc",
            "xyz",
            &record,
            |a, b| begin.push((a, b)),
            || ticks += 1,
            |r| {
                assert_eq!(r, &record);
                false
            },
            || resets += 1,
        );
        assert_eq!(ret, 0);
        assert_eq!(begin, vec![(0x216, 0)]);
        assert_eq!(ticks, 15);
        assert_eq!(resets, 0);

        begin.clear();
        ticks = 0;
        resets = 0;
        let ret = sub_47cf40_upgrade(
            true,
            "abc",
            "xyz",
            &record,
            |a, b| begin.push((a, b)),
            || ticks += 1,
            |_| true,
            || resets += 1,
        );
        assert_eq!(ret, 5);
        assert_eq!(ticks, 16);
        assert_eq!(resets, 1);

        // Equal names / closed gate return 0 without any callbacks.
        let none = std::cell::Cell::new(0usize);
        let bump = || none.set(none.get() + 1);
        assert_eq!(
            sub_47cf40_upgrade(
                true,
                "same",
                "same",
                &record,
                |_, _| bump(),
                || bump(),
                |_| {
                    bump();
                    true
                },
                || bump()
            ),
            0
        );
        assert_eq!(
            sub_47cf40_upgrade(
                false,
                "a",
                "b",
                &record,
                |_, _| bump(),
                || bump(),
                |_| {
                    bump();
                    true
                },
                || bump()
            ),
            0
        );
        assert_eq!(none.get(), 0);
    }

    #[test]
    fn retail_align_upgrade28_sub_42ec20_slot_branches() {
        let mut st = Sub42ec20State::default();
        let mut never = || -> u32 { panic!("rng must not be drawn") };
        assert_eq!(
            sub_42ec20_upgrade(&mut st, true, 2, &mut never),
            Some(0x42EA40)
        );
        assert!(st.active);
        assert_eq!((st.state, st.timer68, st.timer50), (1, -1, 0));
        // Already active: no state change and no helper.
        assert_eq!(sub_42ec20_upgrade(&mut st, false, 2, &mut never), None);
        assert_eq!((st.state, st.timer68, st.timer50), (1, -1, 0));

        for mode in [0, 1, 4, 5] {
            let mut s = Sub42ec20State::default();
            assert_eq!(
                sub_42ec20_upgrade(&mut s, false, mode, &mut never),
                Some(0x42EAF0),
                "mode {mode}"
            );
            assert_eq!((s.state, s.timer68, s.timer50), (1, -1, 0));
        }
        for mode in [2, 3, 6, -1] {
            let mut s = Sub42ec20State::default();
            let mut draws = vec![51u32, 59].into_iter();
            assert_eq!(
                sub_42ec20_upgrade(&mut s, false, mode, || draws.next().unwrap()),
                Some(0x42E9C0)
            );
            assert_eq!((s.state, s.timer68, s.timer50), (1, 179, 0));

            let mut s = Sub42ec20State::default();
            let mut draws = vec![50u32, 119].into_iter();
            assert_eq!(
                sub_42ec20_upgrade(&mut s, false, mode, || draws.next().unwrap()),
                Some(0x42E8C0)
            );
            assert_eq!((s.state, s.timer68, s.timer50), (0, 0, 359));
        }
    }

    #[test]
    fn retail_align_upgrade28_sub_4302a0_setup_and_flare_loads() {
        let this = 0x1000;
        let mut st = Sub4302a0State::default();
        let mut calls = Vec::new();
        let mut loads = 0u32;
        let mut hook = |t: u32, a: &[i64]| -> i64 {
            match t {
                0x4FC9D0 => 0xAAAA,
                0x548540 => {
                    loads += 1;
                    let _ = a;
                    if loads == 1 {
                        0x101
                    } else {
                        0x202
                    }
                }
                0x439350 => 0x77,
                _ => 0,
            }
        };
        let mut art = 0i64;
        let mut fce = 0i64;
        let ret = sub_4302a0_upgrade(
            &mut st, 1000, 7, 10.0, 20, 99, &mut art, &mut fce, this, &mut calls, &mut hook,
        );
        assert_eq!(ret, 0x77);
        assert_eq!((art, fce), (0x101, 0x202));
        assert_eq!(st.alpha, 0);
        assert_eq!(st.expiry_tick, 101000);
        assert_eq!(st.scale, 1.0);
        assert_eq!(st.matrix, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        assert_eq!((st.owner, st.field34, st.field98), (7, 20, 0x202));
        assert_eq!(st.field30, 10.0_f32 + 0.2);
        assert_eq!(st.field44, st.field30);
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(
            targets,
            vec![0x4FC9D0, 0x548540, 0x4FC9D0, 0x548540, 0x4EF280, 0x4EF730, 0x439350]
        );
        assert_eq!(calls[5].args, vec![0x202, 0x101]);
        assert_eq!(calls[6].args, vec![99, this + 0x48]);
        assert_eq!(calls[1].args, vec![0xAAAA, 0x10]);
        assert_eq!(calls[3].args, vec![0xAAAA, 0x20]);

        // Preloaded handles skip the whole loader block.
        calls.clear();
        let mut st = Sub4302a0State::default();
        let mut art = 0x444i64;
        let mut fce = 0x555i64;
        let ret = sub_4302a0_upgrade(
            &mut st, 5, 1, 0.0, 2, 3, &mut art, &mut fce, this, &mut calls, &mut hook,
        );
        assert_eq!(ret, 0x77);
        assert_eq!(st.field98, 0x555);
        assert_eq!(st.expiry_tick, 0x186A5);
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(targets, vec![0x439350]);
        assert_eq!(st.field30, 0.2);
    }

    #[test]
    fn retail_align_upgrade28_sub_460de0_wrap_and_zero_axis_branch() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let out = sub_460de0_upgrade(identity, 0.0);
        assert_close(out[0], -0.25, 1e-6);
        assert_close(out[1], -0.25, 1e-6);

        // Quarter-turn y rotation has sin == 1, so 1 - t*t == 0 and the
        // zero-remainder branch writes (-mat[5], mat[4], 0, 1).
        let ry = nfs4_engine::retail_math::retail_rotation_y(0.25);
        let out = sub_460de0_upgrade(ry, 0.0);
        assert_close(out[0], -0.25, 1e-6);
        assert_close(out[1], -0.25, 1e-6);

        // a2=0.25 -> w = -0.25 + 1 = 0.75.  Compute the expected pair from
        // the same instruction-level formulas and verify it is not the
        // no-wrap value.
        let m = [0.6, 0.2, 0.3, -0.1, 0.8, 0.4, 0.5, 0.7, 0.9];
        let out = sub_460de0_upgrade(m, 0.25);
        let rotated = retail_mat3_mul(m, retail_rotation_y_inverse(0.75));
        let t = rotated[6];
        let root = f64::from(1.0_f32 - t * t).sqrt() as f32;
        let (a, b, c, d) = if root.to_bits() != 0 {
            let inv = 1.0 / root;
            (
                rotated[7] * inv,
                rotated[8] * inv,
                rotated[3] * inv,
                rotated[0] * inv,
            )
        } else {
            (-rotated[5], rotated[4], 0.0, 1.0)
        };
        let exp0 = -(((b as f64).atan2(a as f64)) * SUB_460DE0_TURN) as f32;
        let exp1 = -(((d as f64).atan2(c as f64)) * SUB_460DE0_TURN) as f32;
        assert_close(out[0], exp0, 1e-5);
        assert_close(out[1], exp1, 1e-5);
        let no_wrap = sub_460de0_upgrade(m, 0.0);
        assert!((out[0] - no_wrap[0]).abs() > 1e-4 || (out[1] - no_wrap[1]).abs() > 1e-4);
    }

    #[test]
    fn retail_align_upgrade28_sub_43be50_gate_ladder_and_matrix_copy() {
        fn input() -> Sub43be50Input {
            Sub43be50Input {
                this: 0x555,
                vec_a1_5: [1.5, -2.5, 3.5],
                field_cc: 0,
                field_d0: 0,
                field_e4: 0,
                field_7c: 42,
                edge: [4.0, 5.0, 6.0],
                field128: 0.25,
                raw_matrix: [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9],
                object_52_ptr: 0x888,
            }
        }
        let mut hook = |t: u32, _a: &[i64]| -> i64 { i64::from(t) };
        // Quiet path: only the two 43AEA0 calls and the 0x24-byte copy.
        let mut calls = Vec::new();
        let mut a2 = [9.0f32; 9];
        let mut a4 = [9.0f32; 3];
        let ret = sub_43be50_upgrade(&input(), 0, 0, &mut a2, &mut a4, &mut calls, &mut hook);
        assert_eq!(ret, 0x43AEA0);
        assert_eq!(a4, [1.5, -2.5, 3.5]);
        assert_eq!(a2, input().raw_matrix);
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(targets, vec![0x43AEA0, 0x43AEA0]);

        // cc=1: the full transform ladder including the 0.5 threshold path.
        let mut calls = Vec::new();
        let mut a2 = [0.0f32; 9];
        let mut a4 = [0.0f32; 3];
        let mut i = input();
        i.field_cc = 1;
        i.field_d0 = 1;
        i.field_e4 = 1;
        sub_43be50_upgrade(&i, 1, 0x1234, &mut a2, &mut a4, &mut calls, &mut hook);
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(
            targets,
            vec![
                0x43AEA0, 0x43B700, 0x43B820, 0x43B500, 0x43B390, 0x43B940, 0x43B0E0, 0x43BB50,
                0x43A8A0, 0x43AEA0
            ]
        );
        let b500 = calls.iter().find(|c| c.target == 0x43B500).unwrap();
        assert_eq!(
            &b500.args[2..],
            &[
                f32::to_bits(4.0) as i64,
                f32::to_bits(5.0) as i64,
                f32::to_bits(6.0) as i64
            ]
        );
        let b0e0 = calls.iter().find(|c| c.target == 0x43B0E0).unwrap();
        assert_eq!(b0e0.args, vec![SUB_43BE50_A4_PTR, 42, 0x1234]);
        // a3==1 uses sub_43A8A0 and leaves a2 untouched.
        assert_eq!(a2, [0.0f32; 9]);

        // cc=2 with field128 >= 0.5 skips 43B940.
        let mut calls = Vec::new();
        let mut a2 = [0.0f32; 9];
        let mut a4 = [0.0f32; 3];
        let mut i = input();
        i.field_cc = 2;
        i.field128 = 0.5;
        sub_43be50_upgrade(&i, 0, 0, &mut a2, &mut a4, &mut calls, &mut hook);
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(
            targets,
            vec![0x43AEA0, 0x43B700, 0x43B820, 0x43B500, 0x43B390, 0x43AEA0]
        );
        // cc=2 with field128 < 0.5 still calls 43B940.
        let mut calls = Vec::new();
        let mut i = input();
        i.field_cc = 2;
        i.field128 = 0.49;
        sub_43be50_upgrade(&i, 0, 0, &mut a2, &mut a4, &mut calls, &mut hook);
        assert!(calls.iter().any(|c| c.target == 0x43B940));
    }

    #[test]
    fn retail_align_upgrade28_sub_4a7780_sync_change_and_duplicate_suppression() {
        let this = 0x7000;
        let mut st = Sub4a7780State {
            field64: 1,
            field68: 2,
            word5c: 0,
            word7a: 0xBEEF,
            field18_ptr: 0x111,
            field74_first: 0x222,
            field5a: 0x000A_000B,
        };
        let mut calls = Vec::new();
        let mut writes = Vec::new();
        let mut hook = |t: u32, _a: &[i64]| -> i64 {
            match t {
                0x47ED80 => 0,
                0x4A7A60 => 0xCAFE,
                0x492550 => 0x9000,
                0x47EE80 => 0xBEEF,
                _ => 0,
            }
        };
        let ret = sub_4a7780_upgrade(&mut st, 0x333, this, &mut writes, &mut calls, &mut hook);
        assert_eq!(ret, 0xBEEF);
        assert_eq!(st.field64, 2);
        assert_eq!(st.word7a, 0);
        assert_eq!(writes, vec![(0xBEEF, 0x106, 1)]);
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(
            targets,
            vec![0x47ED80, 0x4731F0, 0x4A7A60, 0x492550, 0x47EE80]
        );
        assert_eq!(calls[0].args, vec![0x111, SUB_4A7780_RNET_ID, 0x333]);
        assert_eq!(calls[1].args, vec![0x222, 10, 2]);
        assert_eq!(calls[4].args, vec![0x9000, SUB_4A7780_NAME_P1]);

        // RNET name match suppresses the flag publish even though the state
        // values still synchronise.
        let mut st = Sub4a7780State {
            field64: 3,
            field68: 4,
            word5c: 1,
            word7a: 0x77,
            field18_ptr: 0,
            field74_first: 0,
            field5a: 0,
        };
        calls.clear();
        writes.clear();
        let mut hook_rnet = |t: u32, _a: &[i64]| -> i64 {
            match t {
                0x47ED80 => 1,
                0x4A7A60 => 0x1111,
                _ => 0,
            }
        };
        let ret = sub_4a7780_upgrade(&mut st, 0, this, &mut writes, &mut calls, &mut hook_rnet);
        assert_eq!(ret, 0x1111);
        assert_eq!((st.field64, st.word7a), (4, 0));
        assert!(writes.is_empty());
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(targets, vec![0x47ED80, 0x4731F0, 0x4A7A60]);

        // word5c=1 uses the P2 name; word5c=2 publishes nothing.
        let mut st = Sub4a7780State {
            field64: 5,
            field68: 6,
            word5c: 1,
            word7a: 0,
            field18_ptr: 0,
            field74_first: 0,
            field5a: 0,
        };
        writes.clear();
        calls.clear();
        let mut hook_p2 = |t: u32, _a: &[i64]| -> i64 {
            match t {
                0x47ED80 => 0,
                0x4A7A60 => 0,
                0x492550 => 0x51,
                0x47EE80 => 0x52,
                _ => 0,
            }
        };
        let ret = sub_4a7780_upgrade(&mut st, 0, this, &mut writes, &mut calls, &mut hook_p2);
        assert_eq!(ret, 0x52);
        assert_eq!(writes, vec![(0x52, 0x106, 1)]);
        let last = calls.last().unwrap();
        assert_eq!(
            (last.target, &last.args[..]),
            (0x47EE80, &[0x51, SUB_4A7780_NAME_P2][..])
        );
        let mut st = Sub4a7780State {
            field64: 5,
            field68: 6,
            word5c: 2,
            word7a: 0,
            field18_ptr: 0,
            field74_first: 0,
            field5a: 0,
        };
        writes.clear();
        calls.clear();
        let ret = sub_4a7780_upgrade(&mut st, 0, this, &mut writes, &mut calls, &mut hook_p2);
        assert_eq!(ret, 0);
        assert!(writes.is_empty());
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(targets, vec![0x47ED80, 0x4731F0, 0x4A7A60]);
    }

    #[test]
    fn retail_align_upgrade28_sub_4496d0_gate_and_zero_eight_clamp() {
        let mut flag = 0u8;
        let mut dword = 0u32;
        let mut lanes = [0.2f32, 1.0, 0.79, 0.8];
        let mut calls = Vec::new();
        let mut hook = |t: u32, _a: &[i64]| -> i64 {
            if t == 0x527010 {
                7
            } else {
                0
            }
        };
        let yes = sub_4496d0_upgrade(
            0.91, 0, false, true, 7, 0x99, 0, &mut flag, &mut dword, &mut lanes, 0x10, &mut calls,
            &mut hook,
        );
        assert!(yes);
        assert_eq!(flag, 1);
        assert_eq!(dword, 7);
        assert_eq!(lanes, [0.8, 1.0, 0.8, 0.8]);
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(targets, vec![0x527010, 0x526D90, 0x4103E0]);
        assert_eq!(calls[1].args, vec![0x99]);

        // field80 strictly greater than 0.9 is required.
        let mut flag = 0u8;
        let mut dword = 0u32;
        let mut lanes = [0.2f32; 4];
        let mut calls = Vec::new();
        assert!(!sub_4496d0_upgrade(
            0.9, 0, false, true, 7, 0, 0, &mut flag, &mut dword, &mut lanes, 1, &mut calls,
            &mut hook
        ));
        assert!(calls.is_empty());
        assert_eq!((flag, dword, lanes), (0, 0, [0.2; 4]));
        // word1a4, pred and mask gates short-circuit after 430450.
        for (word, pred, mask) in [(1u16, true, 7), (0, false, 7), (0, true, 0)] {
            calls.clear();
            assert!(!sub_4496d0_upgrade(
                1.0, word, false, pred, mask, 0, 0, &mut flag, &mut dword, &mut lanes, 1,
                &mut calls, &mut hook
            ));
            assert!(calls.is_empty());
        }
        calls.clear();
        let mut hook_noop = |_t: u32, _a: &[i64]| -> i64 { 0 };
        assert!(!sub_4496d0_upgrade(
            1.0,
            0,
            true,
            false,
            7,
            0,
            0,
            &mut flag,
            &mut dword,
            &mut lanes,
            1,
            &mut calls,
            &mut hook_noop
        ));
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].target, 0x430450);

        // mode != 0/2 leaves the selected lanes untouched.
        let mut lanes = [0.2f32; 4];
        let mut calls = Vec::new();
        let yes = sub_4496d0_upgrade(
            1.0, 0, false, true, 3, 0, 1, &mut flag, &mut dword, &mut lanes, 1, &mut calls,
            &mut hook,
        );
        assert!(yes);
        assert_eq!(lanes, [0.2; 4]);

        // NaN lane: unordered compare falls through to the 0.8 replacement.
        let mut lanes = [f32::NAN, 0.9, 0.0, 0.1];
        let yes = sub_4496d0_upgrade(
            1.0, 0, false, true, 0b1111, 0, 2, &mut flag, &mut dword, &mut lanes, 1, &mut calls,
            &mut hook,
        );
        assert!(yes);
        assert_eq!(lanes, [0.8, 0.9, 0.8, 0.8]);
    }

    #[test]
    fn retail_align_upgrade28_sub_48c220_forty_widget_positions_and_flags() {
        let mut xs = [0i16; 40];
        let mut ys = [0i16; 40];
        let mut selector = [0i32; 40];
        xs[0] = 100;
        ys[0] = 200;
        xs[1] = 200;
        ys[1] = -5;
        xs[39] = -10;
        ys[39] = 10;
        selector[0] = 1;
        selector[1] = 0;
        selector[39] = 2;
        let mut widgets = [None; 40];
        widgets[0] = Some(Sub48c220Widget {
            x: 0,
            y: 0,
            flags: 0,
        });
        widgets[1] = Some(Sub48c220Widget {
            x: 0,
            y: 0,
            flags: 0xFF,
        });
        widgets[39] = Some(Sub48c220Widget {
            x: 0,
            y: 0,
            flags: 1,
        });
        let mut calls = Vec::new();
        let mut hook = |_t: u32, _a: &[i64]| -> i64 { 0 };
        assert_eq!(
            sub_48c220_upgrade(
                true,
                &xs,
                &ys,
                &selector,
                &mut widgets,
                &mut calls,
                &mut hook
            ),
            0
        );
        let w0 = widgets[0].unwrap();
        assert_eq!((w0.x, w0.y, w0.flags), (376, 338, 0));
        let w1 = widgets[1].unwrap();
        assert_eq!((w1.x, w1.y, w1.flags), (476, 133, 0xFF));
        let w39 = widgets[39].unwrap();
        assert_eq!((w39.x, w39.y, w39.flags), (266, 148, 0x81));
        assert!(widgets[2].is_none());
        assert_eq!(
            calls,
            vec![RetailCall {
                target: 0x48C800,
                args: vec![]
            }]
        );

        calls.clear();
        assert_eq!(
            sub_48c220_upgrade(
                false,
                &xs,
                &ys,
                &selector,
                &mut widgets,
                &mut calls,
                &mut hook
            ),
            0
        );
        assert_eq!(
            calls,
            vec![RetailCall {
                target: 0x48C330,
                args: vec![]
            }]
        );
        // Coordinates are set again from the table (not accumulated).
        let w0 = widgets[0].unwrap();
        assert_eq!((w0.x, w0.y), (376, 338));
    }

    #[test]
    fn retail_align_upgrade28_sub_489b80_index_rebuild_and_pipeline() {
        let this = 0x3000;
        let mut hook = |t: u32, _a: &[i64]| -> i64 {
            match t {
                0x489520 => 10,
                0x488450 => 11,
                0x488490 => 12,
                0x487C50 => 3,
                0x488390 => 13,
                0x4883E0 => 14,
                0x489550 => 15,
                _ => 0,
            }
        };
        let mut buffer = [9u32; 5];
        let mut global = 0i64;
        let mut calls = Vec::new();
        let mut sorted = Vec::new();
        let ret = sub_489b80_upgrade(
            this,
            0,
            &mut buffer,
            &mut global,
            |slice| {
                sorted = slice.to_vec();
                slice.reverse();
            },
            &mut calls,
            &mut hook,
        );
        assert_eq!(ret, 1);
        assert_eq!(sorted, vec![0, 1, 2]);
        assert_eq!(&buffer[..3], &[2, 1, 0]);
        assert_eq!(buffer[3], 9);
        assert_eq!(global, this);
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(
            targets,
            vec![
                0x489520, 0x488450, 0x488490, 0x487C50, 0x487C50, 0x487C50, 0x487C50, 0x487C50,
                0x488390, 0x4883E0, 0x489550, 0x489580
            ]
        );
        assert_eq!(calls[1].args, vec![this, 10]);
        assert_eq!(calls[2].args, vec![this, 11]);
        assert_eq!(calls.last().unwrap().args, vec![this, 14, 15]);

        // field_8c == -2 stops before sorting/pipeline.
        calls.clear();
        let mut buffer = [9u32; 5];
        let mut global = 0xABCD;
        let mut sort_called = false;
        let ret = sub_489b80_upgrade(
            this,
            -2,
            &mut buffer,
            &mut global,
            |_| sort_called = true,
            &mut calls,
            &mut hook,
        );
        assert_eq!(ret, 1);
        assert!(!sort_called);
        assert_eq!(global, 0xABCD);
        assert_eq!(&buffer[..3], &[0, 1, 2]);
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(
            targets,
            vec![0x489520, 0x488450, 0x488490, 0x487C50, 0x487C50, 0x487C50, 0x487C50]
        );
        assert_eq!(buffer[3], 9);
        // A zero count performs only the single terminating count call.
        calls.clear();
        let mut buffer = [9u32; 2];
        let mut hook_zero = |t: u32, _a: &[i64]| -> i64 {
            if t == 0x487C50 {
                0
            } else {
                0
            }
        };
        sub_489b80_upgrade(
            this,
            -2,
            &mut buffer,
            &mut global,
            |_| panic!("no sort"),
            &mut calls,
            &mut hook_zero,
        );
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(targets, vec![0x489520, 0x488450, 0x488490, 0x487C50]);
    }
}
