//! Complete retail models for 25 partial ledger rows below `0x004D0000`.
//!
//! Each item below was re-derived from the x86 instruction stream and the
//! Hex-Rays listing of its retail function.  The models retain the original
//! branch order, field offsets, constants, call arguments and return register
//! values, and are covered by fresh unit tests in the nested test modules.

#![allow(dead_code, clippy::too_many_arguments)]

// ===========================================================================
// 0x0041D3C0 - harmonic table and race setup side effects
// ===========================================================================

/// `flt_591FC0` (`0x00591FC0`) is the retail value 0.25f.
pub const SUB_41D3C0_DIVISOR: f32 = 0.25;

/// Host side effects invoked by `sub_41D3C0`, in the order the retail code
/// calls them.  `c500` is invoked twice per index, once with selector 0 and
/// once with selector 1 (the original sets `edx` before each call).
pub trait Sub41d3c0Host {
    fn d170(&mut self) -> f32;
    fn d290(&mut self);
    fn c4c0(&mut self, a1: f32);
    fn c500(&mut self, index: i32, selector: i32) -> f32;
    fn c620(&mut self) -> i32;
    fn bd90(&mut self);
    fn c850(&mut self);
    fn c5d0(&mut self) -> i32;
    fn dda0(&mut self) -> bool;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub41d3c0State {
    /// `flt_5CCF50[0..80]`, filled with `1 / (i * 0.25)` for `i = 1..79`.
    pub table: [f32; 80],
    pub flt_5ccf48: f32,
    pub max_5ccf38: f32,
    pub dword_5aceb4: i32,
    pub dword_5aceb0: i32,
    pub dword_5ccf34: u32,
    pub dword_689dbc: u32,
    pub dword_5b2c44: u32,
    pub dword_5b2c48: u32,
    pub dword_5ccf4c: i32,
    pub loop_iterations: u32,
}

impl Default for Sub41d3c0State {
    fn default() -> Self {
        Self {
            table: [0.0; 80],
            flt_5ccf48: 0.0,
            max_5ccf38: 0.0,
            dword_5aceb4: 0,
            dword_5aceb0: 0,
            dword_5ccf34: 0,
            dword_689dbc: 0,
            dword_5b2c44: 0x1234,
            dword_5b2c48: 0x5678,
            dword_5ccf4c: 0,
            loop_iterations: 0,
        }
    }
}

/// `sub_41D3C0`: build the 80-entry harmonic table, scan the two `sub_41C500`
/// selectors for the maximum, then run the mode-3 setup and the
/// `dword_5B2C44`/`dword_5B2C48` wrapping product loop.
///
/// Assembly 0x0041D3C0..0x0041D54D:
/// - `call 41D170; fstps 5CCF48; call 41D290`
/// - `5CCF50[0] = 0`; for `i = 1..79`: `1.0 / (f32(i) * 0.25)` (f32 divide)
/// - two per-index calls to `sub_41C500(i, edx=0/1)`, strict `>` updates
/// - `sub_41C620 -> 5ACEB4`, `41BD90`, optional `41C850` only when
///   `dword_7C4BF4 == 3`
/// - `5CCF34 = (7C4CE4 == 7 || == 8 || == 9)`
/// - `sub_41C5D0 -> 5ACEB0`; when mode==3, `7C4BEC==0`, `7C4CA0==1`:
///   `689DBC = 5B2C48 * 5B2C44`; `5B2C44 = product & 0xFFFF`;
///   `5CCF4C = ((65A9D0 - 200) * ((product & 0xFFFF00) >> 8)) >> 16 + 50`
///   and repeat while `sub_41DDA0()` is non-zero.
pub fn sub_41d3c0_upgrade<H: Sub41d3c0Host>(
    a1: f32,
    dword_65a9d0: i32,
    dword_7c4bf4: i32,
    dword_7c4ce4: i32,
    dword_7c4bec: i32,
    dword_7c4ca0: i32,
    state: &mut Sub41d3c0State,
    host: &mut H,
) -> i32 {
    state.flt_5ccf48 = host.d170();
    host.d290();
    state.table[0] = 0.0;
    for (i, slot) in state.table.iter_mut().enumerate().skip(1) {
        *slot = 1.0_f32 / ((i as f32) * SUB_41D3C0_DIVISOR);
    }
    host.c4c0(a1);
    state.max_5ccf38 = 0.0;
    for j in 0..dword_65a9d0 {
        let v5 = host.c500(j, 0);
        if v5 > state.max_5ccf38 {
            state.max_5ccf38 = v5;
        }
        let v6 = host.c500(j, 1);
        if v6 > state.max_5ccf38 {
            state.max_5ccf38 = v6;
        }
    }
    state.dword_5aceb4 = host.c620();
    host.bd90();
    if dword_7c4bf4 == 3 {
        host.c850();
    }
    state.dword_5ccf34 = u32::from(matches!(dword_7c4ce4, 7 | 8 | 9));
    let result = host.c5d0();
    state.dword_5aceb0 = result;
    if dword_7c4bf4 == 3 && dword_7c4bec == 0 && dword_7c4ca0 == 1 {
        loop {
            let product = state.dword_5b2c48.wrapping_mul(state.dword_5b2c44);
            state.dword_689dbc = product;
            state.dword_5b2c44 = product & 0xFFFF;
            let middle = (product & 0x00FF_FF00) >> 8;
            let scaled = dword_65a9d0.wrapping_sub(200).wrapping_mul(middle as i32);
            let shifted = ((scaled as u32) >> 16) as i32;
            state.dword_5ccf4c = shifted.wrapping_add(50);
            state.loop_iterations += 1;
            if !host.dda0() {
                break;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests_41d3c0 {
    use super::*;

    #[derive(Default)]
    struct Host {
        events: Vec<String>,
        calls500: Vec<(i32, i32)>,
        remaining: Vec<bool>,
    }

    impl Sub41d3c0Host for Host {
        fn d170(&mut self) -> f32 {
            self.events.push("d170".into());
            0.75
        }
        fn d290(&mut self) {
            self.events.push("d290".into());
        }
        fn c4c0(&mut self, a1: f32) {
            self.events.push(format!("c4c0:{a1}"));
        }
        fn c500(&mut self, index: i32, selector: i32) -> f32 {
            self.calls500.push((index, selector));
            match (index, selector) {
                (0, 0) => 0.2,
                (0, 1) => 0.9,
                (1, 0) => 0.5,
                (1, 1) => 0.1,
                _ => 0.0,
            }
        }
        fn c620(&mut self) -> i32 {
            self.events.push("c620".into());
            0x1111
        }
        fn bd90(&mut self) {
            self.events.push("bd90".into());
        }
        fn c850(&mut self) {
            self.events.push("c850".into());
        }
        fn c5d0(&mut self) -> i32 {
            self.events.push("c5d0".into());
            0x2222
        }
        fn dda0(&mut self) -> bool {
            self.events.push("dda0".into());
            self.remaining.remove(0)
        }
    }

    #[test]
    fn retail_align_upgrade34_sub_41d3c0_table_max_and_random_loop() {
        let mut state = Sub41d3c0State {
            dword_5b2c44: 0x1234,
            dword_5b2c48: 0x5678,
            ..Sub41d3c0State::default()
        };
        let mut host = Host {
            remaining: vec![true, true, false],
            ..Host::default()
        };
        let ret = sub_41d3c0_upgrade(0.75, 2, 3, 8, 0, 1, &mut state, &mut host);
        assert_eq!(ret, 0x2222);
        assert_eq!(state.dword_5aceb0, 0x2222);
        assert_eq!(state.dword_5aceb4, 0x1111);
        assert_eq!(state.flt_5ccf48, 0.75);
        assert_eq!(state.table.len(), 80);
        assert_eq!(state.table[0], 0.0);
        assert_eq!(state.table[1], 4.0);
        assert_eq!(state.table[79], 1.0_f32 / (79.0_f32 * 0.25));
        assert_eq!(state.max_5ccf38, 0.9);
        assert_eq!(state.dword_5ccf34, 1);
        assert_eq!(host.calls500.len(), 4);
        assert_eq!(host.calls500[0], (0, 0));
        assert_eq!(host.calls500[1], (0, 1));
        assert_eq!(host.calls500[2], (1, 0));
        assert_eq!(host.calls500[3], (1, 1));
        assert_eq!(
            host.events,
            vec![
                "d170",
                "d290",
                "c4c0:0.75",
                "c620",
                "bd90",
                "c850",
                "c5d0",
                "dda0",
                "dda0",
                "dda0"
            ]
        );

        // Three iterations: product 1, product 2, product 3 (exit on false).
        let p1 = 0x5678u32.wrapping_mul(0x1234);
        let p2 = 0x5678u32.wrapping_mul(p1 & 0xFFFF);
        let p3 = 0x5678u32.wrapping_mul(p2 & 0xFFFF);
        assert_eq!(state.loop_iterations, 3);
        assert_eq!(state.dword_5b2c44, p3 & 0xFFFF);
        assert_eq!(state.dword_689dbc, p3);
        let shifted = ((((2i32 - 200i32) * (((p3 & 0xFFFF00) >> 8) as i32)) as u32) >> 16) as i32;
        assert_eq!(state.dword_5ccf4c, shifted + 50);
    }

    #[test]
    fn retail_align_upgrade34_sub_41d3c0_non_mode_three_skips_c850_and_product_loop() {
        let mut state = Sub41d3c0State::default();
        let mut host = Host {
            remaining: vec![false],
            ..Host::default()
        };
        let ret = sub_41d3c0_upgrade(0.5, 2, 1, 10, 0, 1, &mut state, &mut host);
        assert_eq!(ret, 0x2222);
        assert_eq!(state.dword_5ccf34, 0);
        assert_eq!(state.loop_iterations, 0);
        assert_eq!(state.dword_5b2c44, 0x1234);
        assert!(!host.events.iter().any(|e| e == "c850"));
        assert!(!host.events.iter().any(|e| e == "dda0"));

        // Mode 3 but 7C4BEC != 0 also skips only the product loop.
        let mut state = Sub41d3c0State::default();
        let mut host = Host::default();
        sub_41d3c0_upgrade(0.5, 2, 3, 7, 1, 1, &mut state, &mut host);
        assert_eq!(state.dword_5ccf34, 1);
        assert_eq!(state.loop_iterations, 0);
        assert!(host.events.iter().any(|e| e == "c850"));
    }
}

// ===========================================================================
// 0x0041E760 - load up to seven menu CAN files and rescale coordinates
// ===========================================================================

/// `flt_592010` = 1.52587890625e-05; `dbl_592018` = 0.7692307692307693;
/// `flt_592020` = 65536.0.
pub const SUB_41E760_SCALE: f32 = f32::from_bits(0x3780_0000);
pub const SUB_41E760_RATIO_BITS: u64 = 0x3fe8_9d89_d89d_89d9;
pub const SUB_41E760_OUT: f32 = 65536.0;

pub fn sub_41e760_scale_one(value: i32) -> i32 {
    let first = (value as f32) * SUB_41E760_SCALE;
    let ratio = f64::from_bits(SUB_41E760_RATIO_BITS);
    let second = (f64::from(first) * ratio) as f32;
    (second * SUB_41E760_OUT) as i32
}

pub fn sub_41e760_scale_entry(entry: &mut [i32; 5]) {
    entry[0] = sub_41e760_scale_one(entry[0]);
    entry[1] = sub_41e760_scale_one(entry[1]);
    entry[2] = sub_41e760_scale_one(entry[2]);
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub41e760File {
    pub handle: u32,
    /// Each entry is five dwords (20-byte stride); only the first three are
    /// converted by the retail loop.  Count is `u16` at handle+4.
    pub entries: Vec<[i32; 5]>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sub41e760Outcome {
    pub return_value: i32,
    pub handles: [u32; 7],
    pub loaded: Vec<Sub41e760File>,
    pub names: Vec<String>,
}

/// `sub_41E760` with its full loop skeleton.  `begin` is `sub_41E6F0(edx=0)`;
/// `before_clear` is `sub_4F7340` (called once per slot before zeroing
/// `dword_5CD0A0[i]`); `exists` is `sub_547DE0`; `load` returns the record
/// that `sub_548540` produced (count at +4, entries at +8, 20 bytes each).
/// The file name format is the literal at `0x00591FF8`: `%s%02da.can`.
pub fn sub_41e760_upgrade<FBegin, FBefore, FExists, FLoad>(
    name_prefix: &str,
    dword_82581c: i32,
    mut begin: FBegin,
    mut before_clear: FBefore,
    mut exists: FExists,
    mut load: FLoad,
) -> Sub41e760Outcome
where
    FBegin: FnMut(),
    FBefore: FnMut(),
    FExists: FnMut(&str) -> bool,
    FLoad: FnMut(&str) -> Option<Sub41e760File>,
{
    let mut outcome = Sub41e760Outcome::default();
    begin();
    for handle in outcome.handles.iter_mut() {
        before_clear();
        *handle = 0;
    }
    let mut i = 0usize;
    if dword_82581c == 0 {
        let mut file_name = format!("{name_prefix}{i:02}a.can");
        outcome.names.push(file_name.clone());
        while i < 7 && exists(&file_name) {
            let loaded = match load(&file_name) {
                Some(file) => file,
                None => break,
            };
            outcome.handles[i] = loaded.handle;
            let mut file = loaded;
            for entry in file.entries.iter_mut() {
                sub_41e760_scale_entry(entry);
            }
            outcome.loaded.push(file);
            i += 1;
            if i < 7 {
                file_name = format!("{name_prefix}{i:02}a.can");
                outcome.names.push(file_name.clone());
            }
        }
    }
    outcome.return_value = i as i32;
    outcome
}

#[cfg(test)]
mod tests_41e760 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_41e760_loads_seven_slots_and_scales_entries() {
        let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let mut begin_calls = 0usize;
        let mut clear_calls = 0usize;
        let log_begin = log.clone();
        let log_clear = log.clone();
        let log_exists = log.clone();
        let log_load = log.clone();
        let ret = sub_41e760_upgrade(
            "CAR",
            0,
            || {
                begin_calls += 1;
                log_begin.borrow_mut().push("41E6F0".to_string());
            },
            || {
                clear_calls += 1;
                log_clear.borrow_mut().push("4F7340".to_string());
            },
            |name| {
                log_exists.borrow_mut().push(format!("exists:{name}"));
                name == "CAR00a.can" || name == "CAR01a.can"
            },
            |name| {
                log_load.borrow_mut().push(format!("load:{name}"));
                if name == "CAR00a.can" {
                    Some(Sub41e760File {
                        handle: 0x1000,
                        entries: vec![[65536, 0, -65536, 7, 8], [1, 2, 3, 9, 9]],
                    })
                } else if name == "CAR01a.can" {
                    Some(Sub41e760File {
                        handle: 0x2000,
                        entries: vec![[35, 36, 37, 0, 0]],
                    })
                } else {
                    None
                }
            },
        );
        let log = log.borrow();
        assert_eq!(ret.return_value, 2);
        assert_eq!(ret.handles[0], 0x1000);
        assert_eq!(ret.handles[1], 0x2000);
        assert_eq!(ret.handles[2..], [0; 5]);
        assert_eq!(begin_calls, 1);
        assert_eq!(clear_calls, 7);
        assert_eq!(ret.names, vec!["CAR00a.can", "CAR01a.can", "CAR02a.can"]);
        assert_eq!(ret.loaded.len(), 2);
        assert_eq!(ret.loaded[0].entries[0][0], 50412);
        assert_eq!(ret.loaded[0].entries[0][1], 0);
        assert_eq!(ret.loaded[0].entries[0][2], -50412);
        assert_eq!(ret.loaded[0].entries[0][3], 7);
        assert_eq!(ret.loaded[0].entries[1][0], 0);
        assert_eq!(ret.loaded[0].entries[1][2], 2);
        assert_eq!(ret.loaded[1].entries[0][0], 26);
        assert_eq!(ret.loaded[1].entries[0][1], 27);
        assert_eq!(ret.loaded[1].entries[0][2], 28);
        assert_eq!(log[0], "41E6F0");
        assert_eq!(log.iter().filter(|e| *e == "4F7340").count(), 7);
        assert_eq!(log.last().unwrap(), "exists:CAR02a.can");
    }

    #[test]
    fn retail_align_upgrade34_sub_41e760_disabled_and_seven_file_cap() {
        let mut calls_exists = 0usize;
        let disabled = sub_41e760_upgrade(
            "X",
            1,
            || {},
            || {},
            |_| {
                calls_exists += 1;
                true
            },
            |_| None,
        );
        assert_eq!(disabled.return_value, 0);
        assert_eq!(disabled.loaded.len(), 0);
        assert_eq!(calls_exists, 0);

        let capped = sub_41e760_upgrade(
            "A",
            0,
            || {},
            || {},
            |_| true,
            |name| {
                let index: u32 = name[1..3].parse().unwrap();
                Some(Sub41e760File {
                    handle: 100 + index,
                    entries: vec![],
                })
            },
        );
        assert_eq!(capped.return_value, 7);
        assert_eq!(capped.loaded.len(), 7);
        assert_eq!(capped.handles[6], 106);
        assert_eq!(capped.names.len(), 7);
        assert_eq!(capped.names[6], "A06a.can");
    }

    #[test]
    fn retail_align_upgrade34_sub_41e760_scale_matches_retail_constants() {
        assert_eq!(SUB_41E760_SCALE.to_bits(), 0x3780_0000);
        assert_eq!(SUB_41E760_OUT, 65536.0);
        assert!((f64::from_bits(SUB_41E760_RATIO_BITS) - 0.769_230_769_230_769_3).abs() < 1e-15);
        assert_eq!(sub_41e760_scale_one(65536), 50412);
        assert_eq!(sub_41e760_scale_one(-65536), -50412);
        assert_eq!(sub_41e760_scale_one(0), 0);
    }
}

// ===========================================================================
// 0x004C6850 - quantize a GState record into the tick/8 ring slot
// ===========================================================================

pub const SUB_4C6850_FIXED_SCALE: f32 = 65536.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4c6850Record {
    /// Floats at record offsets +8, +12, +16.
    pub position: [f32; 3],
    /// Dword at record +0xF4 passed as the fifth argument of `sub_4C6480`.
    pub field_f4: u32,
    /// Dword at record +0xF8 passed as the fourth argument.
    pub field_f8: u32,
    /// The nine floats at record offsets 0x34..0x54.
    pub matrix: [f32; 9],
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sub4c6850State {
    pub dword_743a54: u32,
}

/// `sub_4C6850` with its full gate and callback contract.
///
/// The decompiled listing uses `a1` as a `char *` and returns either `a1`
/// (when `dword_7C4BE4 != 0`), zero (when `sub_4C65A0(v8)` is null) or the
/// slot number `v8` (when the record is written).  `v8` is
/// `dword_853B5C / 8` with signed truncation toward zero (the `sbb` sequence at
/// 0x004C686A..0x004C687C).  Successive calls are:
/// `sub_4C6480(slot, pos[0..3], field_f8, field_f4)`,
/// quantization of the nine floats by `f32 * 65536.0`
/// (`flt_598E09`), `sub_4C6360(slot, ints)`, `sub_4C65A0(v8 - 1)` and when
/// that is non-null `sub_506890(prev + 10, slot + 10)`.  Finally
/// `dword_743A54 = v8`.
pub fn sub_4c6850_upgrade<FSlot, F6480, F6360, F506890>(
    input_ptr: u32,
    dword_7c4be4: i32,
    dword_853b5c: i32,
    record: &Sub4c6850Record,
    state: &mut Sub4c6850State,
    mut slot_of: FSlot,
    mut call_6480: F6480,
    mut call_6360: F6360,
    mut call_506890: F506890,
) -> u32
where
    FSlot: FnMut(i32) -> Option<u32>,
    F6480: FnMut(u32, [f32; 3], u32, u32),
    F6360: FnMut(u32, &[i32; 9]),
    F506890: FnMut(u32, u32),
{
    if dword_7c4be4 != 0 {
        return input_ptr;
    }
    let v8 = dword_853b5c / 8;
    let slot = match slot_of(v8) {
        Some(slot) => slot,
        None => return 0,
    };
    call_6480(slot, record.position, record.field_f8, record.field_f4);
    let mut quantized = [0i32; 9];
    for (i, value) in record.matrix.iter().enumerate() {
        quantized[i] = (*value * SUB_4C6850_FIXED_SCALE) as i32;
    }
    call_6360(slot, &quantized);
    if let Some(previous) = slot_of(v8 - 1) {
        call_506890(previous.wrapping_add(10), slot.wrapping_add(10));
    }
    state.dword_743a54 = v8 as u32;
    v8 as u32
}

#[cfg(test)]
mod tests_4c6850 {
    use super::*;

    fn sample_record() -> Sub4c6850Record {
        Sub4c6850Record {
            position: [1.25, -2.5, 3.0],
            field_f4: 0x1122_3344,
            field_f8: 0x5566_7788,
            matrix: [1.5, -0.5, 0.25, 2.0, -0.125, 0.0, 0.75, -1.0, 0.0625],
        }
    }

    #[test]
    fn retail_align_upgrade34_sub_4c6850_success_sequence() {
        let record = sample_record();
        let mut state = Sub4c6850State::default();
        let mut slots = Vec::new();
        let calls = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let calls_6480 = calls.clone();
        let calls_6360 = calls.clone();
        let calls_prev = calls.clone();
        let mut quantized_out = [0i32; 9];
        let ret = sub_4c6850_upgrade(
            0xDEAD_0000,
            0,
            1000,
            &record,
            &mut state,
            |index| {
                slots.push(index);
                if index == 125 {
                    Some(0xA000)
                } else if index == 124 {
                    Some(0xB000)
                } else {
                    None
                }
            },
            |slot, pos, f8, f4| {
                calls_6480
                    .borrow_mut()
                    .push(format!("6480:{slot:x}:{f8:x}:{f4:x}"));
                assert_eq!(pos, record.position);
            },
            |slot, q| {
                calls_6360.borrow_mut().push(format!("6360:{slot:x}"));
                quantized_out = *q;
            },
            |prev, cur| {
                calls_prev
                    .borrow_mut()
                    .push(format!("506890:{prev:x}:{cur:x}"))
            },
        );
        assert_eq!(ret, 125);
        assert_eq!(state.dword_743a54, 125);
        assert_eq!(slots, vec![125, 124]);
        assert_eq!(
            quantized_out,
            [98304, -32768, 16384, 131072, -8192, 0, 49152, -65536, 4096]
        );
        assert_eq!(
            *calls.borrow(),
            vec![
                "6480:a000:55667788:11223344",
                "6360:a000",
                "506890:b00a:a00a"
            ]
        );
    }

    #[test]
    fn retail_align_upgrade34_sub_4c6850_gates_and_truncating_slot() {
        let record = sample_record();
        let mut state = Sub4c6850State::default();
        let mut calls = 0;
        let disabled = sub_4c6850_upgrade(
            0x1234,
            1,
            1000,
            &record,
            &mut state,
            |_| {
                calls += 1;
                Some(7)
            },
            |_, _, _, _| {},
            |_, _| {},
            |_, _| {},
        );
        assert_eq!(disabled, 0x1234);
        assert_eq!(calls, 0);
        assert_eq!(state.dword_743a54, 0);

        let absent = sub_4c6850_upgrade(
            0x1234,
            0,
            1000,
            &record,
            &mut state,
            |_| None,
            |_, _, _, _| panic!("no slot write"),
            |_, _| panic!("no matrix write"),
            |_, _| panic!("no previous write"),
        );
        assert_eq!(absent, 0);

        // -9 / 8 truncates toward zero to -1, which is passed to sub_4C65A0.
        let mut seen = Vec::new();
        let mut returned = 0;
        let _ = sub_4c6850_upgrade(
            0,
            0,
            -9,
            &record,
            &mut state,
            |index| {
                seen.push(index);
                if index == -1 {
                    Some(0x42)
                } else {
                    None
                }
            },
            |_, _, _, _| {},
            |_, _| {},
            |_, _| {},
        );
        assert_eq!(seen, vec![-1, -2]);
        returned = state.dword_743a54;
        assert_eq!(returned, 0xFFFF_FFFF);
    }
}

// ===========================================================================
// 0x0043FB50 - orbit vector refresh and three-strike change counter
// ===========================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Sub43fb50State {
    /// `*(a1 + 0xC)`, passed to `sub_511D90` and `sub_512880`.
    pub field_12: i32,
    /// `*(*(a1 + 4) + 6)` gate.
    pub racer_byte6_nonzero: bool,
    /// `dword_64F1A4` category index from `*(a1 + 120)`.
    pub category_index_120: usize,
    /// Category index from `*(*(a1 + 4) + 248)`.
    pub category_index_f8: usize,
    /// `*(*(a1 + 4) + 1476)`.
    pub tick_1476: i32,
    /// Dword at a1+324 (v7[81]).
    pub field_144: u32,
    /// Floats at a1+20, +24, +28. The positive direction is stored here.
    pub direction: [f32; 3],
    /// Three-float output buffer for `sub_43F860`.
    pub target: [f32; 3],
    /// Float at a1+84 (v8[21]).
    pub field_54: f32,
    /// Float at a1+312 (v7[78]).
    pub field_138: f32,
    /// Dword at a1+320 (v7[80]).
    pub field_140: u32,
    /// Dword at a1+292 (v7[73]).
    pub field_292: i32,
    /// Dword at a1+200 written with the `sub_43F860` result.
    pub field_c8: i32,
    /// The global three-strike counter at 0x00661960.
    pub counter_661960: u32,
}

impl Default for Sub43fb50State {
    fn default() -> Self {
        Self {
            field_12: 0,
            racer_byte6_nonzero: true,
            category_index_120: 0,
            category_index_f8: 0,
            tick_1476: 0,
            field_144: 0,
            direction: [0.0; 3],
            target: [0.0; 3],
            field_54: 0.0,
            field_138: 0.0,
            field_140: 0,
            field_292: 0,
            field_c8: 0,
            counter_661960: 0,
        }
    }
}

#[inline]
fn x87_f32_not_equal(a: f32, b: f32) -> bool {
    // The retail code compares with `fcomps` + `sahf` + `jne`.  An unordered
    // comparison sets ZF=1, so NaN is treated as equal and does not trigger
    // the change branch.
    !a.is_nan() && !b.is_nan() && a != b
}

/// `sub_43FB50` with all gates and callbacks.  `category_ok` receives the
/// `dword_64F1A4 + 84*index + 76` slot (`sub_43E2A0` result non-zero); the
/// first lookup is at index `category_index_120` and the second at
/// `category_index_f8`, short-circuiting on the first `true`.
pub fn sub_43fb50_upgrade<FCat, FF860, FEca0, FChanged, FBb50, F790>(
    dword_511d90_nonzero: bool,
    state: &mut Sub43fb50State,
    mut category_ok: FCat,
    mut f860: FF860,
    mut eca0: FEca0,
    mut changed: FChanged,
    mut bb50: FBb50,
    mut f790: F790,
) -> i32
where
    FCat: FnMut(usize) -> bool,
    FF860: FnMut(usize, u32, &mut [f32; 3]) -> i32,
    FEca0: FnMut(&mut [f32; 3], i32),
    FChanged: FnMut(i32),
    FBb50: FnMut(&mut [f32; 3]),
    F790: FnMut() -> i32,
{
    if dword_511d90_nonzero
        && state.racer_byte6_nonzero
        && (category_ok(state.category_index_120) || category_ok(state.category_index_f8))
    {
        state.field_144 = u32::from(state.tick_1476 < 7);
    }
    let v9 = f860(state.category_index_f8, state.field_144, &mut state.target);
    let differs = x87_f32_not_equal(state.direction[0], state.target[0])
        || x87_f32_not_equal(state.direction[1], state.target[1])
        || x87_f32_not_equal(state.direction[2], state.target[2]);
    if differs {
        state.field_138 = 0.0;
        let next = state.counter_661960.wrapping_add(1);
        state.counter_661960 = next;
        if (next as i32) < 3 {
            state.field_140 = 1;
        } else {
            state.field_140 = 0;
            state.field_54 = 0.0;
            state.counter_661960 = 0;
        }
        changed(state.field_12);
    }
    eca0(&mut state.target, state.field_292);
    state.field_c8 = v9;
    bb50(&mut state.direction);
    f790()
}

#[cfg(test)]
mod tests_43fb50 {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default)]
    struct Obs {
        log: Vec<String>,
        category_calls: Vec<usize>,
        changed: Vec<i32>,
        eca0: Vec<i32>,
        bb50: Vec<[f32; 3]>,
        target: [f32; 3],
        f860_result: i32,
        f790_result: i32,
    }

    fn call(state: &mut Sub43fb50State, gate: bool, cats: &[bool], obs: &Rc<RefCell<Obs>>) -> i32 {
        let o1 = obs.clone();
        let o2 = obs.clone();
        let o3 = obs.clone();
        let o4 = obs.clone();
        let o5 = obs.clone();
        let o6 = obs.clone();
        let cats = cats.to_vec();
        sub_43fb50_upgrade(
            gate,
            state,
            move |index| {
                let mut o = o1.borrow_mut();
                o.category_calls.push(index);
                cats.get(index).copied().unwrap_or(false)
            },
            move |index, flag, out| {
                let mut o = o2.borrow_mut();
                o.log.push(format!("f860:{index}:{flag}"));
                *out = o.target;
                o.f860_result
            },
            move |target, field| {
                let mut o = o3.borrow_mut();
                o.log.push(format!("eca0:{target:?}:{field}"));
                o.eca0.push(field);
            },
            move |arg| {
                let mut o = o4.borrow_mut();
                o.log.push(format!("changed:{arg}"));
                o.changed.push(arg);
            },
            move |dir| {
                let mut o = o5.borrow_mut();
                o.log.push(format!("bb50:{dir:?}"));
                o.bb50.push(*dir);
            },
            move || {
                let mut o = o6.borrow_mut();
                o.log.push("f790".into());
                o.f790_result
            },
        )
    }

    #[test]
    fn retail_align_upgrade34_sub_43fb50_gate_and_three_strike_counter() {
        let mut state = Sub43fb50State {
            field_12: 0x77,
            category_index_120: 1,
            category_index_f8: 2,
            tick_1476: 6,
            field_144: 9,
            field_292: 0xABCD,
            field_54: 3.0,
            field_138: 4.0,
            counter_661960: 0,
            direction: [1.0, 2.0, 3.0],
            ..Sub43fb50State::default()
        };
        let obs = Rc::new(RefCell::new(Obs {
            target: [10.0, 10.0, 11.0],
            f860_result: 0x55AA,
            f790_result: 0x1234,
            ..Obs::default()
        }));
        let ret = call(&mut state, true, &[false, false, true], &obs);
        assert_eq!(ret, 0x1234);
        assert_eq!(state.field_144, 1);
        assert_eq!(obs.borrow().category_calls, vec![1, 2]);
        assert_eq!(state.field_c8, 0x55AA);
        assert_eq!(state.target, [10.0, 10.0, 11.0]);
        assert_eq!(state.counter_661960, 1);
        assert_eq!(state.field_140, 1);
        assert_eq!(state.field_138, 0.0);
        assert_eq!(state.field_54, 3.0);
        assert_eq!(obs.borrow().changed, vec![0x77]);
        assert_eq!(obs.borrow().eca0, vec![0xABCD]);
        assert_eq!(
            obs.borrow().log,
            vec![
                "f860:2:1",
                "changed:119",
                "eca0:[10.0, 10.0, 11.0]:43981",
                "bb50:[1.0, 2.0, 3.0]",
                "f790"
            ]
        );

        state.direction = [10.0, 10.0, 11.0];
        let obs2 = Rc::new(RefCell::new(Obs {
            target: [10.0, 10.0, 11.0],
            f860_result: 0x66BB,
            f790_result: 0x2222,
            ..Obs::default()
        }));
        let ret = call(&mut state, true, &[false, false, true], &obs2);
        assert_eq!(ret, 0x2222);
        assert_eq!(state.field_144, 1);
        assert_eq!(state.counter_661960, 1);
        assert_eq!(state.field_c8, 0x66BB);
        assert_eq!(obs2.borrow().category_calls, vec![1, 2]);
        assert!(obs2.borrow().changed.is_empty());

        state.field_138 = 8.0;
        state.counter_661960 = 2;
        let obs3 = Rc::new(RefCell::new(Obs {
            target: [20.0, 20.0, 21.0],
            f860_result: 0x7777,
            f790_result: 0x3333,
            ..Obs::default()
        }));
        let ret = call(&mut state, false, &[false, false, false], &obs3);
        assert_eq!(ret, 0x3333);
        assert_eq!(state.field_144, 1);
        assert!(obs3.borrow().category_calls.is_empty());
        assert_eq!(state.counter_661960, 0);
        assert_eq!(state.field_140, 0);
        assert_eq!(state.field_54, 0.0);
        assert_eq!(state.field_138, 0.0);
        assert_eq!(state.field_c8, 0x7777);
        assert_eq!(obs3.borrow().changed, vec![0x77]);
    }

    #[test]
    fn retail_align_upgrade34_sub_43fb50_nan_is_equal_and_tick_seven_clears_flag() {
        let mut state = Sub43fb50State {
            racer_byte6_nonzero: true,
            category_index_120: 0,
            category_index_f8: 0,
            tick_1476: 7,
            field_144: 1,
            direction: [1.0, 2.0, 3.0],
            ..Sub43fb50State::default()
        };
        let obs = Rc::new(RefCell::new(Obs {
            target: [1.0, 2.0, 3.0],
            f860_result: 5,
            f790_result: 6,
            ..Obs::default()
        }));
        let ret = call(&mut state, true, &[true], &obs);
        assert_eq!(ret, 6);
        assert_eq!(state.field_144, 0);
        assert_eq!(obs.borrow().category_calls, vec![0]);
        assert_eq!(state.counter_661960, 0);
        assert!(obs.borrow().changed.is_empty());

        state.field_144 = 1;
        let obs_gate = Rc::new(RefCell::new(Obs {
            target: [1.0, 2.0, 3.0],
            f860_result: 5,
            f790_result: 6,
            ..Obs::default()
        }));
        let _ = call(&mut state, false, &[true], &obs_gate);
        assert_eq!(state.field_144, 1);
        assert!(obs_gate.borrow().category_calls.is_empty());

        state.direction = [f32::NAN; 3];
        state.counter_661960 = 0;
        let obs_nan = Rc::new(RefCell::new(Obs {
            target: [f32::NAN; 3],
            f860_result: 5,
            f790_result: 6,
            ..Obs::default()
        }));
        let _ = call(&mut state, false, &[], &obs_nan);
        assert_eq!(state.counter_661960, 0);
        assert!(obs_nan.borrow().changed.is_empty());
    }
}

// ===========================================================================
// 0x004BAE50 - slider value clamp, layout words and callback return
// ===========================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4bae50State {
    /// Floats at a1+112 (index 0 is offset 112).  The retail code writes
    /// `4*a3 + a1 + 112` without bounds checking, so this vector is grown as
    /// needed to model that direct slot write.
    pub slots: Vec<f32>,
    /// Words at a1+158..192 together with their following high words.
    pub w158: u16,
    pub w160: u16,
    pub w166: u16,
    pub w168: u16,
    pub w174: u16,
    pub w176: u16,
    pub w182: u16,
    pub w184: u16,
    pub w190: u16,
    pub w192: u16,
}

impl Default for Sub4bae50State {
    fn default() -> Self {
        Self {
            slots: vec![0.0; 8],
            w158: 0,
            w160: 0,
            w166: 0,
            w168: 0,
            w174: 0,
            w176: 0,
            w182: 0,
            w184: 0,
            w190: 0,
            w192: 0,
        }
    }
}

#[inline]
fn sub_4bae50_half_high_word(word: u16) -> i32 {
    // The asm reads the dword at offset and takes its high word, then
    // divides with truncation toward zero (sar 31 / sub / sar 1).
    (word as i16 as i32) / 2
}

/// `sub_4BAE50` with the full clamp and layout trident.
///
/// Clamp: signed bit test `a2_bits as i32 > 0x3F800000` then the x87
/// `a2 < 0.0` test (NaN is not less than zero).  The scaled value is stored at
/// offset 112+4*a3.  Then:
/// - a3 == 0: metric 3 uses `v8 + v5 - highword(a1+168)/2` for word 166;
///   metric 4 first does `v8 = v7 - v8` and then writes word 174 using
///   highword(a1+176).
/// - a3 == 1: metric 5 first does `v8 = v7 - v8`, word 182 uses highword(184);
///   metric 6 uses the raw `v8`, word 190 uses highword(192).
/// - a3 == 2: metric 2 first does `v8 = v7 - v8`, word 158 uses highword(160).
/// - other a3: no layout words.
/// A non-null function pointer at a1+136 returns its own result; otherwise
/// the input `this_token` is returned.
pub fn sub_4bae50_upgrade<FScale, FMetrics, FCallback>(
    state: &mut Sub4bae50State,
    speed: f32,
    a2: f32,
    a3: u32,
    this_token: i32,
    mut scale: FScale,
    mut metrics: FMetrics,
    callback: Option<FCallback>,
) -> i32
where
    FScale: FnMut(f32, f32) -> f32,
    FMetrics: FnMut(u32, u32) -> (i32, i32, i32, i32),
    FCallback: FnOnce() -> i32,
{
    let mut value = a2;
    if (value.to_bits() as i32) > 0x3F80_0000 {
        value = 1.0;
    }
    if value < 0.0 {
        value = 0.0;
    }
    let v9 = scale(speed, value);
    let index = a3 as usize;
    if state.slots.len() <= index {
        state.slots.resize(index + 1, 0.0);
    }
    state.slots[index] = v9;
    match a3 {
        0 => {
            let (v5, _v6, _v7, v8) = metrics(0, 3);
            state.w166 =
                v8.wrapping_add(v5)
                    .wrapping_sub(sub_4bae50_half_high_word(state.w168)) as u16;
            let (v5, _v6, v7, v8) = metrics(0, 4);
            state.w174 = (v7 - v8)
                .wrapping_add(v5)
                .wrapping_sub(sub_4bae50_half_high_word(state.w176))
                as u16;
        }
        1 => {
            let (v5, _v6, v7, v8) = metrics(1, 5);
            state.w182 = (v7 - v8)
                .wrapping_add(v5)
                .wrapping_sub(sub_4bae50_half_high_word(state.w184))
                as u16;
            let (v5, _v6, _v7, v8) = metrics(1, 6);
            state.w190 =
                v8.wrapping_add(v5)
                    .wrapping_sub(sub_4bae50_half_high_word(state.w192)) as u16;
        }
        2 => {
            let (v5, _v6, v7, v8) = metrics(2, 2);
            state.w158 = (v7 - v8)
                .wrapping_add(v5)
                .wrapping_sub(sub_4bae50_half_high_word(state.w160))
                as u16;
        }
        _ => {}
    }
    match callback {
        Some(callback) => callback(),
        None => this_token,
    }
}

#[cfg(test)]
mod tests_4bae50 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_4bae50_layout_words_use_raw_v8_then_difference() {
        let mut state = Sub4bae50State {
            w168: 6,
            w176: 8,
            w184: 6,
            w192: 10,
            w160: 8,
            w158: 0x1111,
            w166: 0x2222,
            w174: 0x3333,
            w182: 0x4444,
            w190: 0x5555,
            ..Sub4bae50State::default()
        };
        let mut metric_calls = Vec::new();
        let mut scale_calls = Vec::new();
        let ret = sub_4bae50_upgrade(
            &mut state,
            2.0,
            0.5,
            0,
            0x1234,
            |speed, value| {
                scale_calls.push((speed, value));
                speed * value
            },
            |a3, metric| {
                metric_calls.push((a3, metric));
                match metric {
                    3 => (11, 0, 100, 10),
                    4 => (20, 0, 50, 5),
                    5 => (7, 0, 40, 9),
                    6 => (8, 0, 90, 20),
                    2 => (9, 0, 30, 6),
                    _ => (0, 0, 0, 0),
                }
            },
            None::<fn() -> i32>,
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(state.slots[0], 1.0);
        assert_eq!(scale_calls, vec![(2.0, 0.5)]);
        assert_eq!(metric_calls, vec![(0, 3), (0, 4)]);
        assert_eq!(state.w166, 18); // 10 + 11 - 6/2
        assert_eq!(state.w174, 61); // (50 - 5) + 20 - 8/2
        assert_eq!(state.w158, 0x1111);
        assert_eq!(state.w182, 0x4444);
        assert_eq!(state.w190, 0x5555);

        metric_calls.clear();
        let ret = sub_4bae50_upgrade(
            &mut state,
            2.0,
            0.5,
            1,
            0x1234,
            |speed, value| speed * value,
            |a3, metric| {
                metric_calls.push((a3, metric));
                match metric {
                    5 => (7, 0, 40, 9),
                    6 => (8, 0, 90, 20),
                    _ => (0, 0, 0, 0),
                }
            },
            Some(|| 0x7777),
        );
        assert_eq!(ret, 0x7777);
        assert_eq!(metric_calls, vec![(1, 5), (1, 6)]);
        assert_eq!(state.w182, 35); // (40 - 9) + 7 - 6/2
        assert_eq!(state.w190, 23); // raw 20 + 8 - 10/2, NOT (90-20)

        metric_calls.clear();
        let ret = sub_4bae50_upgrade(
            &mut state,
            2.0,
            0.5,
            2,
            0x1234,
            |speed, value| speed * value,
            |a3, metric| {
                metric_calls.push((a3, metric));
                (9, 0, 30, 6)
            },
            None::<fn() -> i32>,
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(metric_calls, vec![(2, 2)]);
        assert_eq!(state.w158, 29); // (30 - 6) + 9 - 8/2

        metric_calls.clear();
        let ret = sub_4bae50_upgrade(
            &mut state,
            3.0,
            0.25,
            9,
            0x99,
            |speed, value| speed * value,
            |a3, metric| {
                metric_calls.push((a3, metric));
                (1, 2, 3, 4)
            },
            None::<fn() -> i32>,
        );
        assert_eq!(ret, 0x99);
        assert!(metric_calls.is_empty());
        assert_eq!(state.slots.len(), 10);
        assert_eq!(state.slots[9], 0.75);
        assert_eq!(state.w158, 29);
    }

    #[test]
    fn retail_align_upgrade34_sub_4bae50_clamp_and_negative_half_word() {
        let mut state = Sub4bae50State {
            w168: 0xFFFD, // i16 -3 / 2 truncates to -1
            ..Sub4bae50State::default()
        };
        let mut values = Vec::new();
        let ret = sub_4bae50_upgrade(
            &mut state,
            1.0,
            2.0,
            0,
            7,
            |speed, value| {
                values.push((speed, value));
                value
            },
            |_, _| (0, 0, 0, 0),
            None::<fn() -> i32>,
        );
        assert_eq!(ret, 7);
        assert_eq!(values, vec![(1.0, 1.0)]);
        assert_eq!(state.w166, 1); // v8=0 + v5=0 - (-1) = 1

        let mut neg = Sub4bae50State::default();
        let mut seen = Vec::new();
        sub_4bae50_upgrade(
            &mut neg,
            1.0,
            -3.0,
            0,
            7,
            |_, value| {
                seen.push(value.to_bits());
                value
            },
            |_, _| (0, 0, 0, 0),
            None::<fn() -> i32>,
        );
        assert_eq!(seen, vec![0.0f32.to_bits()]);

        let mut nan_state = Sub4bae50State::default();
        let mut nan_seen = Vec::new();
        sub_4bae50_upgrade(
            &mut nan_state,
            1.0,
            f32::from_bits(0x7FC0_0000),
            0,
            7,
            |_, value| {
                nan_seen.push(value.to_bits());
                value
            },
            |_, _| (0, 0, 0, 0),
            None::<fn() -> i32>,
        );
        assert_eq!(nan_seen, vec![0x3F80_0000u32]); // positive NaN bits > 1.0 -> clamped
    }
}

// ===========================================================================
// 0x00411720 - three-rival closing bonus and early-return cascade
// ===========================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Sub411720Candidate {
    pub ptr_nonzero: bool,
    pub word_5cce62_nonzero: bool,
    pub flag4: bool,
    pub speed_152: f32,
    pub negated_5cce50: i32,
}

/// `sub_411720` complete loop.  `da90_result` and `dd20_result` are the return
/// values of the two gate calls (called only in the retail order).
/// `sub_41C9C0` is not used here; the two closing checks compare the
/// `round_ties_even` (`_CHP`) of the speed sum against `-dword_5CCE50[i]`.
pub fn sub_411720_upgrade(
    a1_index: i32,
    table_entry_gt2: bool,
    dword_661a64: i32,
    mode_7c4d10: i32,
    self_speed_152: f32,
    self_field_676: i32,
    da90_result: i32,
    dd20_result: i32,
    candidates: &mut [Sub411720Candidate; 3],
    bonus_5ccf10: &mut [i32; 3],
) -> i32 {
    if da90_result != 0 {
        return da90_result;
    }
    let fallback = 32i32.wrapping_mul(a1_index);
    if !table_entry_gt2 {
        return fallback;
    }
    if dd20_result != 0 {
        return dd20_result;
    }
    let mut result = 2i32;
    let mid = dword_661a64 / 2;
    for i in 0..3 {
        let candidate = &candidates[i];
        if candidate.ptr_nonzero
            && candidate.word_5cce62_nonzero
            && (mode_7c4d10 != 2 || candidate.flag4)
        {
            if (mode_7c4d10 == 1 && !candidate.flag4) || mode_7c4d10 == 0 {
                if mid > self_field_676 {
                    return mid;
                }
            }
            let v7 = candidate.negated_5cce50;
            if v7 < 13 {
                let v4 = ((f64::from(candidate.speed_152) + f64::from(self_speed_152) + 2.5)
                    * f64::from_bits(0x3fcb_bbbb_bbbb_bbbc))
                .round_ties_even() as i32;
                if v7 > v4 {
                    bonus_5ccf10[i] = bonus_5ccf10[i].wrapping_add(15);
                }
            }
        }
        result = i as i32;
    }
    result
}

#[cfg(test)]
mod tests_411720 {
    use super::*;

    fn candidate(speed: f32, negated: i32) -> Sub411720Candidate {
        Sub411720Candidate {
            ptr_nonzero: true,
            word_5cce62_nonzero: true,
            flag4: false,
            speed_152: speed,
            negated_5cce50: negated,
        }
    }

    #[test]
    fn retail_align_upgrade34_sub_411720_early_returns_and_rounded_threshold() {
        let mut c = [candidate(0.0, 0), candidate(0.0, 0), candidate(0.0, 0)];
        let mut bonus = [0i32; 3];
        assert_eq!(
            sub_411720_upgrade(2, true, 8, 0, 0.0, 0, 9, 0, &mut c, &mut bonus),
            9
        );
        assert_eq!(
            sub_411720_upgrade(2, false, 8, 0, 0.0, 0, 0, 0, &mut c, &mut bonus),
            64
        );
        assert_eq!(
            sub_411720_upgrade(2, true, 8, 0, 0.0, 0, 0, 7, &mut c, &mut bonus),
            7
        );

        // mode 0 with mid=4 > field676=3 returns mid before touching bonuses.
        c[0] = candidate(0.0, 1);
        assert_eq!(
            sub_411720_upgrade(2, true, 8, 0, 0.0, 3, 0, 0, &mut c, &mut bonus),
            4
        );
        assert_eq!(bonus, [0; 3]);

        // sum = 10 -> (10 + 2.5) * 0.21666... = 2.7083..., rounded by _CHP to 3.
        // v7=3 is NOT greater than 3, v7=4 is; old truncation would award 3.
        c[0] = candidate(4.0, 3);
        c[0].flag4 = true;
        c[1] = candidate(2.0, 4);
        c[1].flag4 = true;
        c[2].ptr_nonzero = false;
        let ret = sub_411720_upgrade(1, true, 8, 1, 6.0, 0, 0, 0, &mut c, &mut bonus);
        assert_eq!(ret, 2);
        assert_eq!(bonus, [0, 15, 0]);

        // mode 1 ignores memset flag4 candidates only for the return gate;
        // mode 2 skips candidates without flag4 completely.
        c[0] = candidate(3.0, 5);
        c[0].flag4 = true;
        c[1] = candidate(0.0, 0);
        c[1].ptr_nonzero = false;
        c[2].ptr_nonzero = false;
        let mut bonus2 = [0i32; 3];
        // sum=3 -> (5.5*0.21666)=1.19 -> round 1; v7=5 > 1 -> +15
        let _ = sub_411720_upgrade(1, true, 8, 2, 0.0, 0, 0, 0, &mut c, &mut bonus2);
        assert_eq!(bonus2, [15, 0, 0]);
        c[0].flag4 = false;
        let mut bonus3 = [0i32; 3];
        let _ = sub_411720_upgrade(1, true, 8, 2, 0.0, 0, 0, 0, &mut c, &mut bonus3);
        assert_eq!(bonus3, [0; 3]);
    }
}

// ===========================================================================
// 0x0040D2E0 - gear-band selection and one-eighth slew
// ===========================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sub40d2e0State {
    pub field_248: i32,
    pub field_2052: f32,
    pub field_2084: f32,
    pub field_376: i32,
    pub field_1496: i32,
    pub field_2100: i32,
    pub field_1107: u8,
    pub field_1102: u8,
    pub field_1248: i32,
    pub table_count: i32,
    pub table_speeds: Vec<f32>,
    pub table_372: i32,
    pub table_20: i32,
}

/// `sub_40D2E0`.  `limit` is the return value of `sub_41D600(field_248)`.
/// The band compare uses `fcompl` + `jbe`, so an unordered (NaN) comparison
/// also selects the low band.  `v9` conversions call `_CHP` (0x00546C28) before
/// every `fistp`: it sets the x87 CW high byte to 0x1F → CW=0x1F7F, RC bits
/// 10-11 = 11 → truncate toward zero (NOT rint/ties-to-even; verified by the
/// dumped bytes and Round 608 batch BU's dump-code oracle).
pub fn sub_40d2e0_upgrade(
    state: &mut Sub40d2e0State,
    a1_token: i32,
    dword_5cca44: i32,
    limit: f64,
) -> i32 {
    let abs_field = state.field_2052.abs();
    let low_band = !(f64::from(abs_field) > limit + 10.0);
    let (v14, v8) = if low_band {
        (
            (f64::from(state.field_376) * 0.2) as f32,
            (f64::from(state.field_376) * 0.5) as f32,
        )
    } else {
        let v14 = (f64::from(state.field_376) * 0.4) as f32;
        let v8 = if !(f64::from(abs_field) > f64::from(state.field_2084) + 20.0) {
            (f64::from(state.field_376) * 0.8) as f32
        } else {
            (state.field_376 - 200) as f32
        };
        (v14, v8)
    };
    let mut v6: i32 = 0;
    let v9: i32;
    if state.field_1496 > 0 {
        state.field_1496 -= dword_5cca44;
        v9 = (f64::from(v14)).trunc() as i32;
    } else if state.field_2100 == 1 {
        v6 = 0;
        let v13 = -state.table_speeds.first().copied().unwrap_or(0.0) * state.field_2084;
        v9 = (f64::from(v13)).trunc() as i32;
    } else {
        let mut v7 = 100000.0_f32;
        let mut chosen = 0i32;
        let mut chosen_v9 = 0i32;
        for i in 2..state.table_count {
            let v13 = state.table_speeds.get(i as usize).copied().unwrap_or(0.0) * state.field_2084;
            let v11 = (v13 - v8).abs();
            if v11 < v7 {
                v7 = v11;
                chosen = i;
                chosen_v9 = (f64::from(v13)).trunc() as i32;
            }
        }
        v6 = chosen;
        v9 = chosen_v9;
    }
    let mut v9 = v9.max(state.table_372);
    if state.field_2100 == 1 && state.field_1496 <= 0 {
        v6 = 0;
    }
    if state.field_1107 != v6 as u8 {
        state.field_1496 = state.table_20;
        state.field_1107 = v6 as u8;
        state.field_1102 = state.field_1107;
    }
    let _ = &mut v9;
    if v9 > state.field_1248 {
        state.field_1248 += (v9 - state.field_1248) >> 3;
        a1_token
    } else if v9 < state.field_1248 {
        state.field_1248 -= (state.field_1248 - v9) >> 3;
        a1_token
    } else {
        v9
    }
}

#[cfg(test)]
mod tests_40d2e0 {
    use super::*;

    fn base_state() -> Sub40d2e0State {
        Sub40d2e0State {
            field_376: 100,
            field_2084: 100.0,
            table_count: 4,
            table_speeds: vec![0.0, 0.0, 0.6, 0.7],
            table_372: 0,
            table_20: 0xABCD,
            field_1248: 40,
            ..Sub40d2e0State::default()
        }
    }

    #[test]
    fn retail_align_upgrade34_sub_40d2e0_bands_selection_and_slew() {
        let mut state = base_state();
        // low band: v14=20, v8=50 -> candidate i=2 (60-50=10) beats i=3 (70-50=20)
        let ret = sub_40d2e0_upgrade(&mut state, 0x1111, 30, 10.0);
        assert_eq!(ret, 0x1111);
        assert_eq!(state.field_1107, 2);
        assert_eq!(state.field_1102, 2);
        assert_eq!(state.field_1496, 0xABCD);
        assert_eq!(state.field_1248, 42); // 40 + (60-40)>>3 = 42

        // wide mid band: 50 > 20, 50 <= 100+20 -> v14=40, v8=80; picks 70 (i=3)
        let mut state = base_state();
        state.field_2052 = 50.0;
        state.field_2100 = 0;
        state.table_372 = 40;
        let _ = sub_40d2e0_upgrade(&mut state, 0, 30, 10.0);
        assert_eq!(state.field_1107, 3);
        assert_eq!(state.field_1248, 43); // 40 + (70-40)>>3 = 43
    }
}

// ===========================================================================
// 0x0040C310 - close-range arm/trigger state machine
// ===========================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sub40c310V11 {
    pub kind: i32,
    pub word2: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub40c310State {
    pub link_present: bool,
    pub v11: Option<Sub40c310V11>,
    pub link_flag4: bool,
    pub link_state_1672: i32,
    pub link_speed_2084: f32,
    pub distance: f32,
    pub speed_cap_5cca1c: f32,
    pub word_420: u16,
    pub field_128: f32,
    pub flags_1732: u8,
    pub deadline_1748: i32,
    pub clock: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub40c310Outcome {
    pub return_value: bool,
    pub armed: bool,
    pub called_4298f0: bool,
    pub wrote_v11_kind2: bool,
}

/// `sub_40C310`.  The first `if (*v11 == 2)` gate was incorrectly simplified
/// by Hex-Rays from two equivalent flag4 branches; both assembly paths compare
/// `link_state_1672 == 6` and test `distance < 15.0` (0x005914A8).  In the
/// second gate, the speed test is `!(speed > cap)` (`fcomps` + `ja`), which
/// also lets an unordered NaN through.  Arming uses +24 ticks, the actual
/// trigger uses +640 ticks (0x280) and sets v11[2].
pub fn sub_40c310_upgrade(state: &mut Sub40c310State) -> Sub40c310Outcome {
    let mut out = Sub40c310Outcome {
        return_value: false,
        armed: false,
        called_4298f0: false,
        wrote_v11_kind2: false,
    };
    if !state.link_present || state.v11.is_none() {
        return out;
    }
    if state.v11.as_ref().unwrap().kind == 2 && state.link_state_1672 == 6 && state.distance < 15.0
    {
        out.return_value = true;
        return out;
    }
    let mut v4 = state.distance < 7.0
        && !(state.link_speed_2084 > state.speed_cap_5cca1c)
        && state.word_420 == 0
        && state.field_128 > 0.5;
    if v4 {
        if state.flags_1732 & 0x40 != 0 {
            if state.clock > state.deadline_1748 {
                let v11 = state.v11.as_mut().unwrap();
                v11.kind = 2;
                v11.word2 = state.clock.wrapping_add(640);
                out.wrote_v11_kind2 = true;
                out.return_value = state.link_state_1672 == 6;
            }
            return out;
        }
        out.armed = true;
        out.called_4298f0 = true;
        state.deadline_1748 = state.clock.wrapping_add(24);
        state.flags_1732 |= 0x40;
        return out;
    }
    v4 = false;
    let _ = v4;
    state.flags_1732 &= !0x40;
    out.return_value = state.v11.as_ref().map_or(false, |v| v.kind == 2)
        && state.link_state_1672 == 6
        && state.clock > state.v11.as_ref().unwrap().word2;
    out
}

#[cfg(test)]
mod tests_40c310 {
    use super::*;

    fn base_state() -> Sub40c310State {
        Sub40c310State {
            link_present: true,
            v11: Some(Sub40c310V11 { kind: 0, word2: 0 }),
            link_flag4: false,
            link_state_1672: 6,
            link_speed_2084: 10.0,
            distance: 3.0,
            speed_cap_5cca1c: 20.0,
            word_420: 0,
            field_128: 1.0,
            flags_1732: 0,
            deadline_1748: 0,
            clock: 1000,
        }
    }

    #[test]
    fn retail_align_upgrade34_sub_40c310_arm_then_trigger_and_close_gate() {
        let mut state = base_state();
        let out = sub_40c310_upgrade(&mut state);
        assert!(out.armed);
        assert!(out.called_4298f0);
        assert!(!out.return_value);
        assert_eq!(state.flags_1732, 0x40);
        assert_eq!(state.deadline_1748, 1024);

        // Not yet past the +24 deadline: nothing fires.
        let out = sub_40c310_upgrade(&mut state);
        assert!(!out.return_value);
        assert_eq!(state.deadline_1748, 1024);

        // Past the deadline: v11.kind=2, v11[2]=clock+640 and state==6 -> true.
        state.clock = 1025;
        let out = sub_40c310_upgrade(&mut state);
        assert!(out.wrote_v11_kind2);
        assert!(out.return_value);
        assert_eq!(state.v11.as_ref().unwrap().kind, 2);
        assert_eq!(state.v11.as_ref().unwrap().word2, 1665);

        // A link in state 5 does not trigger after arming.
        let mut state = base_state();
        state.link_state_1672 = 5;
        let out = sub_40c310_upgrade(&mut state);
        assert!(out.armed);
        state.clock = 2000;
        let out = sub_40c310_upgrade(&mut state);
        assert!(!out.return_value);
        assert_eq!(state.v11.as_ref().unwrap().kind, 2);

        // Early-return gate on kind==2 + state==6 + distance<15.
        let mut state = base_state();
        state.v11 = Some(Sub40c310V11 { kind: 2, word2: 0 });
        state.distance = 14.9;
        let out = sub_40c310_upgrade(&mut state);
        assert!(out.return_value);
        state.distance = 15.0;
        state.v11.as_mut().unwrap().word2 = 5000;
        let out = sub_40c310_upgrade(&mut state);
        assert!(!out.return_value);
        // Missing link or v11 returns false without touching flags.
        let mut state = base_state();
        state.link_present = false;
        assert!(!sub_40c310_upgrade(&mut state).return_value);
        let mut state = base_state();
        state.v11 = None;
        assert!(!sub_40c310_upgrade(&mut state).return_value);
        // NaN speed is accepted because `ja` is however not taken? It is
        // ordered greater test -> unordered skips the jump and accepts.
        let mut state = base_state();
        state.link_speed_2084 = f32::NAN;
        let out = sub_40c310_upgrade(&mut state);
        assert!(out.armed);
    }
}

// ===========================================================================
// 0x0040A9A0 - bumper timer branch, target flags and 5/14/16/20 multipliers
// ===========================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Sub40a9a0State {
    pub a1_ptr: u32,
    pub v8_ptr: Option<u32>,
    pub v8_byte6_nonzero: bool,
    pub v8_flags_1f8: u8,
    pub a1_flags_1f8: u8,
    pub timer_428: f32,
    pub wheels: [f32; 4],
    pub mode_7c4cd4: i32,
    pub clock: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub40a9a0Outcome {
    pub return_value: i32,
    pub field_1512: Option<i32>,
    pub actions: Vec<&'static str>,
}

pub fn sub_40a9a0_upgrade(state: &Sub40a9a0State) -> Sub40a9a0Outcome {
    let mut out = Sub40a9a0Outcome {
        return_value: 0,
        field_1512: None,
        actions: Vec::new(),
    };
    let Some(v8_ptr) = state.v8_ptr else {
        return out;
    };
    if !state.v8_byte6_nonzero {
        out.return_value = v8_ptr as i32;
        return out;
    }
    if state.v8_flags_1f8 & 1 != 0
        && state.a1_flags_1f8 & 0x20 != 0
        && (state.timer_428.to_bits() as i32) > 0x4000_0000
    {
        out.actions.push("403af0");
    }
    out.actions.push("40a560");
    if state.a1_flags_1f8 & 2 == 0 {
        out.return_value = state.a1_ptr as i32;
        return out;
    }
    let v7 = if state.mode_7c4cd4 == 0 || state.mode_7c4cd4 == 2 {
        ((state.wheels[0] + state.wheels[1]) + (state.wheels[2] + state.wheels[3])) * 0.25_f32
    } else {
        0.0
    };
    let v6 = (v7 * 0.5_f32 + 1.0_f32) * state.timer_428;
    let scaled = (v6 * 0.5_f32) as i32;
    if state.v8_flags_1f8 & 0x20 != 0 && state.v8_flags_1f8 & 4 != 0 {
        let result = state.clock.wrapping_add(20i32.wrapping_mul(scaled));
        out.field_1512 = Some(result);
        out.return_value = result;
    } else if state.v8_flags_1f8 & 4 != 0 {
        let result = state.clock.wrapping_add(16i32.wrapping_mul(scaled));
        out.field_1512 = Some(result);
        out.return_value = result;
    } else {
        let delta = if state.a1_flags_1f8 & 0x20 != 0 {
            5i32.wrapping_mul(scaled)
        } else {
            14i32.wrapping_mul(scaled)
        };
        let result = state.clock.wrapping_add(delta);
        out.field_1512 = Some(result);
        out.return_value = result;
    }
    out
}

#[cfg(test)]
mod tests_40a9a0 {
    use super::*;

    fn base() -> Sub40a9a0State {
        Sub40a9a0State {
            a1_ptr: 0xA100,
            v8_ptr: Some(0xB800),
            v8_byte6_nonzero: true,
            v8_flags_1f8: 0,
            a1_flags_1f8: 2,
            timer_428: 1.0,
            wheels: [1.0; 4],
            mode_7c4cd4: 0,
            clock: 1000,
        }
    }

    #[test]
    fn retail_align_upgrade34_sub_40a9a0_branches_and_return_registers() {
        let mut s = base();
        s.v8_ptr = None;
        assert_eq!(sub_40a9a0_upgrade(&s).return_value, 0);
        let mut s = base();
        s.v8_byte6_nonzero = false;
        assert_eq!(sub_40a9a0_upgrade(&s).return_value, 0xB800);
        let mut s = base();
        s.a1_flags_1f8 = 0;
        let o = sub_40a9a0_upgrade(&s);
        assert_eq!(o.return_value, 0xA100);
        assert_eq!(o.actions, vec!["40a560"]);

        let mut s = base();
        s.v8_flags_1f8 = 1 | 0x20 | 4;
        s.a1_flags_1f8 = 2 | 0x20;
        s.timer_428 = 2.5; // bits 0x40200000 > 0x40000000
                           // wheels sum=4 -> v7=1 -> v6=(0.5+1)*2.5=3.75; scaled=(3.75*0.5) as i32=1
        let o = sub_40a9a0_upgrade(&s);
        assert_eq!(o.actions, vec!["403af0", "40a560"]);
        assert_eq!(o.field_1512, Some(1020));
        assert_eq!(o.return_value, 1020);

        let mut s = base();
        s.v8_flags_1f8 = 4;
        s.timer_428 = 2.0;
        let o = sub_40a9a0_upgrade(&s);
        assert_eq!(o.field_1512, Some(1016));
        assert_eq!(o.return_value, 1016);

        let mut s = base();
        s.a1_flags_1f8 = 2 | 0x20;
        s.timer_428 = 2.0;
        let o = sub_40a9a0_upgrade(&s);
        assert_eq!(o.field_1512, Some(1005));
        assert_eq!(o.return_value, 1005);

        let mut s = base();
        s.mode_7c4cd4 = 1;
        let o = sub_40a9a0_upgrade(&s);
        // v7=0 -> v6=1 -> scaled=0
        assert_eq!(o.field_1512, Some(1000));
        assert_eq!(o.return_value, 1000);
    }
}

// ===========================================================================
// 0x00442480 - car option widget flags and convertibles state
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub442480Flags {
    pub car_color_select: u8,
    pub car_color_change: u8,
    pub convertible_option: u8,
    pub convertible_list: u8,
    pub car_compare: u8,
    pub showcase: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub442480Outcome {
    pub flags: Sub442480Flags,
    pub dword_72b830: i32,
    pub dword_7c4b44_start: bool,
    pub dword_7c4b4c: Option<i32>,
    pub lookups: Vec<&'static str>,
    pub events: Vec<&'static str>,
}

pub fn sub_442480_upgrade(
    dword_7c4b40: i32,
    initial: Sub442480Flags,
    p_a: bool,
    p_b_eq1: bool,
    p_c: bool,
    cond_be0: bool,
    cond_c30: bool,
    mode_7c4bec: i32,
    predicate_a50: bool,
) -> Sub442480Outcome {
    let mut f = initial;
    let mut out = Sub442480Outcome {
        flags: initial,
        dword_72b830: dword_7c4b40,
        dword_7c4b44_start: true,
        dword_7c4b4c: None,
        lookups: Vec::new(),
        events: vec!["441D20", "4734F0"],
    };
    let p = p_a || p_b_eq1 || p_c;
    out.lookups.push("CAR_COLOR_SELECT_P1");
    f.car_color_select &= 0x7E;
    if p {
        f.car_color_select |= 0x81;
    }
    out.lookups.push("CAR_COLOR_CHANGE_BUTTON");
    f.car_color_change &= !1;
    if p {
        f.car_color_change |= 1;
    }
    if cond_be0 && !cond_c30 {
        out.lookups.push("CONVERTIBLE_OPT");
        f.convertible_option &= !1;
        out.lookups.push("CONVERTIBLE_OPT_LIST");
        f.convertible_list &= 0x7E;
    } else {
        out.lookups.push("CONVERTIBLE_OPT");
        f.convertible_option |= 1;
        out.lookups.push("CONVERTIBLE_OPT_LIST");
        f.convertible_list |= 1;
        out.dword_7c4b4c = Some(0);
    }
    if cond_c30 {
        out.dword_7c4b4c = Some(1);
    }
    out.lookups.push("carcompare");
    f.car_compare &= !1;
    if p || mode_7c4bec > 1 {
        f.car_compare |= 1;
    }
    out.lookups.push("showcase");
    f.showcase |= 1;
    if mode_7c4bec <= 1 && predicate_a50 {
        f.showcase &= !1;
    }
    out.flags = f;
    out
}

#[cfg(test)]
mod tests_442480 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_442480_flags_sequence() {
        let initial = Sub442480Flags {
            car_color_select: 0xFF,
            car_color_change: 0xFF,
            convertible_option: 0xFF,
            convertible_list: 0xFF,
            car_compare: 0xFF,
            showcase: 0x00,
        };
        let o = sub_442480_upgrade(0x1234, initial, false, true, false, true, false, 2, false);
        assert_eq!(o.dword_72b830, 0x1234);
        assert_eq!(
            o.lookups,
            vec![
                "CAR_COLOR_SELECT_P1",
                "CAR_COLOR_CHANGE_BUTTON",
                "CONVERTIBLE_OPT",
                "CONVERTIBLE_OPT_LIST",
                "carcompare",
                "showcase"
            ]
        );
        assert_eq!(o.flags.car_color_select, 0xFF);
        assert_eq!(o.flags.car_color_change, 0xFF);
        assert_eq!(o.flags.convertible_option, 0xFE);
        assert_eq!(o.flags.convertible_list, 0x7E);
        assert_eq!(o.dword_7c4b4c, None);
        assert_eq!(o.flags.car_compare, 0xFF);
        assert_eq!(o.flags.showcase, 0x01);

        let o = sub_442480_upgrade(
            0x1,
            Sub442480Flags::default(),
            false,
            false,
            false,
            false,
            true,
            0,
            true,
        );
        assert_eq!(o.flags.convertible_option, 1);
        assert_eq!(o.flags.convertible_list, 1);
        assert_eq!(o.dword_7c4b4c, Some(1));
        assert_eq!(o.flags.car_compare, 0);
        assert_eq!(o.flags.showcase, 0); // mode <=1 with predicate_a50 clears bit
    }
}

// ===========================================================================
// 0x004610E0 - 1288-byte copter slot initialisation
// ===========================================================================

pub const SUB_4610E0_SLOT_BYTES: usize = 1288;

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4610e0Slot {
    pub index: usize,
    pub has_handle: bool,
    pub byte6: u8,
    pub byte7: u8,
    pub field_44c: Option<[u32; 3]>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4610e0Outcome {
    pub slots: Vec<Sub4610e0Slot>,
    pub dword_681dd8: u32,
    pub dword_681ddc: u32,
    pub init_calls: Vec<(usize, Option<u32>)>,
    pub draw_calls: usize,
    pub release_calls: usize,
    pub missing_handles: usize,
    pub return_value: i32,
}

pub fn sub_4610e0_upgrade<FCreate, FField>(
    count: usize,
    mut create: FCreate,
    mut field_44c: FField,
    tail_return: i32,
) -> Sub4610e0Outcome
where
    FCreate: FnMut(usize) -> Option<u32>,
    FField: FnMut(usize) -> Option<[u32; 3]>,
{
    let mut out = Sub4610e0Outcome {
        slots: Vec::new(),
        dword_681dd8: 0,
        dword_681ddc: 0,
        init_calls: Vec::new(),
        draw_calls: 0,
        release_calls: 0,
        missing_handles: 0,
        return_value: tail_return,
    };
    for j in 0..count {
        let handle = create(j);
        out.init_calls.push((j, handle));
        out.dword_681dd8 = (j + 1) as u32;
        out.dword_681ddc = handle.unwrap_or(0);
        if handle.is_none() {
            out.missing_handles += 1;
        }
        let field = field_44c(j);
        if handle.is_some() && field.is_some() {
            out.draw_calls += 1;
        }
        if let Some(handle) = handle {
            out.release_calls += 1;
            out.dword_681ddc = 0;
            let _ = handle;
        }
        out.slots.push(Sub4610e0Slot {
            index: j,
            has_handle: handle.is_some(),
            byte6: 0,
            byte7: 1,
            field_44c: field,
        });
    }
    out.dword_681ddc = 0;
    out
}

#[cfg(test)]
mod tests_4610e0 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_4610e0_slot_loop() {
        let out = sub_4610e0_upgrade(
            2,
            |i| if i == 0 { Some(0x1111) } else { None },
            |i| {
                if i == 0 {
                    Some([0x4c, 0x50, 0x54])
                } else {
                    None
                }
            },
            0x7777,
        );
        assert_eq!(out.return_value, 0x7777);
        assert_eq!(out.slots.len(), 2);
        assert_eq!(out.dword_681dd8, 2);
        assert_eq!(out.dword_681ddc, 0);
        assert_eq!(out.slots[0].index, 0);
        assert!(out.slots[0].has_handle);
        assert_eq!(out.slots[0].byte6, 0);
        assert_eq!(out.slots[0].byte7, 1);
        assert_eq!(out.slots[0].field_44c, Some([0x4c, 0x50, 0x54]));
        assert!(!out.slots[1].has_handle);
        assert_eq!(out.draw_calls, 1);
        assert_eq!(out.missing_handles, 1);
        assert_eq!(out.init_calls, vec![(0, Some(0x1111)), (1, None)]);
        assert_eq!(SUB_4610E0_SLOT_BYTES, 1288);
    }
}

// ===========================================================================
// 0x0047F990 - joystick binding initialisation
// ===========================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sub47f990Outcome {
    pub return_value: i32,
    pub dword_726bb4: u32,
    pub dead_cancel_callback: Option<u32>,
    pub slider_globals: [u32; 8],
    pub dz_joysel_callback: Option<u32>,
    pub binding_loop_count: usize,
    pub cleared_bytes: usize,
    pub called_49dd00: bool,
    pub called_47f730: bool,
}

/// `sub_47F990`: `lookups[0]` is the DEAD_CANCEL widget pointer (if non-zero
/// gets callback 0x47F3C0), `lookups[1..9]` are the eight SLDER_* globals in
/// address order 0x7266C8..0x7266E4, and `lookups[9]` is DZ_JOYSEL (callback
/// 0x47F940 when `dword_729284 != 0`, otherwise 0x47F8F0).  The eight names
/// are read from the retail strings `SLDER_XAXIS`, `SLDER_YAXIS`,
/// `SLDER_ZAXIS`, `SLDER_ROTXAXIS`, `SLDER_ROTYAXIS`, `SLDER_ROTZAXIS`,
/// `SLDER_SLIDEA`, `SLDER_SLIDEB`.  The 236-byte clear at 0x7266C8 precedes
/// the eight lookups and `sub_47F730(a1, 0)`.
pub fn sub_47f990_upgrade(
    a1: u32,
    dword_729284: i32,
    lookups: &[u32; 10],
    dword_7c471c: usize,
) -> Sub47f990Outcome {
    if a1 == 0 {
        return Sub47f990Outcome::default();
    }
    let mut out = Sub47f990Outcome {
        return_value: 0,
        dword_726bb4: 1,
        dead_cancel_callback: (lookups[0] != 0).then_some(0x0047_F3C0),
        slider_globals: [
            lookups[1], lookups[2], lookups[3], lookups[4], lookups[5], lookups[6], lookups[7],
            lookups[8],
        ],
        dz_joysel_callback: (lookups[9] != 0).then_some(if dword_729284 != 0 {
            0x0047_F940
        } else {
            0x0047_F8F0
        }),
        binding_loop_count: dword_7c471c,
        cleared_bytes: 236,
        called_49dd00: dword_729284 != 0,
        called_47f730: true,
    };
    out.return_value = 0;
    out
}

#[cfg(test)]
mod tests_47f990 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_47f990_initialises_callbacks_and_sliders() {
        assert_eq!(sub_47f990_upgrade(0, 0, &[0; 10], 3).return_value, 0);
        let lookups = [
            0x100, 0x201, 0x202, 0x203, 0x204, 0x205, 0x206, 0x207, 0x208, 0x300,
        ];
        let o = sub_47f990_upgrade(0x55, 1, &lookups, 3);
        assert_eq!(o.dword_726bb4, 1);
        assert_eq!(o.dead_cancel_callback, Some(0x0047_F3C0));
        assert_eq!(
            o.slider_globals,
            [0x201, 0x202, 0x203, 0x204, 0x205, 0x206, 0x207, 0x208]
        );
        assert_eq!(o.dz_joysel_callback, Some(0x0047_F940));
        assert_eq!(o.binding_loop_count, 3);
        assert_eq!(o.cleared_bytes, 236);
        assert!(o.called_49dd00);
        assert!(o.called_47f730);
        let o = sub_47f990_upgrade(1, 0, &lookups, 0);
        assert_eq!(o.dz_joysel_callback, Some(0x0047_F8F0));
        assert!(!o.called_49dd00);
        let mut no_widgets = [0u32; 10];
        no_widgets[9] = 0;
        let o = sub_47f990_upgrade(1, 0, &no_widgets, 0);
        assert_eq!(o.dead_cancel_callback, None);
        assert_eq!(o.dz_joysel_callback, None);
    }
}

// ===========================================================================
// 0x0047D370 - main option widget flags and two assists widgets
// ===========================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub47d370Outcome {
    pub dword_7c4bf4: i32,
    pub dword_7c4c9c: i32,
    pub flags: [u8; 6],
    pub assists_lookup_order: [&'static str; 2],
    pub refresh_called_with: (u8, u8),
    pub return_value: i32,
}

/// flags slots: `[MAIN_LOCATION_BUTTON, MAIN_LOCATION_CASCADE,
/// MAIN_OPPONENT_BUTTON, MAIN_OPPONENT_CASCADE, ASSISTS_BUTTON, ASSISTS]`.
/// `refresh_called_with` preserves the `sub_48FA30(eax=ASSISTS, edx=ASSISTS_BUTTON)`
/// order (the second lookup is eax, the first is edx).
pub fn sub_47d370_upgrade(
    index: usize,
    modes_5b3898: &[i32],
    levels_5b38b8: &[i32],
    word_82650c: u16,
    mut flags: [u8; 6],
) -> Sub47d370Outcome {
    let mode = modes_5b3898.get(index).copied().unwrap_or(0);
    let level = levels_5b38b8.get(index).copied().unwrap_or(0);
    let set_bit0 = |byte: u8| {
        if word_82650c == 0 || mode == 1 || mode == 2 {
            byte | 1
        } else {
            byte & !1
        }
    };
    flags[0] = set_bit0(flags[0]);
    flags[1] &= 0x7E;
    if mode == 1 || mode == 2 {
        flags[1] |= 0x81;
    }
    if word_82650c == 0 {
        flags[1] |= 1;
    }
    flags[2] = set_bit0(flags[2]);
    flags[3] &= 0x7E;
    if mode == 1 || mode == 2 {
        flags[3] |= 0x81;
    }
    if word_82650c == 0 {
        flags[3] |= 1;
    }
    let refresh = (flags[5], flags[4]);
    Sub47d370Outcome {
        dword_7c4bf4: mode,
        dword_7c4c9c: level,
        flags,
        assists_lookup_order: ["ASSISTS_BUTTON", "ASSISTS"],
        refresh_called_with: refresh,
        return_value: 0,
    }
}

#[cfg(test)]
mod tests_47d370 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_47d370_mode_level_and_flags() {
        let modes = [1, 3];
        let levels = [0x1111, 0x2222];
        let o = sub_47d370_upgrade(0, &modes, &levels, 5, [0; 6]);
        assert_eq!(o.dword_7c4bf4, 1);
        assert_eq!(o.dword_7c4c9c, 0x1111);
        assert_eq!(o.flags, [1, 0x81, 1, 0x81, 0, 0]);
        assert_eq!(o.assists_lookup_order, ["ASSISTS_BUTTON", "ASSISTS"]);
        assert_eq!(o.refresh_called_with, (0, 0));

