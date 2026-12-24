//! Round 55: full retail models for eight remaining partial ledger rows in
//! `0x0040EBA0..=0x0042B920`, re-derived from the IDA disassembly and
//! `re/decompiled/all/`.
//!
//! Every function here keeps the control flow of the original: gates, early
//! returns, x87 clamp chains, callback effects and global writes are explicit
//! inputs/outputs so they can be asserted without a live engine.

#![allow(dead_code, clippy::too_many_arguments, clippy::needless_range_loop)]

// ---------------------------------------------------------------------------
// 0x0040EBA0 — speed-dependent yaw clamp and steering filter chain
// ---------------------------------------------------------------------------

/// Callbacks made by `sub_40EBA0` into the vehicle state machine.
///
/// `sub_40D550(a1, x)` and `sub_40D910(a1)` return a float in `st(0)`; the
/// caller stores that value into `[a1+0x430]`, optionally with its sign bit
/// flipped. `sub_40D6B0(a1)` is invoked last when `byte[a1+0x1F8] & 8`.
pub trait SineClampHost {
    fn d550(&mut self, value: f32) -> f32;
    fn d910(&mut self) -> f32;
    fn d6b0(&mut self);
}

/// Retail globals read by `sub_40EBA0` (all are f32 dwords except `two_pi`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SineClampConsts {
    pub c30: f32,
    pub cab4: f32,
    pub cab8: f32,
    pub cacc: f32,
    pub caa8: f32,
    pub cac8: f32,
    pub cac0: f32,
    pub cabc: f32,
    pub cab0: f32,
    pub caac: f32,
    pub max_vertical: f32,
    pub two_pi: f64,
}

impl SineClampConsts {
    #[allow(clippy::approx_constant)] // exact retail f64 constant, not std TAU
    pub const TEST: Self = Self {
        c30: 0.029_157_042_5,
        cab4: 1.0,
        cab8: 2.0,
        cacc: 1.0,
        caa8: 0.5,
        cac8: 1.0,
        cac0: 1.0,
        cabc: 0.5,
        cab0: 1.0,
        caac: 0.5,
        max_vertical: 16.410_9,
        two_pi: 6.283_185_3,
    };
}

/// Vehicle fields read by `sub_40EBA0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SineClampInput {
    pub field_19c: f32,
    pub field_43c: f32,
    pub field_444: f32,
    pub field_434: f32,
    pub field_804: f32,
    pub field_834: i32,
    pub flags_1f8: u8,
}

/// Fields written by `sub_40EBA0` plus the observed callback effects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SineClampOutput {
    pub field_428: f32,
    pub field_42c: i32,
    pub field_430: f32,
    pub field_2dc: i32,
    pub field_2e0: f32,
    pub field_2e4: i32,
    pub globals_zeroed: bool,
    pub d550_call: Option<f32>,
    pub d910_called: bool,
    pub d6b0_called: bool,
}

/// `sub_40EBA0` @ 0x0040EBA0.
///
/// The x87 sequence is: clamp `-flt_5CCB30 * dword_5CCAB4` to `±dword_5CCAB8`,
/// then to `±abs(field19c * dword_5CCACC)`; the sine term is
/// `sin(p * 2pi)` for `p >= 0` and `-sin((p + 1) * 2pi)` for `p < 0`
/// (the earlier partial model had this branch inverted). The sine is scaled by
/// `field43c` and clamped first to `±dword_5CCAA8` and then to
/// `±abs(field19c * dword_5CCAC8)`. Both position deltas go through the same
/// min/max clamp pattern, `field804` uses `min(|v|, flt_591690)`, and the
/// `field834` nonzero path flips the sign bit of the callback result.
pub fn sub_40eba0_upgrade(
    input: &SineClampInput,
    c: &SineClampConsts,
    host: &mut dyn SineClampHost,
) -> SineClampOutput {
    let clamp_pair = |v: f32, hi: f32| -> f32 {
        let upper = if v <= hi { v } else { hi };
        if upper >= -hi {
            upper
        } else {
            -hi
        }
    };

    let mut v28 = clamp_pair(-c.c30 * c.cab4, c.cab8);
    let v14 = (input.field_19c * c.cacc).abs();
    v28 = clamp_pair(v28, v14);

    let v10 = c.c30;
    let sine = if v10 >= 0.0 {
        (f64::from(v10) * c.two_pi).sin()
    } else {
        -((f64::from(v10) + 1.0) * c.two_pi).sin()
    };
    let mut v30 = (sine * f64::from(input.field_43c)) as f32;
    v30 = clamp_pair(v30, c.caa8);
    let v34 = (input.field_19c * c.cac8).abs();
    v30 = clamp_pair(v30, v34);

    let vc = input.field_444 - v28;
    let v2c = clamp_pair(-(vc * c.cac0), c.cabc);
    let v8 = input.field_434 - v30;
    let v20 = clamp_pair(-(v8 * c.cab0), c.caac);

    let mut v1c = input.field_804.abs();
    if v1c > c.max_vertical {
        v1c = c.max_vertical;
    }

    let mut d550_call = None;
    let mut d910_called = false;
    let mut d6b0_called = false;
    let v24;

    if input.field_834 == 0 {
        let v4 = v1c - input.field_43c;
        if v4 > 1.0 {
            d910_called = true;
            v24 = host.d910();
        } else {
            d550_call = Some(v4);
            v24 = -host.d550(v4);
        }
    } else {
        if -v1c < input.field_43c {
            d910_called = true;
            v24 = -host.d910();
        } else {
            d550_call = Some(0.0);
            v24 = -(-host.d550(0.0));
        }
    }

    if input.flags_1f8 & 8 != 0 {
        d6b0_called = true;
        host.d6b0();
    }

    SineClampOutput {
        field_428: v20,
        field_42c: 0,
        field_430: v24,
        field_2dc: 0,
        field_2e0: v2c,
        field_2e4: 0,
        globals_zeroed: true,
        d550_call,
        d910_called,
        d6b0_called,
    }
}