        let o = sub_47d370_upgrade(1, &modes, &levels, 0, [0xFF; 6]);
        assert_eq!(o.dword_7c4bf4, 3);
        assert_eq!(o.dword_7c4c9c, 0x2222);
        assert_eq!(o.flags, [0xFF, 0x7F, 0xFF, 0x7F, 0xFF, 0xFF]);
        assert_eq!(o.refresh_called_with, (0xFF, 0xFF));

        let o = sub_47d370_upgrade(1, &modes, &levels, 7, [0xFF; 6]);
        assert_eq!(o.flags, [0xFE, 0x7E, 0xFE, 0x7E, 0xFF, 0xFF]);
    }
}

// ===========================================================================
// 0x004BA7A0 - float slider key handler (all four paths return 2)
// ===========================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4ba7a0State {
    pub word200: i32,
    pub slider: f32,
    pub speed: f32,
    pub fallback: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4ba7a0Outcome {
    pub return_value: i32,
    pub set_slider: Option<f32>,
}

/// `sub_4BA7A0`.  The return value of the Enter/4 path is ECX=2 set just
/// before `call 0x4B9390` (0x004BA8AF) and stored at `[ebp-0x20]`; it is 2,
/// not a lost `edx` register.  The step selector uses an unordered-aware
/// `fcomps` test (`<= 0.0` or signed bits > 0x3F800000).  Increment clamps
/// with `1.0 >= slider` (unordered sets 1.0), decrement clamps only when
/// `slider < 0.0` (NaN is left alone).
pub fn sub_4ba7a0_upgrade(
    state: &mut Sub4ba7a0State,
    key: u16,
    mode_4b9110: i32,
) -> Sub4ba7a0Outcome {
    let step = if state.speed <= 0.0 || (state.speed.to_bits() as i32) > 0x3F80_0000 {
        state.fallback
    } else {
        state.speed
    };
    let mut out = Sub4ba7a0Outcome {
        return_value: 0,
        set_slider: None,
    };
    if state.word200 != 0 {
        return out;
    }
    let decrement = |value: f32| {
        let mut v = value - step;
        if v < 0.0 {
            v = 0.0;
        }
        v
    };
    let increment = |value: f32| {
        let mut v = value + step;
        if !(1.0_f32 >= v) {
            v = 1.0;
        }
        v
    };
    if key >= 0x4B00 {
        if key == 0x4B00 {
            state.slider = decrement(state.slider);
            out.set_slider = Some(state.slider);
            out.return_value = 2;
        } else if key == 0x4D00 {
            state.slider = increment(state.slider);
            out.set_slider = Some(state.slider);
            out.return_value = 2;
        }
        return out;
    }
    if key != 13 {
        return out;
    }
    if mode_4b9110 == 3 {
        state.slider = decrement(state.slider);
        out.set_slider = Some(state.slider);
        out.return_value = 2;
    } else if mode_4b9110 == 4 {
        state.slider = increment(state.slider);
        out.set_slider = Some(state.slider);
        out.return_value = 2;
    }
    out
}

#[cfg(test)]
mod tests_4ba7a0 {
    use super::*;

    fn state() -> Sub4ba7a0State {
        Sub4ba7a0State {
            word200: 0,
            slider: 0.5,
            speed: 0.25,
            fallback: 0.1,
        }
    }

    #[test]
    fn retail_align_upgrade34_sub_4ba7a0_horizontal_enter_and_guards() {
        let mut s = state();
        let o = sub_4ba7a0_upgrade(&mut s, 0x4B00, 0);
        assert_eq!(
            (o.return_value, s.slider, o.set_slider),
            (2, 0.25, Some(0.25))
        );
        let o = sub_4ba7a0_upgrade(&mut s, 0x4D00, 0);
        assert_eq!((o.return_value, s.slider), (2, 0.5));
        let o = sub_4ba7a0_upgrade(&mut s, 13, 3);
        assert_eq!((o.return_value, s.slider), (2, 0.25));
        let o = sub_4ba7a0_upgrade(&mut s, 13, 4);
        assert_eq!((o.return_value, s.slider), (2, 0.5));
        assert_eq!(sub_4ba7a0_upgrade(&mut s, 0x4A00, 0).return_value, 0);
        s.word200 = 1;
        assert_eq!(sub_4ba7a0_upgrade(&mut s, 0x4D00, 0).return_value, 0);
        s.word200 = 0;
        s.speed = -1.0;
        s.fallback = 0.1;
        let o = sub_4ba7a0_upgrade(&mut s, 0x4B00, 0);
        assert_eq!((o.return_value, s.slider), (2, 0.4));
        let mut s = state();
        s.slider = f32::NAN;
        let o = sub_4ba7a0_upgrade(&mut s, 0x4D00, 0);
        assert_eq!(s.slider, 1.0);
        assert_eq!(o.return_value, 2);
    }
}