// ---------------------------------------------------------------------------
// 0x00413550 — speech bank slot lookup and parameter selection
// ---------------------------------------------------------------------------

/// Lookup-table entry stored at `dword_5CCB94 + 8*i` (base message and kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeechLookupEntry {
    pub base: i32,
    pub kind: i32,
}

/// Speech bank pointer globals used by `sub_413550`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeechBankGlobals {
    pub dispatch_special: i32,
    pub dispatch_normal: i32,
    pub cop_special: i32,
    pub cop_normal: i32,
}

/// Runtime scalar inputs of `sub_413550`.
pub struct SpeechRuntime<'a> {
    /// `dword_5AEBF4 != 0` gate; when false the function returns `result`.
    pub gate: bool,
    /// Incoming `eax` (`result` before the call).
    pub result: i32,
    /// Incoming `edx`: 0 dispatch, 1 cop, 2 helicopter, other indexed path.
    pub variant: i32,
    /// `*(a3 + 0x6C8)` when `a3 != 0`; only read on the indexed path and the
    /// `kind == 99` branch.
    pub race_index: Option<i32>,
    /// Incoming `ebx`: entry id into `dword_5CCB94` (also the special-id set).
    pub special_id: u32,
    /// `a3` stored in the request's trailing context word.
    pub context: i32,
    /// `sub_5474D8(&entry, 0)`; receives the entry index.
    pub hash: &'a mut dyn FnMut(usize) -> u64,
}

/// The six log messages selected when the resolved bank pointer is negative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechLog {
    DispatchLocation,
    CopLocation,
    HelicopLocation,
    DispatchBanter,
    CopBanter,
    HelicopBanter,
}

/// The eight-dword request passed to `sub_525210`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeechRequest {
    pub message_id: i32,
    pub volume: u32,
    pub rate: u32,
    pub pitch: u32,
    pub bank: i32,
    pub reserved: u32,
    pub command: u32,
    pub context: i32,
}

/// Outcome of `sub_413550`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechOutcome {
    /// `dword_5AEBF4 == 0`: returns the incoming `result` unchanged.
    Unchanged(i32),
    /// Lookup entry `base == -1`: returns `a4` without calling `sub_525210`.
    EarlyReturn(i32),
    /// Calls `sub_525210` with the fully built request; `log` is the message
    /// chosen when `bank < 0`.
    Call {
        request: SpeechRequest,
        log: Option<SpeechLog>,
    },
}

/// `sub_413550` @ 0x00413550.
///
/// Differences from the earlier partial model: the `dword_5AEBF4` gate, the
/// `base == -1` early return, the three lookup kinds (`97`, `99`, hash), the
/// `a4 in {15,16,138,139}` special override, the `variant == 2` command 6 and
/// the negative-bank logs are all part of the flow.
pub fn sub_413550_upgrade(
    rt: &mut SpeechRuntime<'_>,
    banks: &SpeechBankGlobals,
    indexed_banks: &[i32],
    lookup: &[SpeechLookupEntry],
    dword_5ace24: i32,
    dword_5ccdfc: i32,
) -> SpeechOutcome {
    if !rt.gate {
        return SpeechOutcome::Unchanged(rt.result);
    }
    let a4 = rt.special_id as i32;
    let mut special = rt.result != 0;
    let message_id;

    if rt.result != 0 {
        message_id = a4;
    } else {
        let entry = lookup[a4 as usize];
        if entry.base == -1 {
            return SpeechOutcome::EarlyReturn(a4);
        }
        message_id = if entry.kind == 97 {
            dword_5ace24.wrapping_add(entry.base)
        } else if entry.kind == 99 {
            let v6 = match rt.race_index {
                Some(idx) => dword_5ccdfc.wrapping_add(idx) % 8,
                None => 0,
            };
            entry.base.wrapping_add(v6)
        } else {
            let rem = (rt.hash)(rt.special_id as usize) % (entry.kind as u32 as u64);
            entry.base.wrapping_add(rem as i32)
        };
    }
    if matches!(a4, 15 | 16 | 138 | 139) {
        special = true;
    }

    let (command, volume, rate, pitch, bank) = if rt.variant == 0 {
        (
            5,
            115,
            64,
            49152,
            if special {
                banks.dispatch_special
            } else {
                banks.dispatch_normal
            },
        )
    } else if rt.variant == 2 {
        (
            6,
            127,
            64,
            0,
            if special {
                banks.cop_special
            } else {
                banks.cop_normal
            },
        )
    } else {
        let idx = rt.race_index.unwrap_or(0) % 8;
        let base = [11u32, 13, 12, 11, 13, 12, 11, 12][idx as usize];
        let slot = base + if special { 12 } else { 0 };
        let rate = if matches!(idx, 3 | 4 | 5) { 80 } else { 64 };
        (5, 127, rate, 0x3FFF, indexed_banks[(slot as usize) * 3])
    };

    let request = SpeechRequest {
        message_id,
        volume,
        rate,
        pitch,
        bank,
        reserved: 0,
        command,
        context: rt.context,
    };
    let log = if bank >= 0 {
        None
    } else {
        match (special, rt.variant) {
            (true, 0) => Some(SpeechLog::DispatchLocation),
            (true, 1) => Some(SpeechLog::CopLocation),
            (true, 2) => Some(SpeechLog::HelicopLocation),
            (false, 0) => Some(SpeechLog::DispatchBanter),
            (false, 1) => Some(SpeechLog::CopBanter),
            (false, 2) => Some(SpeechLog::HelicopBanter),
            _ => None,
        }
    };
    SpeechOutcome::Call { request, log }
}

// ---------------------------------------------------------------------------
// 0x004200A0 — menu movie selection and camera-state hand-off
// ---------------------------------------------------------------------------

/// One external call performed by `sub_4200A0`, in program order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovieAction {
    Call41F540(i32),
    Call4209D0(i32),
    Call421720 { a1: i32, a2: i32 },
    Call54A5F0(i32),
    Call54A4C0 { eax: i32, edx: i32, ecx: i32 },
    Call41F4C0 { eax: i32, edx: i32 },
}