// ===========================================================================
// 0x004CF560 - race-clock gate and argument-complete external call sequence
// ===========================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sub4cf560State {
    pub field_04_v5: i32,
    pub dword_7c4ca0: i32,
    pub dword_7c4cac: i32,
    pub dword_7c4cb1: u8,
    pub state_2580: i32,
    pub field_688: i32,
    pub field_556: i32,
    pub field_560: i32,
    pub field_1688: i32,
    pub flags_1f8: u8,
    pub state_2ac: i32,
    pub v7_dword_zero: bool,
    pub dword_7c4cec: i32,
    pub dword_853b5c: i32,
    pub dword_853b64: i32,
    pub dword_7c4bf4: i32,
    pub dword_661a64: i32,
}

/// `sub_4CF560` as the full call sequence.  Relative to the old partial row
/// this adds: mode 2 -> `sub_4CFBE0(v5, v6)` before the text lookup; text id
/// 975 (0x3CF) when `7C4CAC-1 <= field_688` else 974 (0x3CE); the
/// `4D5370(v5, text)` call; `4C5A60(v5,v6)`, `4D5A60(v5,v6)` (asm args),
/// `4CFA30(v5, v, flag)` with `flag = clock-field560 < 320 && v==7C4CEC`,
/// `42F100(v6+1688,v5)` + `4DAE30(v5,v6)`, `4D6080(v5,v6)`,
/// `4D6BF0(v5,12,idx,v6+688)` where idx is `7C4CAC` if `7C4CB1` else 0, and
/// `4D6FE0(v5, ret52B0A0, v5)` when `661A64 > 1`.
pub fn sub_4cf560_upgrade(state: &Sub4cf560State) -> (i32, Vec<String>) {
    let mut log = Vec::new();
    if state.state_2580 != 0 {
        if state.dword_7c4ca0 == 2 {
            log.push("4cfbe0(v5,v6)".into());
        }
        let id = if state.dword_7c4cac - 1 <= state.field_688 {
            975
        } else {
            974
        };
        log.push(format!("text:{id}"));
        log.push("4d5370(v5,text)".into());
        return (1, log);
    }
    log.push("4d5a60(v5,v6)".into());
    if state.v7_dword_zero {
        return (0, log);
    }
    let v = (state.field_556 + 1).min(state.dword_7c4cec);
    let flag = state.dword_853b5c - state.field_560 < 320 && v == state.dword_7c4cec;
    log.push(format!("4cfa30(v5,{v},{flag})"));
    log.push("4cfbe0(v5,v6)".into());
    log.push("4d3cf0(v5,v6)".into());
    log.push("4d3250(v5,v6)".into());
    if state.dword_7c4bf4 == 3
        && state.dword_853b5c > state.dword_853b64
        && !(state.flags_1f8 & 1 != 0 && state.state_2ac == 3)
        && !(state.flags_1f8 & 1 != 0 && state.state_2ac == 4)
    {
        log.push(format!("42f100:{}", state.field_1688));
        log.push("4dae30(v5,v6)".into());
    }
    log.push("4d6080(v5,v6)".into());
    if state.dword_7c4bf4 == 3 {
        let idx = if state.dword_7c4cb1 != 0 {
            state.dword_7c4cac
        } else {
            0
        };
        log.push(format!("4d6bf0(v5,12,{idx},{})", state.field_688));
    }
    if state.dword_661a64 > 1 {
        log.push("4cf010".into());
        log.push("52b0a0".into());
        log.push("4d6fe0".into());
    }
    (0, log)
}

#[cfg(test)]
mod tests_4cf560 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_4cf560_two_gate_arms_and_clock_calls() {
        let state = Sub4cf560State {
            state_2580: 5,
            dword_7c4ca0: 2,
            dword_7c4cac: 10,
            field_688: 20,
            ..Sub4cf560State::default()
        };
        let (ret, log) = sub_4cf560_upgrade(&state);
        assert_eq!(ret, 1);
        assert_eq!(log, vec!["4cfbe0(v5,v6)", "text:975", "4d5370(v5,text)"]);

        let state = Sub4cf560State {
            state_2580: 5,
            dword_7c4cac: 10,
            field_688: 3,
            ..Sub4cf560State::default()
        };
        let (ret, log) = sub_4cf560_upgrade(&state);
        assert_eq!(ret, 1);
        assert_eq!(log.last().unwrap(), "4d5370(v5,text)");
        assert_eq!(log[0], "text:974");

        let state = Sub4cf560State {
            state_2580: 0,
            v7_dword_zero: false,
            field_556: 4,
            dword_7c4cec: 4,
            field_560: 700,
            dword_853b5c: 1000,
            dword_853b64: 900,
            dword_7c4bf4: 3,
            dword_7c4cb1: 1,
            dword_7c4cac: 77,
            field_688: 55,
            field_1688: 0x1234,
            dword_661a64: 2,
            ..Sub4cf560State::default()
        };
        let (ret, log) = sub_4cf560_upgrade(&state);
        assert_eq!(ret, 0);
        assert_eq!(log[0], "4d5a60(v5,v6)");
        assert_eq!(log[1], "4cfa30(v5,4,true)");
        assert!(log.contains(&"42f100:4660".to_string()));
        assert!(log.contains(&"4d6bf0(v5,12,77,55)".to_string()));
        assert_eq!(log.last().unwrap(), "4d6fe0");