/// Inputs of `sub_4200A0`.
#[derive(Clone, Copy, Debug)]
pub struct MovieInputs<'a> {
    pub result: i32,
    pub a2: i32,
    pub a4: i32,
    pub dword_7c3ce4: i32,
    pub dword_7c3cf8: i32,
    pub dword_7c3cec: i32,
    pub dword_5cea5c: i32,
    pub dword_7c3cf4: i32,
    pub dword_7c3ce8: i32,
    pub dword_5aebf8: i32,
    pub dword_5ceb90: i32,
    /// `sub_4FC9D0()` prefix used by every `%s....asf` format.
    pub base: &'a str,
    /// Return value of `sub_5474D8(...)`.
    pub hash: u32,
}

/// Return values observed from the external calls.
#[derive(Clone, Copy, Debug, Default)]
pub struct MovieCallReturns {
    pub call_4209d0: i32,
    pub call_421720: i32,
    pub call_54a4c0: i32,
    pub call_41f4c0_last: i32,
}

/// Resulting globals, filename write, call sequence and return value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovieOutcome {
    /// `dword_5ADCF0` write (camera state), when the state-1 path runs.
    pub camera_state: Option<i32>,
    /// `unk_5CEA90` formatted name, when a branch actually writes it.
    pub filename: Option<String>,
    /// `dword_5ADCE8` delay write.
    pub delay: Option<i32>,
    /// `dword_5CEA70` play kind write.
    pub play_kind: Option<u32>,
    pub actions: Vec<MovieAction>,
    pub return_value: i32,
}

/// `sub_4200A0` @ 0x004200A0.
///
/// The earlier partial model stopped at the selection table. The full flow also
/// has: the `dword_7C3CE4 == 1` camera mapping with `sub_41F540(a2)` plus
/// `sub_4209D0(state)`; the optional `sub_421720(result, a2)` update; the exit
/// when `dword_5AEBF8 == 0`; the default movie switch case that sets delay 32
/// and play kind 1 without rewriting the name; the code 93 delay that the
/// disassembly loads as `edx = 16` before `sprintf_`; and the common tail
/// `54A5F0(0)`, `54A4C0`, `41F4C0(1,0)`, `54A5F0(0x7F)`, `41F4C0(0x64,a2)`.
pub fn sub_4200a0_upgrade(input: &MovieInputs<'_>, ret: &MovieCallReturns) -> MovieOutcome {
    let mut actions = Vec::new();

    if input.dword_7c3ce4 == 1 {
        let v4 = if input.a4 != 0 {
            input.dword_7c3cf8
        } else {
            input.dword_7c3cec
        };
        let camera_state = if v4 == 0 {
            -2
        } else if v4 == 1 {
            -1
        } else {
            v4 - 1
        };
        actions.push(MovieAction::Call41F540(input.a2));
        actions.push(MovieAction::Call4209D0(camera_state));
        return MovieOutcome {
            camera_state: Some(camera_state),
            filename: None,
            delay: None,
            play_kind: None,
            actions,
            return_value: ret.call_4209d0,
        };
    }

    let mut result = input.result;
    if input.dword_5cea5c != 0 {
        actions.push(MovieAction::Call421720 {
            a1: result,
            a2: input.a2,
        });
        result = ret.call_421720;
    }
    if input.dword_5aebf8 == 0 {
        return MovieOutcome {
            camera_state: None,
            filename: None,
            delay: None,
            play_kind: None,
            actions,
            return_value: result,
        };
    }

    let mut filename = None;
    let mut delay = None;
    let mut play_kind = None;

    if input.a4 != 0 {
        if input.dword_7c3cf4 != 0 {
            filename = match input.dword_7c3cf4 {
                1 => Some(format!("{}menu1.asf", input.base)),
                2 => Some(format!("{}menu2.asf", input.base)),
                3 => Some(format!("{}menu3.asf", input.base)),
                4 => Some(format!("{}menu4.asf", input.base)),
                5 => Some(format!("{}show.asf", input.base)),
                6 => Some(format!("{}garage1.asf", input.base)),
                7 => Some(format!("{}credits.asf", input.base)),
                _ => None,
            };
            // Also the switch default jumps to delay 32 plus play kind 1.
            delay = Some(32);
            play_kind = Some(1);
        } else if input.result == 93 {
            filename = Some(format!("{}show.asf", input.base));
            delay = Some(16);
            play_kind = Some(1);
        } else if input.result == 92 {
            filename = Some(format!("{}credits.asf", input.base));
            delay = Some(64);
            play_kind = Some(1);
        } else if input.result == 94 {
            filename = Some(format!("{}garage1.asf", input.base));
            delay = Some(128);
            play_kind = Some(1);
        } else {
            filename = Some(format!("{}menu{}.asf", input.base, (input.hash & 3) + 1));
            delay = Some(32);
            play_kind = Some(1);
        }
    } else {
        let id = if input.dword_7c3ce8 != 0 {
            input.dword_7c3ce8 as u32
        } else {
            (input.hash & 0xF) + 1
        };
        filename = Some(format!("{}game{}.asf", input.base, id));
        play_kind = Some(2);
    }

    actions.push(MovieAction::Call54A5F0(0));
    actions.push(MovieAction::Call54A4C0 {
        eax: input.dword_5ceb90,
        edx: 0,
        ecx: 0,
    });
    actions.push(MovieAction::Call41F4C0 { eax: 1, edx: 0 });
    actions.push(MovieAction::Call54A5F0(0x7F));
    actions.push(MovieAction::Call41F4C0 {
        eax: 100,
        edx: input.a2,
    });

    MovieOutcome {
        camera_state: None,
        filename,
        delay,
        play_kind,
        actions,
        return_value: ret.call_41f4c0_last,
    }
}

// ---------------------------------------------------------------------------
// 0x0041BD90 — language timing table expansion into 4-byte menu entries
// ---------------------------------------------------------------------------

/// `sub_41BD90` language table address and item count for `dword_7C4CE4`.
/// The previous partial model returned `None` for selectors 5 and 6; the
/// disassembly loads `aJ` (0x5AD188) and `a8` (0x5ACF88) respectively.
pub fn sub_41bd90_language_table(selector: i32) -> Option<(u32, i32)> {
    Some(match selector {
        0 => (0x005A_D058, 11),
        1 => (0x005A_D228, 10),
        2 => (0x005A_CEB8, 13),
        3 => (0x005A_D108, 8),
        4 => (0x005A_D2C8, 11),
        5 => (0x005A_D188, 10),
        6 => (0x005A_CF88, 13),
        10 => (0x005A_D378, 11),
        11 => (0x005A_D4E8, 22),
        12 => (0x005A_D778, 15),
        13 => (0x005A_D988, 15),
        14 => (0x005A_D428, 12),
        15 => (0x005A_D648, 19),
        16 => (0x005A_D868, 18),
        17 => (0x005A_DA78, 12),
        18 => (0x005A_DB38, 26),
        _ => return None,
    })
}

/// One 4-byte entry produced by `sub_41BD90`: word at +0, flag byte at +1,
/// kind byte at +2, group byte at +3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    pub value: u16,
    pub flags: u8,
    pub kind: u8,
    pub group: u8,
}

/// Outcome of the language-table expansion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuBuildResult {
    pub entries: Vec<MenuEntry>,
    /// Whether the table was applied (`table_count > 0 && count >= total`).
    pub applied: bool,
    /// Last loop index returned in `eax` when applied (0 otherwise).
    pub last_index: i32,
    /// `dword_5CD09C` is reassigned to the same buffer (`sub_545990`), and
    /// `dword_65A9D0` is written back with the unchanged count.
    pub writes_buffer_and_count: bool,
}