        let state = Sub4cf560State {
            state_2580: 0,
            v7_dword_zero: true,
            ..Sub4cf560State::default()
        };
        assert_eq!(sub_4cf560_upgrade(&state).1.len(), 1);
    }
}

// ===========================================================================
// 0x00453800 - profile save: header, prepare, truncate, DAM cleanup, write
// ===========================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Sub453800Outcome {
    pub return_value: i32,
    pub buffer: Vec<u8>,
    pub header_words: [u32; 3],
    pub truncated: bool,
    pub log: Vec<String>,
}

pub fn sub_453800_upgrade(
    kind: usize,
    marker: u32,
    size: u32,
    prepare_from_table: Option<u32>,
    prepare_from_450220: Option<u32>,
    handle_field_16: u32,
    dam_base: &str,
    dam_files: &[&str],
    prepare_write: bool,
    write_result: i32,
) -> Sub453800Outcome {
    let mut buffer = vec![0u8; size as usize];
    let header_words = [marker, 1, size];
    if buffer.len() >= 12 {
        buffer[0..4].copy_from_slice(&marker.to_le_bytes());
        buffer[4..8].copy_from_slice(&1u32.to_le_bytes());
        buffer[8..12].copy_from_slice(&size.to_le_bytes());
    }
    let mut out = Sub453800Outcome {
        return_value: 0,
        buffer,
        header_words,
        truncated: false,
        log: vec![format!("zero:{size}")],
    };
    let handle = prepare_from_table.or(prepare_from_450220).unwrap_or(0);
    if handle == 0 {
        return out;
    }
    out.truncated = true;
    out.log.push(format!("truncate:{handle_field_16}"));
    if kind == 1 {
        out.log.push(format!("{dam_base}DB\\*.DAM"));
        for file in dam_files {
            out.log.push(format!("{dam_base}DB\\{file}"));
            out.log.push("delete".into());
        }
    }
    out.log.push("453790".into());
    if !prepare_write {
        return out;
    }
    out.log.push(format!("write:{handle}:{size}"));
    out.return_value = if write_result == 1 { 1 } else { 0 };
    out
}

#[cfg(test)]
mod tests_453800 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_453800_header_zero_and_write_phases() {
        let o = sub_453800_upgrade(
            1,
            0xAABBCCDD,
            32,
            None,
            Some(0x500),
            0x77,
            "C:\\GAME\\",
            &["A.DAM"],
            true,
            1,
        );
        assert_eq!(o.return_value, 1);
        assert_eq!(o.header_words, [0xAABBCCDD, 1, 32]);
        assert_eq!(o.buffer.len(), 32);
        assert_eq!(&o.buffer[0..4], &0xAABBCCDDu32.to_le_bytes());
        assert_eq!(&o.buffer[4..8], &1u32.to_le_bytes());
        assert_eq!(&o.buffer[8..12], &32u32.to_le_bytes());
        assert_eq!(&o.buffer[12..], &[0u8; 20]);
        assert!(o.truncated);
        assert!(o.log.contains(&"C:\\GAME\\DB\\*.DAM".to_string()));
        assert!(o.log.contains(&"C:\\GAME\\DB\\A.DAM".to_string()));
        assert_eq!(o.log.last().unwrap(), "write:1280:32");

        assert_eq!(
            sub_453800_upgrade(0, 1, 12, None, None, 0, "", &[], true, 1).return_value,
            0
        );
        let o = sub_453800_upgrade(2, 1, 12, Some(1), None, 0, "", &[], false, 1);
        assert_eq!(o.return_value, 0);
        assert!(!o.log.iter().any(|l| l.starts_with("write:")));
        let o = sub_453800_upgrade(2, 1, 12, Some(1), None, 0, "", &[], true, 0);
        assert_eq!(o.return_value, 0);
    }
}

// ===========================================================================
// 0x00485100 - category string composition and object release
// ===========================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Sub485100Strings {
    pub out_726ef0: String,
    pub out_726f68: String,
    pub out_726fe0: String,
    pub out_727058: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub485100Outcome {
    pub return_value: i32,
    pub formatted: bool,
    pub strings: Option<Sub485100Strings>,
    pub lookup_ids: Vec<u32>,
    pub released: bool,
}

/// `sub_485100`.  The assembly corrects two Hex-Rays mis-statements:
/// category table index is signed (0..18 is accepted via `jge/jl`), and the
/// final `sub_545B30` receives the object pointer (`mov eax,[ebp-0x10]`), not
/// the category value.  The first formatted string is
/// `sprintf("%s, %s", text(dword_5B7630[selected]), text(0x30D))`; the second
/// is `text(value + 0x12D)`; the third is `name_of(field4468)`; the fourth
/// is `"%s %d"` with `text(0x324)` and `suffix_packed >> 16`.
pub fn sub_485100_upgrade(
    gate_exists: bool,
    object: Option<u32>,
    entries: &[u32],
    selected: i32,
    packed: i32,
    gate_6d80: bool,
    gate_6e30: bool,
    table_selected: u32,
    name_code: u32,
    suffix_packed: i32,
    release_return: i32,
    mut text: impl FnMut(u32) -> String,
    mut name_of: impl FnMut(u32) -> String,
) -> Sub485100Outcome {
    let mut out = Sub485100Outcome {
        return_value: 0,
        formatted: false,
        strings: None,
        lookup_ids: Vec::new(),
        released: false,
    };
    if !gate_exists {
        return out;
    }
    let Some(_object) = object else {
        return out;
    };
    let index = 42i32
        .wrapping_mul(selected)
        .wrapping_add(7i32.wrapping_mul(packed >> 16));
    let value = if index < 0 {
        u32::MAX
    } else {
        entries.get(index as usize).copied().unwrap_or(u32::MAX)
    };
    if value <= 18 && gate_6d80 && gate_6e30 {
        out.lookup_ids.push(0x30D);
        let fixed = text(0x30D);
        out.lookup_ids.push(table_selected);
        let selected_text = text(table_selected);
        let first = format!("{selected_text}, {fixed}");
        let cat_id = value + 0x12D;
        out.lookup_ids.push(cat_id);
        let second = text(cat_id);
        let third = name_of(name_code);
        out.lookup_ids.push(0x324);
        let fourth = format!("{} {}", text(0x324), suffix_packed >> 16);
        out.strings = Some(Sub485100Strings {
            out_726ef0: first,
            out_726f68: second,
            out_726fe0: third,
            out_727058: fourth,
        });
        out.formatted = true;
    }
    out.released = true;
    out.return_value = release_return;
    out
}

#[cfg(test)]
mod tests_485100 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_485100_signed_category_and_strings() {
        let mut entries = vec![0u32; 200];
        entries[119] = 3; // 42*2 + 7*(5<<16>>16) = 119
        let out = sub_485100_upgrade(
            true,
            Some(0x9000),
            &entries,
            2,
            5 << 16,
            true,
            true,
            9,
            1234,
            7 << 16,
            0x42,
            |id| match id {
                0x30D => "FIX".into(),
                9 => "SEL".into(),
                304 => "CAT".into(),
                0x324 => "T804".into(),
                other => format!("T{other}"),
            },
            |_| "PLAYER".into(),
        );
        assert!(out.formatted);
        assert_eq!(out.return_value, 0x42);
        assert!(out.released);
        assert_eq!(out.lookup_ids, vec![0x30D, 9, 304, 0x324]);
        let s = out.strings.unwrap();
        assert_eq!(s.out_726ef0, "SEL, FIX");
        assert_eq!(s.out_726f68, "CAT");
        assert_eq!(s.out_726fe0, "PLAYER");
        assert_eq!(s.out_727058, "T804 7");