/// `sub_41BD90` @ 0x0041BD90.
///
/// `table` is the selected `[i16; 8]` group table (`v29`); `selector` is
/// `dword_7C4CE4`; `count` is `dword_65A9D0`; `category_mode` is
/// `dword_5ACEB4`; `is_type2(jj)` reports whether either byte at
/// `dword_64F1A4 + 84*jj + 80` or `+81` equals 2. All passes (group ranges,
/// gap filling, backwards renumbering, 125/250/375/500 or
/// 100/201/301/402 classification, even/odd word mapping and the 20-entry
/// flag-run cleanup) are reproduced.
pub fn sub_41bd90_upgrade(
    selector: i32,
    count: i32,
    table: &[[i16; 8]],
    category_mode: i32,
    is_type2: impl Fn(usize) -> bool,
) -> MenuBuildResult {
    let n = count.max(0) as usize;
    let mut entries: Vec<MenuEntry> = (0..n)
        .map(|_| MenuEntry {
            value: 0xFFFF,
            flags: 0,
            kind: 1,
            group: 0,
        })
        .collect();

    let (table_ptr, table_count) = match sub_41bd90_language_table(selector) {
        Some((ptr, cnt)) => (ptr, cnt),
        None => (0, 0),
    };
    let mut applied = false;
    let mut last_index = 0i32;

    if table_count > 0 && count >= i32::from(table[(table_count - 1) as usize][1]) {
        applied = true;
        let tc = table_count as usize;

        for j in 0..tc {
            let mut k = i32::from(table[j][0]);
            let end = i32::from(table[j][1]);
            while k < end {
                entries[k as usize].group = (j + 1) as u8;
                entries[k as usize].kind = 0;
                k += 1;
            }
        }

        let mut running_group: u8 = 1;
        let mut running_count = 1i32;
        for m in 0..n {
            if entries[m].kind != 0 {
                entries[m].group = running_group;
                entries[m].value = running_count as u16;
                running_count += 1;
            } else {
                running_group = entries[m].group;
                running_count = 1;
            }
        }

        let mut v35 = 1024i32;
        let mut v28 = 0i32;
        let mut v38 = table_count as u8;
        for idx in (0..n).rev() {
            let w = i32::from(entries[idx].value as i16);
            if w <= 0 {
                v35 = 1;
                v28 = 0;
                v38 = entries[idx].group;
            } else {
                if v28 == 0 {
                    v28 = (w + 1) / 2;
                }
                if w > v28 {
                    entries[idx].group = v38;
                    entries[idx].value = v35 as u16;
                    v35 += 1;
                }
            }
        }

        for idx in 0..n.saturating_sub(1) {
            let w = i32::from(entries[idx].value as i16);
            if w > 0 {
                entries[idx].kind = if category_mode == 1 {
                    if w > 500 {
                        9
                    } else if w > 375 {
                        8
                    } else if w > 250 {
                        7
                    } else if w > 125 {
                        6
                    } else {
                        1
                    }
                } else if w > 402 {
                    5
                } else if w > 301 {
                    4
                } else if w > 201 {
                    3
                } else if w > 100 {
                    2
                } else {
                    1
                };
            }
        }

        for jj in 0..n {
            let group_idx = entries[jj].group as i32 - 1;
            let row = &table[group_idx as usize];
            let odd = jj & 1 != 0;
            let kind = entries[jj].kind;
            if kind != 0 {
                if kind == 1 {
                    entries[jj].value = row[if odd { 4 } else { 5 }] as u16;
                } else if row[6] == -1 {
                    entries[jj].kind = 1;
                    entries[jj].value = row[if odd { 4 } else { 5 }] as u16;
                } else {
                    entries[jj].value = row[if odd { 6 } else { 7 }] as u16;
                }
            } else {
                entries[jj].value = row[if odd { 2 } else { 3 }] as u16;
            }
            if is_type2(jj) {
                entries[jj].flags |= 2;
            }
        }

        let mut in_run = 0i32;
        let mut v33 = 0i32;
        let mut v32 = 0i32;
        for kk in 0..n {
            if in_run != 0 {
                if entries[kk].flags & 2 != 0 {
                    v33 += 1;
                } else {
                    if v33 - v32 < 20 {
                        for mm in v32..=v33 {
                            entries[mm as usize].flags &= !2;
                        }
                    }
                    in_run = 0;
                }
            } else if entries[kk].flags & 2 != 0 {
                in_run = 1;
                v33 = kk as i32;
                v32 = kk as i32;
            }
            last_index = kk as i32;
        }
    }

    let _ = table_ptr;
    MenuBuildResult {
        entries,
        applied,
        last_index,
        writes_buffer_and_count: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct RecordingHost {
        d550: Vec<f32>,
        d910: Vec<f32>,
        d6b0_calls: u32,
    }

    impl SineClampHost for RecordingHost {
        fn d550(&mut self, value: f32) -> f32 {
            self.d550.push(value);
            value + 0.25
        }
        fn d910(&mut self) -> f32 {
            self.d910.push(1.0);
            0.75
        }
        fn d6b0(&mut self) {
            self.d6b0_calls += 1;
        }
    }

    fn base_sine_input() -> SineClampInput {
        SineClampInput {
            field_19c: 0.5,
            field_43c: 0.1,
            field_444: 1.0,
            field_434: 0.2,
            field_804: 0.5,
            field_834: 0,
            flags_1f8: 0,
        }
    }

    #[test]
    #[allow(clippy::approx_constant)] // exact retail f64 constant, not std TAU
    fn sub_40eba0_upgrade_sine_branch_clamps_and_callbacks() {
        let c = SineClampConsts::TEST;
        let input = base_sine_input();
        let mut host = RecordingHost::default();
        let out = sub_40eba0_upgrade(&input, &c, &mut host);

        // Positive phase uses sin(p*2pi), scaled by field_43c, clamped to 0.5.
        let expected_sine = ((0.029_157_042_5f64) * 6.283_185_3).sin() as f32;
        let expected_v30 = expected_sine * 0.1;
        let expected_v28 = -0.029_157_042_5f32;
        let expected_v2c = (-(1.0f32 - expected_v28)).clamp(-0.5, 0.5);
        let expected_v20 = (-(0.2f32 - expected_v30)).clamp(-0.5, 0.5);
        assert!((out.field_2e0 - expected_v2c).abs() < 1e-6);
        assert_eq!(out.d550_call, Some(0.5 - 0.1));
        assert!(!out.d910_called);
        assert_eq!(host.d550.len(), 1);
        assert_eq!(host.d6b0_calls, 0);
        assert_eq!((out.field_42c, out.field_2dc, out.field_2e4), (0, 0, 0));
        assert!((out.field_428 - expected_v20).abs() < 1e-6);
        assert!((out.field_430 + 0.65).abs() < 1e-6);
        assert!(out.globals_zeroed);

        // Negative phase is -sin((p+1)*2pi): with c30 negative sin(0) == 0.
        let mut neg = c;
        neg.c30 = -0.25;
        let mut host = RecordingHost::default();
        let out = sub_40eba0_upgrade(&input, &neg, &mut host);
        assert!((out.field_2e0 + 0.5).abs() < 1e-6);
        assert!((out.field_430 + 0.65).abs() < 1e-6);

        // field_834 nonzero path: -|field804| < field43c -> d910 result negated.
        let mut input910 = base_sine_input();
        input910.field_834 = 1;
        input910.field_43c = 1.0;
        let mut host = RecordingHost::default();
        let out = sub_40eba0_upgrade(&input910, &c, &mut host);
        assert!(out.d910_called);
        assert_eq!(host.d910.len(), 1);
        assert_eq!(out.field_430, -0.75);

        // field_834 nonzero, -|field804| >= field43c: -( -d550(0) ) = d550(0).
        let mut input550 = base_sine_input();
        input550.field_834 = 1;
        input550.field_43c = -1.0;
        input550.flags_1f8 = 8;
        let mut host = RecordingHost::default();
        let out = sub_40eba0_upgrade(&input550, &c, &mut host);
        assert_eq!(out.d550_call, Some(0.0));
        assert_eq!(host.d550.len(), 1);
        assert_eq!(host.d6b0_calls, 1);
        assert_eq!(out.field_430, 0.25);

        // |field804| is clamped to max_vertical before the difference.
        let mut high = base_sine_input();
        high.field_804 = 100.0;
        high.field_43c = 16.0;
        let mut host = RecordingHost::default();
        let out = sub_40eba0_upgrade(&high, &c, &mut host);
        assert_eq!(out.d550_call, Some(16.410_9f32 - 16.0));
    }

    #[test]
    fn sub_413550_upgrade_gate_lookup_params_and_logs() {
        let banks = SpeechBankGlobals {
            dispatch_special: 111,
            dispatch_normal: 112,
            cop_special: 121,
            cop_normal: 122,
        };
        let indexed: Vec<i32> = (0..100).map(|i| i as i32).collect();
        let mut lookup = vec![
            SpeechLookupEntry { base: 10, kind: 97 },
            SpeechLookupEntry { base: 20, kind: 99 },
            SpeechLookupEntry { base: 30, kind: 50 },
            SpeechLookupEntry { base: -1, kind: 0 },
        ];
        lookup.resize(200, SpeechLookupEntry { base: 0, kind: 97 });
        lookup[15].base = 15;

        // gate off returns result unchanged.
        let mut hash = |_| 7u64;
        let mut rt = SpeechRuntime {
            gate: false,
            result: 5,
            variant: 0,
            race_index: None,
            special_id: 0,
            context: 0,
            hash: &mut hash,
        };
        assert_eq!(
            sub_413550_upgrade(&mut rt, &banks, &indexed, &lookup, 1000, 2000),
            SpeechOutcome::Unchanged(5)
        );

        // kind 97 adds dword_5ACE24; variant 0 command 5 vol 115 rate 64 pitch 49152.
        let mut hash = |_| 7u64;
        let mut rt = SpeechRuntime {
            gate: true,
            result: 0,
            variant: 0,
            race_index: Some(3),
            special_id: 0,
            context: 77,
            hash: &mut hash,
        };
        match sub_413550_upgrade(&mut rt, &banks, &indexed, &lookup, 1000, 2000) {
            SpeechOutcome::Call { request, log } => {
                assert_eq!(request.message_id, 1010);
                assert_eq!(
                    (request.command, request.volume, request.rate, request.pitch),
                    (5, 115, 64, 49152)
                );
                assert_eq!(request.bank, 112);
                assert_eq!(request.context, 77);
                assert_eq!(log, None);
            }
            other => panic!("unexpected {other:?}"),
        }
        // special id 15 overrides result==0 path and selects special bank.
        let mut hash = |_| 7u64;
        let mut rt = SpeechRuntime {
            gate: true,
            result: 0,
            variant: 0,
            race_index: Some(3),
            special_id: 15,
            context: 0,
            hash: &mut hash,
        };
        match sub_413550_upgrade(&mut rt, &banks, &indexed, &lookup, 1000, 2000) {
            SpeechOutcome::Call { request, log } => {
                assert_eq!(request.message_id, 1015);
                assert_eq!(request.bank, 111);
                assert_eq!(log, None);
            }
            other => panic!("unexpected {other:?}"),
        }

        // base == -1 returns a4 without a call.
        let mut hash = |_| 7u64;
        let mut rt = SpeechRuntime {
            gate: true,
            result: 0,
            variant: 0,
            race_index: None,
            special_id: 3,
            context: 0,
            hash: &mut hash,
        };
        assert_eq!(
            sub_413550_upgrade(&mut rt, &banks, &indexed, &lookup, 1000, 2000),
            SpeechOutcome::EarlyReturn(3)
        );

        // kind 99: (dword_5CCDFC + race_index) % 8.
        let mut hash = |_| 7u64;
        let mut rt = SpeechRuntime {
            gate: true,
            result: 0,
            variant: 0,
            race_index: Some(5),
            special_id: 1,
            context: 0,
            hash: &mut hash,
        };
        match sub_413550_upgrade(&mut rt, &banks, &indexed, &lookup, 1000, 2000) {
            SpeechOutcome::Call { request, .. } => {
                assert_eq!(request.message_id, 20 + (2000 + 5) % 8)
            }
            other => panic!("unexpected {other:?}"),
        }

        // hash-kind: base + 64-bit remainder mod kind.
        let mut hash = |_| 123u64;
        let mut rt = SpeechRuntime {
            gate: true,
            result: 0,
            variant: 0,
            race_index: None,
            special_id: 2,
            context: 0,
            hash: &mut hash,
        };
        match sub_413550_upgrade(&mut rt, &banks, &indexed, &lookup, 1000, 2000) {
            SpeechOutcome::Call { request, .. } => assert_eq!(request.message_id, 30 + 23),
            other => panic!("unexpected {other:?}"),
        }

        // result != 0 uses a4 as message id and forces the special bank.
        let mut hash = |_| 7u64;
        let mut rt = SpeechRuntime {
            gate: true,
            result: 9,
            variant: 2,
            race_index: None,
            special_id: 0,
            context: 0,
            hash: &mut hash,
        };
        match sub_413550_upgrade(&mut rt, &banks, &indexed, &lookup, 1000, 2000) {
            SpeechOutcome::Call { request, log } => {
                assert_eq!(request.message_id, 0);
                assert_eq!(
                    (request.command, request.volume, request.rate, request.pitch),
                    (6, 127, 64, 0)
                );
                assert_eq!(request.bank, 121);
                assert_eq!(log, None);
            }
            other => panic!("unexpected {other:?}"),
        }

        // Indexed path: race_index%8 picks slot and rate.
        let mut rt = SpeechRuntime {
            gate: true,
            result: 0,
            variant: 1,
            race_index: Some(4),
            special_id: 2,
            context: 0,
            hash: &mut hash,
        };
        match sub_413550_upgrade(&mut rt, &banks, &indexed, &lookup, 1000, 2000) {
            SpeechOutcome::Call { request, .. } => {
                assert_eq!(request.rate, 80);
                assert_eq!(request.pitch, 0x3FFF);
                assert_eq!(request.bank, 3 * 13);
            }
            other => panic!("unexpected {other:?}"),
        }
        let mut rt = SpeechRuntime {
            gate: true,
            result: 0,
            variant: 1,
            race_index: Some(0),
            special_id: 2,
            context: 0,
            hash: &mut hash,
        };
        match sub_413550_upgrade(&mut rt, &banks, &indexed, &lookup, 1000, 2000) {
            SpeechOutcome::Call { request, .. } => {
                assert_eq!(request.rate, 64);
                assert_eq!(request.bank, 3 * 11);
            }
            other => panic!("unexpected {other:?}"),
        }

        // Negative banks select the exact log message.
        let neg_banks = SpeechBankGlobals {
            dispatch_special: -1,
            dispatch_normal: -1,
            cop_special: -1,
            cop_normal: -1,
        };
        let neg_indexed = vec![-1i32; 100];
        let mut hash = |_| 7u64;
        let cases = [
            (true, 0, SpeechLog::DispatchLocation),
            (true, 1, SpeechLog::CopLocation),
            (true, 2, SpeechLog::HelicopLocation),
            (false, 0, SpeechLog::DispatchBanter),
            (false, 1, SpeechLog::CopBanter),
            (false, 2, SpeechLog::HelicopBanter),
        ];
        for (special_case, variant, want) in cases {
            let mut rt = SpeechRuntime {
                gate: true,
                result: if special_case { 1 } else { 0 },
                variant,
                race_index: Some(0),
                special_id: if special_case { 0 } else { 0 },
                context: 0,
                hash: &mut hash,
            };
            match sub_413550_upgrade(&mut rt, &neg_banks, &neg_indexed, &lookup, 1000, 2000) {
                SpeechOutcome::Call { log, .. } => assert_eq!(log, Some(want)),
                other => panic!("unexpected {other:?}"),
            }
        }
        // variant other than 0..2 with negative bank logs nothing.
        let mut rt = SpeechRuntime {
            gate: true,
            result: 1,
            variant: 5,
            race_index: Some(0),
            special_id: 0,
            context: 0,
            hash: &mut hash,
        };
        match sub_413550_upgrade(&mut rt, &neg_banks, &neg_indexed, &lookup, 1000, 2000) {
            SpeechOutcome::Call { log, .. } => assert_eq!(log, None),
            other => panic!("unexpected {other:?}"),
        }
    }

    fn movie_base() -> MovieInputs<'static> {
        MovieInputs {
            result: 0,
            a2: 4,
            a4: 1,
            dword_7c3ce4: 0,
            dword_7c3cf8: 0,
            dword_7c3cec: 0,
            dword_5cea5c: 1,
            dword_7c3cf4: 0,
            dword_7c3ce8: 0,
            dword_5aebf8: 1,
            dword_5ceb90: 9,
            base: "C:/fmv/",
            hash: 5,
        }
    }

    #[test]
    fn sub_4200a0_upgrade_camera_mapping_calls_and_tables() {
        let ret = MovieCallReturns {
            call_4209d0: 42,
            call_421720: 55,
            call_54a4c0: 66,
            call_41f4c0_last: 77,
        };
        let mut input = movie_base();
        input.dword_7c3ce4 = 1;
        input.dword_7c3cf8 = 5;
        let out = sub_4200a0_upgrade(&input, &ret);
        assert_eq!(out.camera_state, Some(4));
        assert_eq!(out.return_value, 42);
        assert_eq!(
            out.actions,
            vec![MovieAction::Call41F540(4), MovieAction::Call4209D0(4)]
        );
        input.a4 = 0;
        input.dword_7c3cec = 1;
        let out = sub_4200a0_upgrade(&input, &ret);
        assert_eq!(out.camera_state, Some(-1));
        input.dword_7c3cec = 0;
        assert_eq!(sub_4200a0_upgrade(&input, &ret).camera_state, Some(-2));

        // 5AEBF8 == 0 returns after optional 421720.
        let mut off = movie_base();
        off.dword_5aebf8 = 0;
        let out = sub_4200a0_upgrade(&off, &ret);
        assert_eq!(out.return_value, 55);
        assert_eq!(out.actions, vec![MovieAction::Call421720 { a1: 0, a2: 4 }]);
        off.dword_5cea5c = 0;
        let out = sub_4200a0_upgrade(&off, &ret);
        assert_eq!(out.return_value, 0);
        assert!(out.actions.is_empty());
        assert_eq!((out.filename, out.delay, out.play_kind), (None, None, None));

        // movie switch 1..7 and default.
        let expected = [
            (1, "C:/fmv/menu1.asf"),
            (2, "C:/fmv/menu2.asf"),
            (3, "C:/fmv/menu3.asf"),
            (4, "C:/fmv/menu4.asf"),
            (5, "C:/fmv/show.asf"),
            (6, "C:/fmv/garage1.asf"),
            (7, "C:/fmv/credits.asf"),
        ];
        for (sel, name) in expected {
            let mut inp = movie_base();
            inp.dword_7c3cf4 = sel;
            let out = sub_4200a0_upgrade(&inp, &ret);
            assert_eq!(out.filename.as_deref(), Some(name));
            assert_eq!((out.delay, out.play_kind), (Some(32), Some(1)));
        }
        let mut inp = movie_base();
        inp.dword_7c3cf4 = 99;
        inp.result = 93;
        let out = sub_4200a0_upgrade(&inp, &ret);
        assert_eq!(out.filename, None);
        assert_eq!((out.delay, out.play_kind), (Some(32), Some(1)));

        // dword_7C3CF4 == 0 code cases, including the disassembled delay 16.
        let code_cases = [
            (93, "C:/fmv/show.asf", 16),
            (92, "C:/fmv/credits.asf", 64),
            (94, "C:/fmv/garage1.asf", 128),
        ];
        for (code, name, delay) in code_cases {
            let mut inp = movie_base();
            inp.result = code;
            let out = sub_4200a0_upgrade(&inp, &ret);
            assert_eq!(out.filename.as_deref(), Some(name));
            assert_eq!((out.delay, out.play_kind), (Some(delay), Some(1)));
        }
        let mut inp = movie_base();
        inp.hash = 0x1F;
        let out = sub_4200a0_upgrade(&inp, &ret);
        assert_eq!(out.filename.as_deref(), Some("C:/fmv/menu4.asf"));
        assert_eq!(out.delay, Some(32));

        // Game branch and the common call tail.
        let mut inp = movie_base();
        inp.a4 = 0;
        inp.hash = 0x1F;
        let out = sub_4200a0_upgrade(&inp, &ret);
        assert_eq!(out.filename.as_deref(), Some("C:/fmv/game16.asf"));
        assert_eq!((out.delay, out.play_kind), (None, Some(2)));
        assert_eq!(out.return_value, 77);
        assert_eq!(
            out.actions,
            vec![
                MovieAction::Call421720 { a1: 0, a2: 4 },
                MovieAction::Call54A5F0(0),
                MovieAction::Call54A4C0 {
                    eax: 9,
                    edx: 0,
                    ecx: 0
                },
                MovieAction::Call41F4C0 { eax: 1, edx: 0 },
                MovieAction::Call54A5F0(0x7F),
                MovieAction::Call41F4C0 { eax: 100, edx: 4 },
            ]
        );
        inp.dword_7c3ce8 = 7;
        let out = sub_4200a0_upgrade(&inp, &ret);
        assert_eq!(out.filename.as_deref(), Some("C:/fmv/game7.asf"));
    }

    fn group(start: i16, end: i16, other: [i16; 6]) -> [i16; 8] {
        [
            start, end, other[0], other[1], other[2], other[3], other[4], other[5],
        ]
    }

    /// Selector 3 is the smallest retail table (8 groups).
    fn table8() -> Vec<[i16; 8]> {
        vec![[0i16; 8]; 8]
    }

    #[test]
    fn sub_41bd90_upgrade_table_and_entry_mapping() {
        // Selector map, including the corrected selectors 5 and 6.
        assert_eq!(sub_41bd90_language_table(0), Some((0x005A_D058, 11)));
        assert_eq!(sub_41bd90_language_table(5), Some((0x005A_D188, 10)));
        assert_eq!(sub_41bd90_language_table(6), Some((0x005A_CF88, 13)));
        assert_eq!(sub_41bd90_language_table(18), Some((0x005A_DB38, 26)));
        assert_eq!(sub_41bd90_language_table(7), None);
        assert_eq!(sub_41bd90_language_table(19), None);

        // Three groups covering [0,3), [3,6) and [6,8); total is the end of
        // the last retail group (8), so count 8 is accepted.
        let mut table = table8();
        table[0] = group(0, 3, [100, 200, 300, 400, -2, 500]);
        table[1] = group(3, 6, [600, 700, 800, 900, 1000, -3]);
        table[7] = group(6, 8, [1000, 1001, 1002, 1003, 1004, 1005]);
        let r = sub_41bd90_upgrade(3, 8, &table, 0, |_| false);
        assert!(r.applied);
        assert_eq!(r.last_index, 7);
        assert!(r.writes_buffer_and_count);
        // kind 0 entries use word3 on even indices and word2 on odd indices.
        assert_eq!(r.entries[0].kind, 0);
        assert_eq!(r.entries[0].group, 1);
        assert_eq!(r.entries[0].value as i16, 200);
        assert_eq!(r.entries[1].value as i16, 100);
        assert_eq!(r.entries[2].value as i16, 200);
        assert_eq!(r.entries[3].group, 2);
        assert_eq!(r.entries[3].value as i16, 600);
        assert_eq!(r.entries[4].value as i16, 700);
        assert_eq!(r.entries[5].value as i16, 600);
        assert_eq!(r.entries[6].group, 8);
        assert_eq!(r.entries[6].value as i16, 1001);
        assert_eq!(r.entries[7].value as i16, 1000);

        // Count below the table total skips the expansion but still resets.
        let r = sub_41bd90_upgrade(3, 7, &table, 0, |_| false);
        assert!(!r.applied);
        assert_eq!(r.entries.len(), 7);
        assert!(r
            .entries
            .iter()
            .all(|e| e.value == 0xFFFF && e.kind == 1 && e.group == 0));

        // Selector 7 has zero table count and never applies.
        let r = sub_41bd90_upgrade(7, 8, &table, 0, |_| false);
        assert!(!r.applied);
        assert_eq!(r.last_index, 0);
    }

    #[test]
    fn sub_41bd90_upgrade_gap_fill_backwards_and_classification() {
        // Only entries 0..3 are covered; 3..8 are filled with sequential
        // values 1..5, then the backwards pass halves the count: values 4 and
        // 5 exceed half of 5 and move to group 8 with 1024/1025.
        let mut table = table8();
        table[0] = group(0, 3, [10, 10, 10, 10, 10, 10]);
        let r = sub_41bd90_upgrade(3, 8, &table, 0, |_| false);
        assert!(r.applied);
        assert_eq!(r.entries[0].kind, 0);
        assert_eq!(r.entries[3].kind, 1);
        assert_eq!(r.entries[3].group, 1);
        assert_eq!(r.entries[5].group, 1);
        for i in 0..6 {
            assert_eq!(r.entries[i].value, 10, "entry {i}");
        }
        assert_eq!(r.entries[6].group, 8);
        assert_eq!(r.entries[7].group, 8);
        assert_eq!(r.entries[6].kind, 5);
        assert_eq!(r.entries[7].kind, 1);
        assert_eq!(r.entries[6].value, 0);
        assert_eq!(r.entries[7].value, 0);
    }

    #[test]
    fn sub_41bd90_upgrade_category_modes() {
        // Entry 0 is covered; entries 1..600 are filled with 1..599 and the
        // backwards pass rewrites the upper half to 1024+ (all above 402).
        let mut table = table8();
        table[0] = group(0, 1, [0; 6]);
        let mode0 = sub_41bd90_upgrade(3, 600, &table, 0, |_| false);
        assert!(mode0.applied);
        let mut seen0 = [false; 10];
        for e in &mode0.entries {
            seen0[e.kind as usize] = true;
        }
        assert!(seen0[1] && seen0[2] && seen0[3] && seen0[5]);
        assert!(!seen0[4]);

        let mode1 = sub_41bd90_upgrade(3, 600, &table, 1, |_| false);
        let mut seen1 = [false; 10];
        for e in &mode1.entries {
            seen1[e.kind as usize] = true;
        }
        assert!(seen1[1] && seen1[6] && seen1[7] && seen1[9]);
        assert!(!seen1[8]);

        // Boundary values around the mode-1 thresholds (125/250/375/500)
        // come from the fill sequence itself: entries 125, 250 and 375.
        assert_eq!(mode1.entries[125].kind, 1); // value 125
        assert_eq!(mode1.entries[126].kind, 6); // value 126
        assert_eq!(mode1.entries[250].kind, 6);
        assert_eq!(mode1.entries[251].kind, 7);
        assert_eq!(mode1.entries[301].kind, 9); // rewritten (was 301)
    }

    #[test]
    fn sub_41bd90_upgrade_flag_runs() {
        let mut table = table8();
        table[0] = group(0, 25, [0; 6]);
        // Run of 21 flagged entries (indices 1..=21): difference 20 is not <20.
        let keep = sub_41bd90_upgrade(3, 25, &table, 0, |i| (1..=21).contains(&i));
        assert!(keep.applied);
        assert_eq!(keep.entries[0].flags, 0);
        for i in 1..=21 {
            assert_eq!(keep.entries[i].flags, 2, "entry {i}");
        }
        assert!(keep.entries[22..].iter().all(|e| e.flags == 0));

        // Run of 20 (indices 1..=20): difference 19 < 20 clears the whole run.
        let short = sub_41bd90_upgrade(3, 25, &table, 0, |i| (1..=20).contains(&i));
        assert!(short.entries.iter().all(|e| e.flags == 0));

        // A trailing run is never flushed after the loop.
        let trailing = sub_41bd90_upgrade(3, 25, &table, 0, |i| (22..=24).contains(&i));
        assert_eq!(trailing.entries[22].flags, 2);
        assert_eq!(trailing.entries[24].flags, 2);
    }
}