        let skip = sub_485100_upgrade(
            true,
            Some(1),
            &entries,
            2,
            5 << 16,
            false,
            true,
            9,
            1,
            0,
            5,
            |_| "x".into(),
            |_| "y".into(),
        );
        assert!(!skip.formatted);
        assert_eq!(skip.return_value, 5);
        let neg = sub_485100_upgrade(
            true,
            Some(1),
            &entries,
            -1,
            0,
            true,
            true,
            9,
            1,
            0,
            5,
            |_| "x".into(),
            |_| "y".into(),
        );
        assert!(!neg.formatted);
        assert_eq!(neg.return_value, 5);
        assert_eq!(
            sub_485100_upgrade(
                false,
                Some(1),
                &entries,
                0,
                0,
                true,
                true,
                0,
                0,
                0,
                5,
                |_| String::new(),
                |_| String::new()
            )
            .return_value,
            0
        );
        assert!(
            !sub_485100_upgrade(
                false,
                None,
                &entries,
                0,
                0,
                true,
                true,
                0,
                0,
                0,
                5,
                |_| String::new(),
                |_| String::new()
            )
            .released
        );
    }
}

// ===========================================================================
// 0x004AEE90 - dropdown extent from string table widths
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4aee90Layout {
    pub width: i16,
    pub height: i16,
    pub x0: i16,
    pub y0: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4aee90Outcome {
    pub layout: Option<Sub4aee90Layout>,
    pub fallback: bool,
    pub return_value: i32,
}

pub fn sub_4aee90_upgrade(
    kind_name: &str,
    has_word100: bool,
    list: Option<&[i16]>,
    x: i16,
    y: i16,
    row_count: u16,
    flags11: u8,
    mut string_by_id: impl FnMut(i16) -> String,
    mut measure: impl FnMut(&str) -> i32,
) -> Sub4aee90Outcome {
    let gap =
        if kind_name.eq_ignore_ascii_case("tracks") || kind_name.eq_ignore_ascii_case("rectrk") {
            35i16
        } else {
            15i16
        };
    let Some(list) = list else {
        return Sub4aee90Outcome {
            layout: None,
            fallback: true,
            return_value: 0,
        };
    };
    if !has_word100 {
        return Sub4aee90Outcome {
            layout: None,
            fallback: true,
            return_value: 0,
        };
    }
    let mut width = 40i16;
    for &id in list {
        if id == 0 {
            break;
        }
        let text = string_by_id(id);
        let w = measure(&text) as i16;
        if w > width {
            width = w;
        }
    }
    if flags11 & 8 != 0 {
        width = width.wrapping_add((measure("(AAA)") as i16).wrapping_add(10));
    }
    width = width.wrapping_add(gap).wrapping_add(5);
    let height = (16i32.wrapping_mul(i32::from(row_count)).wrapping_add(14)) as i16;
    let layout = Sub4aee90Layout {
        width,
        height,
        x0: x.wrapping_sub(width),
        y0: y.wrapping_add(16),
    };
    Sub4aee90Outcome {
        layout: Some(layout),
        fallback: false,
        return_value: 0,
    }
}

#[cfg(test)]
mod tests_4aee90 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_4aee90_measures_and_fallback() {
        let list = [10i16, 11, 0];
        let mut strings = |id: i16| match id {
            10 => "A".to_string(),
            11 => "longer".to_string(),
            _ => String::new(),
        };
        let mut measure = |s: &str| match s {
            "A" => 10,
            "longer" => 70,
            "(AAA)" => 25,
            _ => 0,
        };
        let o = sub_4aee90_upgrade(
            "TRACKS",
            true,
            Some(&list),
            200,
            50,
            3,
            0,
            &mut strings,
            &mut measure,
        );
        assert!(!o.fallback);
        assert_eq!(
            o.layout,
            Some(Sub4aee90Layout {
                width: 110,
                height: 62,
                x0: 90,
                y0: 66
            })
        );
        let o = sub_4aee90_upgrade(
            "other",
            true,
            Some(&list),
            200,
            50,
            3,
            8,
            &mut strings,
            &mut measure,
        );
        assert_eq!(o.layout.unwrap().width, 70 + 25 + 10 + 15 + 5);
        assert_eq!(o.layout.unwrap().height, 62);
        assert!(
            sub_4aee90_upgrade(
                "TRACKS",
                false,
                Some(&list),
                0,
                0,
                0,
                0,
                &mut strings,
                &mut measure
            )
            .fallback
        );
        assert!(
            sub_4aee90_upgrade("TRACKS", true, None, 0, 0, 0, 0, &mut strings, &mut measure)
                .fallback
        );
    }
}

// ===========================================================================
// 0x0040B920 - slot retry / lock gate and self-callback return values
// ===========================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sub40b920Input {
    pub a1: u32,
    pub dword_661d08: u32,
    pub byte_1114: bool,
    pub slot: usize,
    pub table_has: bool,
    pub deadline: i32,
    pub clock: i32,
    pub byte_1733: u8,
    pub delta: i32,
    pub ret_526d90: i32,
    pub ret_409600: i32,
    pub ret_42f150: [i32; 3], // [16, 17, 18]
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub40b920Outcome {
    pub return_value: i32,
    pub byte_1733: u8,
    pub events: Vec<&'static str>,
}

pub fn sub_40b920_upgrade(input: &Sub40b920Input) -> Sub40b920Outcome {
    let is_self = input.a1 == input.dword_661d08;
    let offset = 80i32.wrapping_mul(input.slot as i32);
    let mut flags = input.byte_1733;
    let mut events = Vec::new();
    if input.byte_1114 {
        if input.table_has {
            if input.clock < input.deadline {
                if !is_self {
                    return Sub40b920Outcome {
                        return_value: offset,
                        byte_1733: flags,
                        events,
                    };
                }
                events.push("42f150:18");
                return Sub40b920Outcome {
                    return_value: input.ret_42f150[2],
                    byte_1733: flags,
                    events,
                };
            }
            flags &= !8;
            events.push("526d90");
            if !is_self {
                return Sub40b920Outcome {
                    return_value: input.ret_526d90,
                    byte_1733: flags,
                    events,
                };
            }
            events.push("42f150:17");
            return Sub40b920Outcome {
                return_value: input.ret_42f150[1],
                byte_1733: flags,
                events,
            };
        }
        flags |= 8;
        events.push("526b10:now+192");
        events.push("409600:16");
        if !is_self {
            return Sub40b920Outcome {
                return_value: input.ret_409600,
                byte_1733: flags,
                events,
            };
        }
        events.push("42f150:16");
        return Sub40b920Outcome {
            return_value: input.ret_42f150[0],
            byte_1733: flags,
            events,
        };
    }
    if input.table_has && input.clock >= input.deadline {
        let d = input.delta.abs();
        if d > 30 {
            flags &= !8;
            events.push("526d90");
            if !is_self {
                return Sub40b920Outcome {
                    return_value: input.ret_526d90,
                    byte_1733: flags,
                    events,
                };
            }
            events.push("42f150:17");
            return Sub40b920Outcome {
                return_value: input.ret_42f150[1],
                byte_1733: flags,
                events,
            };
        }
        return Sub40b920Outcome {
            return_value: d,
            byte_1733: flags,
            events,
        };
    }
    Sub40b920Outcome {
        return_value: offset,
        byte_1733: flags,
        events,
    }
}

#[cfg(test)]
mod tests_40b920 {
    use super::*;

    fn input() -> Sub40b920Input {
        Sub40b920Input {
            a1: 1,
            dword_661d08: 1,
            byte_1114: true,
            slot: 2,
            table_has: true,
            deadline: 100,
            clock: 50,
            byte_1733: 8,
            delta: 40,
            ret_526d90: -5,
            ret_409600: -6,
            ret_42f150: [16, 17, 18],
        }
    }

    #[test]
    fn retail_align_upgrade34_sub_40b920_branches_and_self_callback() {
        let o = sub_40b920_upgrade(&input());
        assert_eq!(o.return_value, 18);
        assert_eq!(o.events, vec!["42f150:18"]);
        let mut x = input();
        x.a1 = 2;
        let o = sub_40b920_upgrade(&x);
        assert_eq!(o.return_value, 160);
        assert!(o.events.is_empty());

        let mut x = input();
        x.clock = 100;
        let o = sub_40b920_upgrade(&x);
        assert_eq!(o.return_value, 17);
        assert_eq!(o.byte_1733, 0);
        assert_eq!(o.events, vec!["526d90", "42f150:17"]);

        let mut x = input();
        x.table_has = false;
        let o = sub_40b920_upgrade(&x);
        assert_eq!(o.return_value, 16);
        assert_eq!(o.byte_1733, 8);
        assert_eq!(o.events, vec!["526b10:now+192", "409600:16", "42f150:16"]);

        let mut x = input();
        x.byte_1114 = false;
        x.clock = 501;
        let o = sub_40b920_upgrade(&x);
        assert_eq!(o.return_value, 17);
        assert_eq!(o.byte_1733, 0);
        let mut x = input();
        x.byte_1114 = false;
        x.clock = 501;
        x.delta = 30;
        assert_eq!(sub_40b920_upgrade(&x).return_value, 30);
        assert_eq!(sub_40b920_upgrade(&input()).return_value, 18);
    }
}

// ===========================================================================
// 0x004920F0 - menu load gate, item flags and optional callback result
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub4920f0Items {
    pub racenow_first: u8,
    pub credits: u8,
    pub commpan: u8,
    pub racenow2: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4920f0Outcome {
    pub word26: i32,
    pub word28: i32,
    pub dword_729294: i32,
    pub word30_high: i32,
    pub items: Sub4920f0Items,
    pub return_value: i32,
    pub log: Vec<String>,
}

/// `sub_4920F0`.  Only when `dword_729284 == 0` does it call
/// `sub_4EC880`, `sub_4AA110`, optionally `sub_5388D0`/`sub_4EC8E0` and the
/// QFS then FSH load attempts (`%s%s.qfs`, `%s%sfsh`), then `sub_484930`.
/// Afterwards word26 = 100, word28 = word26, `dword_729294 = 0`,
/// `sub_492020(a1)`, "racenow" bit 0x80 cleared, `sub_491CB0(a1,1)`, the
/// optional `(*(a1+8))()` callback, `sub_4EBB60`, `sub_41FE10(word30>>16)`,
/// item flag updates, `sub_491A00(a1)` and `sub_552150()`.  Return value is
/// the callback result (0 when absent).
pub fn sub_4920f0_upgrade(
    dword_729284: i32,
    dword_729290: i32,
    dword_7c4bec: i32,
    dword_7c4bf4: i32,
    callback_present: bool,
    callback_return: i32,
    word30: i32,
    mut items: Sub4920f0Items,
) -> Sub4920f0Outcome {
    let mut log = Vec::new();
    let mut dword_729290 = dword_729290;
    if dword_729284 == 0 {
        log.push("4ec880".into());
        log.push("4aa110".into());
        log.push("5388d0".into());
        log.push("4ec8e0".into());
        if dword_729290 == 0 {
            log.push("load:qfs".into());
            log.push("load:fsh".into());
            dword_729290 = 1;
        }
        log.push("484930".into());
    }
    let word26 = 100;
    let word28 = word26;
    log.push("492020".into());
    items.racenow_first &= 0x7F;
    log.push("491cb0:1".into());
    let return_value = if callback_present {
        log.push("callback".into());
        callback_return
    } else {
        0
    };
    log.push("4ebb60".into());
    log.push(format!("41fe10:{}", word30 >> 16));
    if dword_7c4bec > 1 {
        items.credits |= 1;
    }
    if dword_7c4bec < 2 {
        items.commpan |= 0x81;
    }
    if dword_7c4bf4 == 4 {
        items.racenow2 |= 0x81;
    }
    log.push("491a00".into());
    log.push("552150".into());
    Sub4920f0Outcome {
        word26,
        word28,
        dword_729294: 0,
        word30_high: word30 >> 16,
        items,
        return_value,
        log,
    }
}

#[cfg(test)]
mod tests_4920f0 {
    use super::*;

    #[test]
    fn retail_align_upgrade34_sub_4920f0_menu_gate_flags_and_callback() {
        let items = Sub4920f0Items {
            racenow_first: 0xFF,
            credits: 0,
            commpan: 0,
            racenow2: 0,
        };
        let o = sub_4920f0_upgrade(1, 0, 2, 4, true, 0x77, 0x1234_5678, items);
        assert_eq!(o.word26, 100);
        assert_eq!(o.word28, 100);
        assert_eq!(o.dword_729294, 0);
        assert_eq!(o.word30_high, 0x1234);
        assert_eq!(o.return_value, 0x77);
        assert_eq!(o.items.racenow_first, 0x7F);
        assert_eq!(o.items.credits, 1);
        assert_eq!(o.items.commpan, 0);
        assert_eq!(o.items.racenow2, 0x81);
        assert!(!o.log.iter().any(|s| s == "4ec880"));
        assert!(o.log.contains(&"callback".to_string()));

        let o = sub_4920f0_upgrade(0, 0, 0, 0, false, 0x77, 0, items);
        assert_eq!(o.return_value, 0);
        assert_eq!(o.items.commpan, 0x81);
        assert_eq!(o.items.racenow2, 0);
        assert_eq!(
            &o.log[0..5],
            &[
                "4ec880".to_string(),
                "4aa110".to_string(),
                "5388d0".to_string(),
                "4ec8e0".to_string(),
                "load:qfs".to_string()
            ]
        );
    }
}
