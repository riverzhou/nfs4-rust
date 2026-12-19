//! Retail 4.50 function alignment batch 241.
//!
//! Every model below is derived from a Hex-Rays body under
//! `re/decompiled/all/` (index `re/decompiled/index.json`).  The doc comment
//! of each section names the original entry address (image base 0x00400000).
//! All addressed functions are `untouched`, non-library, non-thunk,
//! `decompiled_ok` rows of `docs/data/function_inventory.json` whose names do
//! not occur in the alignment ledger, the engine sources or any other pending
//! snippet.  Assertions pin the decompiled constants, field offsets and
//! arithmetic; helpers that stop at an OS/engine callback are marked `partial`
//! in the ledger and only model the deterministic part.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x00545640: aligned split-buffer layout (sound / stream helper)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub545640Layout {
    pub low_offset: u32,
    pub high_offset: u32,
    pub mid_bytes: u32,
    pub low_flags: u32,
    pub high_flags: u32,
    pub header_flags: u32,
    pub header_offset: u32,
    pub header_start: u32,
    pub header_end: u32,
    pub tag: u32,
    pub alignment: u32,
    pub gap: u32,
}

/// `sub_545640` @ `0x00545640`: the block layout.
///
/// The decompiled body builds a low block at `v26` (a4) with flags
/// `(a1 | 0x8000)`, a middle block at
/// `((a6 - 1 + a4 + 80 + a7 + 32) & ~(a6 - 1)) - 16`, and a high block at
/// `a4 + a3 - 32 - a7` with flags `(a1 | 0x8010)`.  `a8` sets bit 1 of the
/// second flag byte (0x200), `a10` sets bit 0 (0x100).  The header written at
/// `a4 + 16` stores tag 16979, `0x7fffffff` at +20, start/end at +8/+12 and
/// the two self pointers at +32/+36.  The final return reads `*(u32 *)(low
/// + 4)` (the stream token) which the decompiled body leaves to the allocator;
/// the deterministic part is returned here.
pub fn sub_545640_layout(
    a1: u32,
    a4: u32,
    a3: u32,
    a6: u32,
    a7: u32,
    a8: bool,
    a10: bool,
) -> Sub545640Layout {
    let mut flags = a1;
    if a8 {
        flags |= 0x200;
    }
    if a10 {
        flags |= 0x100;
    }
    let mask = a6.wrapping_sub(1);
    let low_offset = (mask
        .wrapping_add(a4)
        .wrapping_add(80)
        .wrapping_add(a7)
        .wrapping_add(32)
        & !mask)
        .wrapping_sub(16);
    let high_offset = a4.wrapping_add(a3).wrapping_sub(32).wrapping_sub(a7);
    let mid_bytes = high_offset.wrapping_sub(low_offset).wrapping_sub(16);
    Sub545640Layout {
        low_offset,
        high_offset,
        mid_bytes,
        low_flags: flags | 0x8000,
        high_flags: flags | 0x8010,
        header_flags: flags,
        header_offset: a4.wrapping_add(16),
        header_start: a4,
        header_end: high_offset,
        tag: 16979,
        alignment: a6,
        gap: a7,
    }
}

// ---------------------------------------------------------------------------
// 0x00534940: render descriptor kind -> code and allocation size
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub534940Descriptor {
    pub kind: u32,
    pub code: u32,
    pub flag: u8,
    pub row_bytes: u32,
    pub alloc_bytes: u32,
    pub width: u16,
    pub height: u16,
}

/// `sub_534940` @ `0x00534940`.
///
/// The switch over `*a2` accepts only 3, 4 and 6:
/// 3 -> (flag 1, code 126, 16 rows), 4 -> (0, 120, 16), 6 -> (0, 125, 32).
/// The allocation expression is `((row / 8) << 10) + 20`, giving 2068 bytes
/// for 16-row payloads and 4116 for 32-row payloads.  The header writes the
/// code at +0 and 32/32 at +4/+6.  Other kinds fall into the warning path
/// with a zero row size and are rejected here.
pub fn sub_534940_descriptor(kind: u32) -> Option<Sub534940Descriptor> {
    let (flag, code, row_bytes) = match kind {
        3 => (1u8, 126u32, 16u32),
        4 => (0u8, 120u32, 16u32),
        6 => (0u8, 125u32, 32u32),
        _ => return None,
    };
    Some(Sub534940Descriptor {
        kind,
        code,
        flag,
        row_bytes,
        alloc_bytes: ((row_bytes / 8) << 10) + 20,
        width: 32,
        height: 32,
    })
}

// ---------------------------------------------------------------------------
// 0x00533370: grid size clamp before allocating a square texture
// ---------------------------------------------------------------------------

/// `sub_533370` @ `0x00533370`: clamps the requested grid size to
/// `[max(entry[4], entry[7]), min(entry[5], entry[8])]` and returns the byte
/// size `4 * size * size + 20`.  The decompiled clamp is expressed as
/// `if requested >= lo { if requested <= hi { hi = requested } } else { hi =
/// lo }` which matters when the bounds are inverted; the same branch order is
/// kept here.  Allocation and the texture creation callback are outside this
/// pure helper.
pub fn sub_533370_clamp(lo_a: i32, lo_b: i32, hi_a: i32, hi_b: i32, requested: i32) -> (i32, u32) {
    let lo = lo_a.max(lo_b);
    let hi = hi_a.min(hi_b);
    let chosen = if requested < lo {
        lo
    } else if requested <= hi {
        requested
    } else {
        hi
    };
    let bytes = 4u32
        .wrapping_mul(chosen as u32)
        .wrapping_mul(chosen as u32)
        .wrapping_add(20);
    (chosen, bytes)
}

// ---------------------------------------------------------------------------
// 0x0055B4F0: nibble swap inside a half-size image payload
// ---------------------------------------------------------------------------

/// `sub_55B4F0` @ `0x0055B4F0`: the loop count is
/// `width * height / 2` and every output byte is
/// `((input >> 4) | (16 * (input & 0xF)))`.  The decompiled store writes at
/// `v7 + 15` where `v7` was pre-incremented, i.e. the byte immediately after
/// the object header at +16; only the transform is modelled.
pub fn sub_55b4f0_swap_nibbles(src: &[u8], width: i32, height: i32) -> Vec<u8> {
    let count = (width * height / 2).max(0) as usize;
    src.iter()
        .take(count)
        .map(|byte| (byte >> 4) | (byte << 4))
        .collect()
}

// ---------------------------------------------------------------------------
// 0x0055CEF0: per-slot thread layout
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55cef0Layout {
    pub stride: u32,
    pub base: u32,
    pub tick_slot: u32,
    pub event_slot: u32,
    pub timer_slot: u32,
    pub handler_slot: u32,
    pub initial_one: u32,
    pub initial_max: u32,
    pub thread_slot: u32,
}

/// `sub_55CEF0` @ `0x0055CEF0`: `v2 = 13 * a1`, `v4 = 8 * v2` (104 bytes per
/// slot).  The handler goes to `base + 4 + 21*4 = base + 88`, the bit `1` to
/// `+96` and `255` to `+100`; the tick high word is at +24, the event at +28,
/// the timer tick at +84 and the thread handle at +92.
pub fn sub_55cef0_layout(id: u32) -> Sub55cef0Layout {
    let stride = 104u32;
    let base = stride.wrapping_mul(id);
    Sub55cef0Layout {
        stride,
        base,
        tick_slot: base.wrapping_add(24),
        event_slot: base.wrapping_add(28),
        timer_slot: base.wrapping_add(84),
        handler_slot: base.wrapping_add(88),
        initial_one: 1,
        initial_max: 255,
        thread_slot: base.wrapping_add(92),
    }
}

// ---------------------------------------------------------------------------
// 0x0055EB10: TAPI connect decision
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55eb10Outcome {
    pub connected: bool,
    pub mode_flags: u8,
    pub post_action: bool,
}

/// `sub_55EB10` @ `0x0055EB10`: returns 0 when the line handle is -1,
/// `sub_58BD6F` fails, or the capability query (`sub_55ED20`) fails.  The
/// following request uses flags `4` when `dword_9EEB5C != 0` and `1`
/// otherwise.  A failed request returns 0; on success the optional
/// `dword_9EEB58` post action is run and 1 is returned.
pub fn sub_55eb10_outcome(
    handle_valid: bool,
    open_ok: bool,
    capability_ok: bool,
    mode_flag: bool,
    config_ok: bool,
    post_flag: bool,
) -> Sub55eb10Outcome {
    if !handle_valid || !open_ok || !capability_ok {
        return Sub55eb10Outcome {
            connected: false,
            mode_flags: 0,
            post_action: false,
        };
    }
    let mode_flags = if mode_flag { 4 } else { 1 };
    if !config_ok {
        return Sub55eb10Outcome {
            connected: false,
            mode_flags,
            post_action: false,
        };
    }
    Sub55eb10Outcome {
        connected: true,
        mode_flags,
        post_action: post_flag,
    }
}

// ---------------------------------------------------------------------------
// 0x0055B940: line-status classification into mode/retry messages
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub55b940Message {
    None,
    Retry,
    Mode,
    KeepPrevious,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55b940Outcome {
    pub returned: i32,
    pub code_5c5a20: i32,
    pub message: Sub55b940Message,
}

/// `sub_55B940` @ `0x0055B940`.
///
/// * no line service (`sub_55B040() == 0`) -> return 1, code -1, no message;
/// * status -2 -> clear code to 0 and the message;
/// * classifier -1 -> retry message and code -1;
/// * classifier 0 -> mode message and code 0;
/// * any other classifier -> flush (`sub_54FED0`): success clears; otherwise
///   the previous message is kept when non-null (code 0) or a retry message
///   is installed with code -1.
pub fn sub_55b940_outcome(
    available: bool,
    initial_status: i32,
    classify: i32,
    flush_ok: bool,
    has_previous_message: bool,
) -> Sub55b940Outcome {
    if !available {
        return Sub55b940Outcome {
            returned: 1,
            code_5c5a20: -1,
            message: Sub55b940Message::None,
        };
    }
    if initial_status == -2 {
        return Sub55b940Outcome {
            returned: 1,
            code_5c5a20: 0,
            message: Sub55b940Message::None,
        };
    }
    match classify {
        -1 => Sub55b940Outcome {
            returned: 1,
            code_5c5a20: -1,
            message: Sub55b940Message::Retry,
        },
        0 => Sub55b940Outcome {
            returned: 1,
            code_5c5a20: 0,
            message: Sub55b940Message::Mode,
        },
        _ => {
            if flush_ok {
                Sub55b940Outcome {
                    returned: 1,
                    code_5c5a20: 0,
                    message: Sub55b940Message::None,
                }
            } else if has_previous_message {
                Sub55b940Outcome {
                    returned: 1,
                    code_5c5a20: 0,
                    message: Sub55b940Message::KeepPrevious,
                }
            } else {
                Sub55b940Outcome {
                    returned: 1,
                    code_5c5a20: -1,
                    message: Sub55b940Message::Retry,
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00573DE0: display-mode default and error code selection
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub573de0Plan {
    pub height: i32,
    pub error_code: i32,
    pub result: i32,
}

/// `sub_573DE0` @ `0x00573DE0`: requested 0 becomes 480 and -1 becomes 768.
/// After `sub_580780(a1, height)` the first-run `sub_580620()` failure
/// returns 0.  Otherwise the error shown through `dword_9E7FF8(_, 2, 1)` is
/// 17 for height 502, 18 for 822, and otherwise 1 when the probe returned 0
/// or the probe value itself.  The function returns 1 after cleanup.
pub fn sub_573de0_plan(requested: i32, init_ok: bool, probe_result: i32) -> Sub573de0Plan {
    let height = match requested {
        0 => 480,
        -1 => 768,
        other => other,
    };
    if !init_ok {
        return Sub573de0Plan {
            height,
            error_code: 0,
            result: 0,
        };
    }
    let error_code = if height == 502 {
        17
    } else if height == 822 {
        18
    } else if probe_result == 0 {
        1
    } else {
        probe_result
    };
    Sub573de0Plan {
        height,
        error_code,
        result: 1,
    }
}

// ---------------------------------------------------------------------------
// 0x0051F270: result-code dispatch and selector fallback
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub51f270Action {
    ShowB90,
    ShowF800,
    ShowF3D0,
    Raw(u32),
}

/// `sub_51F270` @ `0x0051F270`: result 0 calls `sub_520B90`, 1 calls
/// `sub_51F800`, 2 calls `sub_51F3D0`; anything else is returned unchanged.
pub fn sub_51f270_dispatch(result: u32) -> Sub51f270Action {
    match result {
        0 => Sub51f270Action::ShowB90,
        1 => Sub51f270Action::ShowF800,
        2 => Sub51f270Action::ShowF3D0,
        other => Sub51f270Action::Raw(other),
    }
}

/// `v4 == -1` selects `v6[13]`, every other value is used as the index.
pub fn sub_51f270_selected_index(selector: i32, fallback: i32) -> i32 {
    if selector == -1 {
        fallback
    } else {
        selector
    }
}

// ---------------------------------------------------------------------------
// 0x0051C230: race state flag table (switch on a1 - 1)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub51c230Plan {
    pub calls: Vec<&'static str>,
    pub dword_5bf26c: Option<i32>,
    pub dword_853b24: Option<i32>,
    pub dword_853b1c: Option<i32>,
    pub dword_853b18: Option<i32>,
    pub dword_853b20: Option<i32>,
    pub dword_853b38: Option<i32>,
    pub dword_853b3c: Option<i32>,
    pub dword_8290a0: Option<i32>,
}

/// `sub_51C230` @ `0x0051C230`.
///
/// `case = a1 - 1` handles values 0..=6 (a1 1..=7).  The constants below are
/// copied from the six switch arms: case 0 clears `5BF26C/853B24`; case 1
/// sets `853B1C=1,853B18=1` and clears `853B24/853B20/853B3C/8290A0`; cases
/// 2/3 set `853B38` (case 2 uses the stale `v4`, supplied as `b38_case2`,
/// case 3 writes 2); case 4 writes 1 and conditionally calls `sub_420B90`
/// when `dword_5CEA70 == 3` and `sub_421720` when `dword_5CEA5C != 0`;
/// case 5 sets `853B18=1,853B20=1`; case 6 clears `853B20`.
pub fn sub_51c230_plan(
    a1: i32,
    dword_853b2c: i32,
    dword_5cea70: i32,
    dword_5cea5c: i32,
    b38_case2: i32,
) -> Sub51c230Plan {
    let mut p = Sub51c230Plan::default();
    match a1 - 1 {
        0 => {
            p.calls.push("sub_534570");
            if dword_853b2c == 0 {
                p.calls.push("sub_42E420");
            }
            p.dword_5bf26c = Some(0);
            p.dword_853b24 = Some(0);
            p.calls.push("sub_4C00F0");
            p.calls.push("sub_4DF600(1)");
            p.calls.push("sub_4DF6E0(28)");
            p.calls.push("sub_49EA00(27)");
        }
        1 => {
            p.calls.push("sub_534570");
            p.calls.push("sub_42E510");
            p.dword_853b1c = Some(1);
            p.dword_853b18 = Some(1);
            p.dword_853b24 = Some(0);
            p.dword_853b20 = Some(0);
            p.dword_853b3c = Some(0);
            p.dword_8290a0 = Some(0);
            p.calls.push("sub_4C0130");
            p.calls.push("sub_4DF6E0(28,1)");
        }
        2 => {
            p.calls.push("sub_534570");
            p.calls.push("sub_42E4A0");
            p.dword_853b24 = Some(0);
            p.dword_853b1c = Some(1);
            p.dword_853b20 = Some(0);
            p.dword_853b18 = Some(0);
            p.calls.push("sub_4C0130");
            p.calls.push("sub_52BAE0");
            p.dword_853b38 = Some(b38_case2);
        }
        3 => {
            p.calls.push("sub_534570");
            p.calls.push("sub_42E4A0");
            p.dword_853b24 = Some(0);
            p.dword_853b1c = Some(1);
            p.dword_853b20 = Some(0);
            p.dword_853b18 = Some(0);
            p.calls.push("sub_4C0130");
            p.calls.push("sub_52BAE0");
            p.dword_853b38 = Some(2);
        }
        4 => {
            p.calls.push("sub_534570");
            p.calls.push("sub_42E4A0");
            if dword_5cea70 == 3 {
                p.calls.push("sub_420B90");
            }
            if dword_5cea5c != 0 {
                p.calls.push("sub_421720");
            }
            p.dword_853b24 = Some(0);
            p.dword_853b1c = Some(1);
            p.dword_853b20 = Some(0);
            p.dword_853b18 = Some(0);
            p.calls.push("sub_4C0130");
            p.calls.push("sub_52BAE0");
            p.dword_853b38 = Some(1);
        }
        5 => {
            p.calls.push("sub_534570");
            p.calls.push("sub_42E510");
            p.calls.push("sub_52BAE0");
            p.calls.push("sub_4C0130");
            p.calls.push("sub_4DF6E0(28,1)");
            p.dword_853b24 = Some(0);
            p.dword_853b1c = Some(1);
            p.dword_853b18 = Some(1);
            p.dword_853b20 = Some(1);
        }
        6 => {
            p.calls.push("sub_534570");
            p.calls.push("sub_42E510");
            p.calls.push("sub_4C0130");
            p.calls.push("sub_4DF6E0(28)");
            p.dword_853b24 = Some(0);
            p.dword_853b1c = Some(1);
            p.dword_853b20 = Some(0);
            p.dword_853b18 = Some(1);
        }
        _ => {}
    }
    p
}

// ---------------------------------------------------------------------------
// 0x00520F20: startup fallback gate and ordered retry sequence
// ---------------------------------------------------------------------------

/// `sub_520F20` @ `0x00520F20`: the early-success branch is taken when
/// `dword_7C4BE4 == 0 && dword_7C4BEC > 1 && word_82650E != 0`; it sets
/// `dword_82581C = 1` and returns true.  This predicate returns that
/// early-success flag.
pub fn sub_520f20_early_success(dword_7c4be4: i32, dword_7c4bec: i32, word_82650e: u16) -> bool {
    !(dword_7c4be4 != 0 || dword_7c4bec <= 1 || word_82650e == 0)
}

/// The ordered tail of the slow path: stage 0 is
/// `4205E0,4F7340,41FDD0(100),4F7340`, stages 1..=5 each run a named call
/// then `4F7340`, and stage 6 optionally runs `51D4F0` when
/// `dword_7C4BEC > 1` before `521030,4F7340`.  `stop` is the first stage at
/// which `dword_82581C` is observed non-zero (6 = final check).
pub fn sub_520f20_sequence(stop: usize, dword_7c4bec: i32) -> Vec<&'static str> {
    let mut out = Vec::new();
    out.push("sub_4205E0");
    out.push("sub_4F7340");
    out.push("sub_41FDD0(100)");
    out.push("sub_4F7340");
    if stop == 0 {
        return out;
    }
    const STAGES: [&str; 5] = [
        "sub_42B920",
        "sub_51B890",
        "sub_5115F0",
        "sub_55FE60",
        "sub_459E60",
    ];
    for (index, stage) in STAGES.iter().enumerate() {
        out.push(stage);
        out.push("sub_4F7340");
        if stop == index + 1 {
            return out;
        }
    }
    if dword_7c4bec > 1 {
        out.push("sub_51D4F0");
    }
    out.push("sub_521030");
    out.push("sub_4F7340");
    out
}

// ---------------------------------------------------------------------------
// 0x00517680: UI message classification and box width
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub517680Message {
    None,
    Direct,
    AccountReset,
    NpsDll,
    Reboot,
    Resource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub517680Plan {
    pub message: Sub517680Message,
    pub width: u16,
}

/// `sub_517680` @ `0x00517680`: the nested signed comparisons select the
/// resource string and width 640, except code -106 which selects the account
/// reset text and width 1024.  Code 0 and -51 return directly without the
/// UI call.  -99 and -34 carry dedicated texts; all remaining non-zero codes
/// use the generic resource; -51 returns a1.
pub fn sub_517680_plan(code: i32) -> Sub517680Plan {
    let resource = Sub517680Plan {
        message: Sub517680Message::Resource,
        width: 640,
    };
    if code < -23 {
        if code < -51 {
            if code >= -106 {
                if code <= -106 {
                    return Sub517680Plan {
                        message: Sub517680Message::AccountReset,
                        width: 1024,
                    };
                }
                if code == -99 {
                    return Sub517680Plan {
                        message: Sub517680Message::NpsDll,
                        width: 640,
                    };
                }
            }
        } else {
            if code <= -51 {
                return Sub517680Plan {
                    message: Sub517680Message::Direct,
                    width: 640,
                };
            }
            if code == -34 {
                return Sub517680Plan {
                    message: Sub517680Message::Reboot,
                    width: 640,
                };
            }
        }
        resource
    } else if code != 0 {
        resource
    } else {
        Sub517680Plan {
            message: Sub517680Message::None,
            width: 640,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0051ACF0: team table / HUD probe plan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub51acf0Input {
    pub logged_in: bool,
    pub feature_enabled: bool,
    pub word146: u16,
    pub dword10_hi: i32,
    pub flags: u8,
    pub word132: u16,
    pub word134: u16,
    pub word136: u16,
    pub word138: u16,
    pub word140: u16,
    pub word142: u16,
    pub probe_148: bool,
    pub probe_156: bool,
    pub value_148: i32,
    pub value_156: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub51acf0Plan {
    pub active: bool,
    pub reset_colors: bool,
    pub top_draw: Option<i32>,
    pub team_draw: Option<i32>,
    pub second_draw: Option<i32>,
}

pub const SUB51ACF0_RESET_COLOR: i32 = -16777210;
pub const SUB51ACF0_RESET_BORDER: i32 = -16757826;

/// `sub_51ACF0` @ `0x0051ACF0`: an inactive/logged gate returns 0.  With
/// `word146 != 0` the top draw uses `(dword10_hi + 1)`; otherwise the two
/// reset calls use -16777210 (four times) and -16757826.  The team draw is
/// gated by flag bit 1 and either `probe_148 ? word136 : word132`, otherwise
/// by `word134`; the second draw mirrors that with flag bit 2, `probe_156 ?
/// word142 : word138`, otherwise `word140`.
pub fn sub_51acf0_plan(input: Sub51acf0Input) -> Sub51acf0Plan {
    if input.logged_in || !input.feature_enabled {
        return Sub51acf0Plan::default();
    }
    let mut plan = Sub51acf0Plan {
        active: true,
        ..Sub51acf0Plan::default()
    };
    if input.word146 != 0 {
        plan.top_draw = Some(input.dword10_hi + 1);
    } else {
        plan.reset_colors = true;
    }
    plan.team_draw = if input.flags & 2 != 0 {
        if input.probe_148 {
            (input.word136 != 0).then_some(input.value_148)
        } else {
            (input.word132 != 0).then_some(input.value_148)
        }
    } else {
        (input.word134 != 0).then_some(input.value_148)
    };
    plan.second_draw = if input.flags & 4 != 0 {
        if input.probe_156 {
            (input.word142 != 0).then_some(input.value_156)
        } else {
            (input.word138 != 0).then_some(input.value_156)
        }
    } else {
        (input.word140 != 0).then_some(input.value_156)
    };
    plan
}

// ---------------------------------------------------------------------------
// 0x0051AF50: key event -> invoke/cleanup outcome
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub51af50Outcome {
    Ignore,
    InvokeThenCleanup,
    CleanupOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub51af50Input {
    pub key: u16,
    pub flags: u8,
    pub has_dialog: bool,
    pub has_handler: bool,
    pub menu_active: bool,
    pub left_probe: bool,
    pub right_probe: bool,
}

pub const SUB51AF50_CLEANUP_ARGS: (u16, u16) = (37, 127);

/// `sub_51AF50` @ `0x0051AF50`: keys 0x4900/0x5000/0x5100 require flags bit
/// 1/2 and an object with a handler; key 0x4800 requires bit 1.  Key 0x0D
/// additionally requires `menu_active` and, depending on the two
/// `sub_4EC990` probes, bit 1 (left) or bit 2 (right).  A valid key invokes
/// the handler and then runs the cleanup (`sub_4EC710`, args 37/127); every
/// handled range that fails its gate only runs the cleanup.  All other keys
/// return 0 without either call.
pub fn sub_51af50_outcome(input: Sub51af50Input) -> Sub51af50Outcome {
    let ready = input.has_dialog && input.has_handler;
    if input.key >= 0x4900 {
        let enabled = match input.key {
            0x4900 => input.flags & 2 != 0 && ready,
            k if k < 0x5000 => return Sub51af50Outcome::Ignore,
            0x5000 | 0x5100 => input.flags & 4 != 0 && ready,
            _ => return Sub51af50Outcome::Ignore,
        };
        return if enabled {
            Sub51af50Outcome::InvokeThenCleanup
        } else {
            Sub51af50Outcome::CleanupOnly
        };
    }
    if input.key < 0x0D {
        return Sub51af50Outcome::Ignore;
    }
    if input.key == 0x0D {
        if !input.menu_active {
            return Sub51af50Outcome::CleanupOnly;
        }
        let enabled = if input.left_probe {
            input.flags & 2 != 0 && ready
        } else {
            input.right_probe && input.flags & 4 != 0 && ready
        };
        return if enabled {
            Sub51af50Outcome::InvokeThenCleanup
        } else {
            Sub51af50Outcome::CleanupOnly
        };
    }
    if input.key == 0x4800 {
        let enabled = input.flags & 2 != 0 && ready;
        return if enabled {
            Sub51af50Outcome::InvokeThenCleanup
        } else {
            Sub51af50Outcome::CleanupOnly
        };
    }
    Sub51af50Outcome::Ignore
}

// ---------------------------------------------------------------------------
// 0x0051BEC0: per-frame action keys and axis results
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub51bec0Plan {
    pub calls: Vec<&'static str>,
    /// `[81A9A0, 81A9A4, 81A9A8, 81A9AC, 81A9B0, 81A9B4]`
    pub globals: [i32; 6],
}

/// `sub_51BEC0` @ `0x0051BEC0`: 30 entry points feed actions for keys
/// 9,12,13,14,15,16,11,21,18,20,23,25.  Keys 23 and 25 only call when
/// `dword_8290A0 <= 1`, key 25 only in `dword_7C4BEC == 1`.  The six axis
/// global slots mirror keys 22,24, and the 26/28 and 27/29 pairs swapped by
/// `dword_7C4CF4`; the 24/27/29 slots only run in mode 1.
pub fn sub_51bec0_plan(
    pressed: &[bool; 30],
    dword_7c4bec: i32,
    dword_7c4cf4: i32,
    dword_8290a0: u32,
) -> Sub51bec0Plan {
    let mut plan = Sub51bec0Plan::default();
    let mut add = |key: usize, call: &'static str, plan: &mut Sub51bec0Plan| {
        if pressed[key] {
            plan.calls.push(call);
        }
    };
    add(9, "sub_438550", &mut plan);
    add(12, "sub_4D0040(0)", &mut plan);
    add(13, "sub_4D0040(1)", &mut plan);
    add(14, "sub_4DE380", &mut plan);
    add(15, "sub_4DE4F0(0)", &mut plan);
    add(16, "sub_4DE4F0(1)", &mut plan);
    add(11, "sub_4D0010", &mut plan);
    add(21, "sub_42E7E0", &mut plan);
    add(18, "sub_42E820", &mut plan);
    add(20, "sub_412E80", &mut plan);
    if pressed[23] && dword_8290a0 <= 1 {
        plan.calls.push("sub_43DF50(0)");
    }
    if dword_7c4bec == 1 && pressed[25] && dword_8290a0 <= 1 {
        plan.calls.push("sub_43DF50(1)");
    }
    plan.globals[0] = pressed[22] as i32;
    let swapped = dword_7c4cf4 != 0;
    plan.globals[2] = pressed[if swapped { 28 } else { 26 }] as i32;
    plan.globals[4] = pressed[if swapped { 26 } else { 28 }] as i32;
    if dword_7c4bec == 1 {
        plan.globals[1] = pressed[24] as i32;
        plan.globals[3] = pressed[if swapped { 29 } else { 27 }] as i32;
        plan.globals[5] = pressed[if swapped { 27 } else { 29 }] as i32;
    }
    plan
}

// ---------------------------------------------------------------------------
// 0x005365A0 / 0x005384D0: boundary flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub5365a0Bounds {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
    pub upper_y: i32,
}

/// The flag block repeated for each corner by `sub_5365A0` @ `0x005365A0`
/// and `sub_5384D0` @ `0x005384D0`: `y < 0 || y >= upper_y` yields 16;
/// otherwise `y < 0 || y < min_y` yields 8, `y > max_y` yields 4,
/// `x < 0 || x < min_x` yields 1 and `x > max_x` yields 2 (bitwise OR).
pub fn sub_5365a0_clip_flags(x: i32, y: i32, bounds: Sub5365a0Bounds) -> u8 {
    if y < 0 || y >= bounds.upper_y {
        return 0x10;
    }
    let mut flags = 0u8;
    if y < 0 || y < bounds.min_y {
        flags |= 0x08;
    } else if y > bounds.max_y {
        flags |= 0x04;
    }
    if x < 0 || x < bounds.min_x {
        flags |= 0x01;
    } else if x > bounds.max_x {
        flags |= 0x02;
    }
    flags
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5384d0Quad {
    pub points: [[i32; 2]; 4],
    pub flags: [u8; 4],
    pub top_y_bits: u32,
    pub tiny_bits: u32,
}

/// `sub_5384D0` @ `0x005384D0`: sets the four corners of a quad starting at
/// `(x0, y0)` with side `span`; the top y sentinel is the float 0.99998474
/// and the small offset 0.000015259022.  Corner order is
/// TL, TR, BR, BL and each corner uses the clip block above.
pub fn sub_5384d0_quad(x0: i32, y0: i32, span: i32, bounds: Sub5365a0Bounds) -> Sub5384d0Quad {
    let top = 0.99998474f32;
    let tiny = 0.000015259022f32;
    let points = [
        [x0, y0],
        [x0 + span, y0],
        [x0 + span, y0 + span],
        [x0, y0 + span],
    ];
    let mut flags = [0u8; 4];
    let top_bits = top.to_bits();
    let top_signed = top_bits as i32;
    for (i, point) in points.iter().enumerate() {
        // The decompiled block first compares the top sentinel as a float
        // against 0.0 and as a signed integer against upper_y.
        let mut f = 0u8;
        if top_signed >= bounds.upper_y {
            f = 0x10;
        } else {
            if point[1] < 0 || point[1] < bounds.min_y {
                f = 0x08;
            } else if point[1] > bounds.max_y {
                f = 0x04;
            }
            if point[0] < 0 || point[0] < bounds.min_x {
                f |= 0x01;
            } else if point[0] > bounds.max_x {
                f |= 0x02;
            }
        }
        flags[i] = f;
    }
    Sub5384d0Quad {
        points,
        flags,
        top_y_bits: top_bits,
        tiny_bits: tiny.to_bits(),
    }
}

// ---------------------------------------------------------------------------
// 0x0053BFA0: list-row style colours and icon selector
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub53bfa0Style {
    pub text_primary: i32,
    pub text_inactive: i32,
    pub outline: i32,
    pub secondary_color: i32,
    pub icon_index: i32,
    pub draw_button: bool,
    pub show_progress_bar: bool,
}

/// `sub_53BFA0` @ `0x0053BFA0`: `v13` is -7307136 when the logged row is
/// highlighted by `dword_8287C0 & 1`, -1 when it is the selected row or
/// logged, and -14109481 otherwise.  `v14` (byte at +35, bit 0x10) is
/// -16716288 or -9189121.  `v3` is -16777204 when `v13 == -14109481` else
/// -3618616.  The resource index is `789 + ((flags & 4) == 0)` (789/790).
/// Bit 0x10 selects the button path and bit 0x08 the progress colour path.
pub fn sub_53bfa0_style(
    row: i32,
    logged: bool,
    mode_bit: bool,
    selected_row: i32,
    flags35: u8,
) -> Sub53bfa0Style {
    let v13 = if logged && mode_bit {
        -7307136
    } else if selected_row == row || logged {
        -1
    } else {
        -14109481
    };
    let v14 = if flags35 & 0x10 != 0 {
        -16716288
    } else {
        -9189121
    };
    let v3 = if v13 == -14109481 {
        -16777204
    } else {
        -3618616
    };
    Sub53bfa0Style {
        text_primary: v13,
        text_inactive: v13,
        outline: v14,
        secondary_color: v3,
        icon_index: 789 + i32::from(flags35 & 4 == 0),
        draw_button: flags35 & 0x10 != 0,
        show_progress_bar: flags35 & 8 != 0,
    }
}

// ---------------------------------------------------------------------------
// 0x0053CC00: stats list admission guard
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub53cc00State {
    pub row_slot: i32,
    pub current_slot: i32,
    pub mode_slot: i32,
}

/// `sub_53CC00` @ `0x0053CC00`: increments the logged row counter by one
/// when `logged`; stops admitting rows when `row_slot >= 8`.  With no rows
/// yet (`row_slot == 0`), `mode_slot != 0` requires the record slot to match
/// and writes `current_slot = row`; a zero `mode_slot` requires
/// `current_slot == row`.  On admission `row_slot` increments.  Returns true
/// when the row is admitted (the render body runs), false for an early
/// return from `dword_8AF2D0[71]` checks.
pub fn sub_53cc00_admit(
    state: &mut Sub53cc00State,
    row: i32,
    record_slot: i32,
    logged: bool,
) -> bool {
    if logged {
        // dword_8AF2D0[70] += 1 in the original; no later branch reads it.
    }
    if state.row_slot != 0 {
        if state.row_slot >= 8 {
            return false;
        }
    } else if state.mode_slot != 0 {
        if state.mode_slot != record_slot {
            return false;
        }
        state.current_slot = row;
    } else if state.current_slot != row {
        return false;
    }
    state.row_slot += 1;
    true
}

// ---------------------------------------------------------------------------
// 0x0052A470: sound slot filename and activation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub52a470Slot {
    pub slot_index: i32,
    pub sound_name: String,
    pub active: bool,
    pub field20: i32,
    pub field60: i32,
    pub field64: i32,
    pub returned_a3: Option<i32>,
}

/// `sub_52A470` @ `0x0052A470`: the slot base is `dword_8981C4 + 58 * a1`.
/// The 10-bank prefix (`sub_4FC9D0(10)`) plus the name builds the sound
/// path.  When `sub_547DE0() != 0` the slot stores `a5` at +20, `a4` at +60
/// and `a3` at +64, returning `a3`; otherwise only byte +4 is cleared and the
/// slot pointer is returned.  Only the deterministic slot arithmetic is
/// modelled.
pub fn sub_52a470_configure(
    slot: i32,
    bank_prefix: &str,
    name: &str,
    a3: i32,
    a4: i32,
    a5: i32,
    loaded: bool,
) -> Sub52a470Slot {
    let mut slot_out = Sub52a470Slot {
        slot_index: 58 * slot,
        sound_name: format!("{bank_prefix}{name}"),
        active: false,
        field20: 0,
        field60: 0,
        field64: 0,
        returned_a3: None,
    };
    if loaded {
        slot_out.active = true;
        slot_out.field20 = a5;
        slot_out.field60 = a4;
        slot_out.field64 = a3;
        slot_out.returned_a3 = Some(a3);
    }
    slot_out
}

// ---------------------------------------------------------------------------
// 0x0052DC50: sum the sizes of a span of queue records
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52dc50Span {
    pub total: u32,
    pub records: usize,
}

/// `sub_52DC50` @ `0x0052DC50`: starts at `head` (a4) and, while the dword at
/// the current offset differs from `terminator` (a3), adds the next dword
/// (`i[1]`) to the total and advances the pointer by that byte count; the
/// terminator record's own `i[1]` is added at the end.  The queue lookups
/// `sub_52C700`/`sub_52C850` and the slot writes are outside this helper.
pub fn sub_52dc50_span(
    memory: &[u32],
    start: usize,
    terminator: u32,
    head: u32,
) -> Option<Sub52dc50Span> {
    let mut total = head;
    let mut index = start;
    let mut records = 0usize;
    loop {
        let tag = *memory.get(index)?;
        let len = *memory.get(index.checked_add(1)?)?;
        total = total.wrapping_add(len);
        records += 1;
        if tag == terminator {
            return Some(Sub52dc50Span { total, records });
        }
        let bytes = (len & 0x00FF_FFFF) as usize;
        if bytes == 0 || records > 64 {
            return None;
        }
        index = index.checked_add(bytes / 4)?;
    }
}

// ---------------------------------------------------------------------------
// 0x0052D470: stream object descriptor layout
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub52d470Layout {
    pub dwords: [u32; 23],
    pub level_count: u32,
    pub substream_count: u32,
    pub channel_count: u32,
    pub first_level: u32,
    pub last_level_next: u32,
    pub return_value: u32,
}

/// `sub_52D470` @ `0x0052D470`: validates `a5 - scratch >= 24576`,
/// `2 <= a1 <= 256`, `1 <= a2 <= 16` and `1 <= a4 <= a2`.  The descriptor
/// has magic 1297241171 at +0, pointer `a3 + 92` at +8, level stride 296
/// bytes in dword 4, substream stride 12 in dword 6 and channel stride 16 in
/// dword 8; +36..+40 hold `a5`, 150 and 50.  The level list terminates the
/// last `[+3]` next pointer at zero.  Returns the substream base offset.
pub fn sub_52d470_layout(
    a1: i32,
    a2: i32,
    a4: i32,
    a5: i32,
    scratch_used: i32,
) -> Option<Sub52d470Layout> {
    if a5.wrapping_sub(scratch_used) < 24576
        || !(2..=256).contains(&a1)
        || !(1..=16).contains(&a2)
        || a4 < 1
        || a4 > a2
    {
        return None;
    }
    let first_level = 92u32;
    let fourth = first_level.wrapping_add(296u32.wrapping_mul(a1 as u32));
    let sixth = fourth.wrapping_add(12u32.wrapping_mul(a2 as u32));
    let eighth = sixth.wrapping_add(16u32.wrapping_mul(a4 as u32));
    let mut dwords = [0u32; 23];
    dwords[0] = 1297241171;
    dwords[2] = first_level;
    dwords[3] = a1 as u32;
    dwords[4] = fourth;
    dwords[5] = a2 as u32;
    dwords[6] = sixth;
    dwords[7] = a4 as u32;
    dwords[8] = eighth;
    dwords[9] = a5 as u32;
    dwords[11] = 150;
    dwords[12] = 50;
    dwords[16] = eighth;
    dwords[17] = eighth;
    dwords[18] = eighth;
    dwords[22] = first_level;
    Some(Sub52d470Layout {
        dwords,
        level_count: a1 as u32,
        substream_count: a2 as u32,
        channel_count: a4 as u32,
        first_level,
        last_level_next: 0,
        return_value: sixth,
    })
}

// ---------------------------------------------------------------------------
// 0x00549400: CPU family/model/stepping extraction
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub549400Vendor {
    Intel,
    Amd,
    Cyrix,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub549400Info {
    pub family: u8,
    pub model: u8,
    pub stepping: u8,
    pub extended_request: u32,
    pub level5: bool,
    pub level6: bool,
    pub score: i32,
}

/// `sub_549400` @ `0x00549400`: vendor "GenuineIntel" sets `dword_5C3968`;
/// "AuthenticAMD" sets `dword_5C3970` and requests CPUID `0x80000001`
/// (-2147483647); "CyrixInstead" sets `dword_5C396C`; everything else uses
/// request 1.  The returned CPUID word is split exactly as
/// family `(eax & 0xF00) >> 8`, model `(eax & 0xF0) >> 4`, stepping
/// `eax & 0xF`.  Family >= 5 sets flag 0x5C3950 and adds one to `v3`; family
/// >= 6 sets flag 0x5C3954 and adds again.
pub fn sub_549400_decode(vendor: Sub549400Vendor, eax: u32) -> Sub549400Info {
    let family = ((eax & 0xF00) >> 8) as u8;
    let model = ((eax & 0xF0) >> 4) as u8;
    let stepping = (eax & 0xF) as u8;
    let extended_request = match vendor {
        Sub549400Vendor::Amd => 0x8000_0001,
        _ => 0x0000_0001,
    };
    let level5 = family >= 5;
    let level6 = family >= 6;
    Sub549400Info {
        family,
        model,
        stepping,
        extended_request,
        level5,
        level6,
        score: i32::from(level5) + i32::from(level6),
    }
}

/// The early exit of `sub_549400`: `if (v12[0] <= 0) return 12;`.
pub fn sub_549400_early(eax: i32) -> Option<i32> {
    (eax <= 0).then_some(12)
}

// ---------------------------------------------------------------------------
// 0x0053A7B0: LAN availability words and selected slot
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub53a7b0Input {
    pub mode_two: bool,
    pub avail2: bool,
    pub avail3: bool,
    pub avail4: bool,
    pub mismatch: bool,
    pub word_82650c: u16,
    pub probe_515880: bool,
    pub lookup_ok: bool,
    pub lookup_index: i32,
    pub roster_base: i32,
    pub slot: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub53a7b0Outcome {
    pub calls: Vec<&'static str>,
    /// `[word_5C33CC[0], word_5C33CE, word_5C33D0]`
    pub words: [u16; 3],
    pub slot_after: usize,
    pub dword_8af53c: i32,
    pub dword_8af54c_zero: bool,
}

/// `sub_53A7B0` @ `0x0053A7B0`: in network mode (`dword_82651C == 2`) it
/// registers `sub_53D190` when slot 2 exists and the mismatch probe holds;
/// with slot 4 present it calls `sub_516F30` for non-zero `word_82650C` or
/// otherwise `sub_515890` (when the probe holds) and `sub_516DC0`; the local
/// mode calls `sub_4EA310(1, ...)`.  The roster lookup sets `dword_8AF53C`
/// to -1, then either clears `dword_8AF54C` when the lookup returns -1 or
/// stores `roster_base + index` and calls `sub_53BC60`.  The final words are
/// `[avail4, avail2, avail3]` in `[5C33CC[0], 5C33CE, 5C33D0]`; when
/// `words[slot] == 0` the slot becomes 2 if slot 3 exists else 1.
pub fn sub_53a7b0_outcome(input: Sub53a7b0Input) -> Sub53a7b0Outcome {
    let mut calls = Vec::new();
    if input.mode_two {
        if input.avail2 && input.mismatch {
            calls.push("sub_53D190");
        }
        if input.avail4 {
            if input.word_82650c != 0 {
                calls.push("sub_516F30");
            } else {
                if input.probe_515880 {
                    calls.push("sub_515890");
                }
                calls.push("sub_516DC0");
            }
        }
    } else {
        calls.push("sub_4EA310(1)");
    }
    let mut dword_8af53c = -1i32;
    let mut dword_8af54c_zero = false;
    if input.lookup_ok {
        if input.lookup_index == -1 {
            dword_8af54c_zero = true;
        } else {
            dword_8af53c = input.roster_base.wrapping_add(input.lookup_index);
            calls.push("sub_53BC60");
        }
    }
    calls.push("sub_53A9F0");
    let mut words = [0u16; 3];
    let mut slot_after = input.slot;
    if input.mode_two {
        words[0] = u16::from(input.avail4);
        words[1] = u16::from(input.avail2);
        words[2] = u16::from(input.avail3);
        if input.slot < 3 && words[input.slot] == 0 {
            slot_after = if input.avail3 { 2 } else { 1 };
        }
    }
    Sub53a7b0Outcome {
        calls,
        words,
        slot_after,
        dword_8af53c,
        dword_8af54c_zero,
    }
}

// ---------------------------------------------------------------------------
// 0x0052DFB0: stream teardown record walk
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52dfb0Walk {
    pub steps: usize,
    pub restarts: usize,
    pub code_after: i32,
}

/// Counts the queue head records whose state is 1 or 2 (the two initial
/// `while` conditions of `sub_52DFB0` @ `0x0052DFB0`).
pub fn sub_52dfb0_queue_pop_count(states: &[u32]) -> usize {
    states
        .iter()
        .take_while(|state| **state == 1 || **state == 2)
        .count()
}

/// The `v5` walk of `sub_52DFB0`: a record whose first dword is -1 restarts
/// at `v2[8]`; otherwise `len = word1 & 0xFFFFFF`, the record is marked
/// `*v5 = -2` and `v5[1] = len`, and the pointer advances by `len` bytes.
/// The walk ends at `end`; `v2[10] == 2` is then cleared to 0.  Malformed
/// records (zero length, out of range, repeated restarts) yield `None`
/// instead of looping forever.
pub fn sub_52dfb0_walk(
    memory: &mut [u8],
    start: usize,
    end: usize,
    restart: usize,
    code: i32,
) -> Option<Sub52dfb0Walk> {
    let read_u32 = |buffer: &[u8], at: usize| -> Option<u32> {
        let bytes = buffer.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    };
    let mut index = start;
    let mut steps = 0usize;
    let mut restarts = 0usize;
    while index != end {
        let first = read_u32(memory, index)?;
        if first == 0xFFFF_FFFF {
            index = restart;
            restarts += 1;
            if restarts > 64 {
                return None;
            }
            continue;
        }
        let second = read_u32(memory, index.checked_add(4)?)?;
        let len = second & 0x00FF_FFFF;
        memory[index..index + 4].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
        memory[index + 4..index + 8].copy_from_slice(&len.to_le_bytes());
        if len == 0 {
            return None;
        }
        index = index.checked_add(len as usize)?;
        steps += 1;
        if steps > 64 || index > memory.len() {
            return None;
        }
    }
    let code_after = if code == 2 { 0 } else { code };
    Some(Sub52dfb0Walk {
        steps,
        restarts,
        code_after,
    })
}

// ---------------------------------------------------------------------------
// 0x00513F70 / 0x005139C0 / 0x00515450: menu callback registration plans
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub513f70Plan {
    pub dword_7c4bec: i32,
    pub dword_82651c: i32,
    pub callbacks: Vec<(&'static str, usize, u32)>,
    pub list_fields: Option<[u32; 3]>,
    pub calls: Vec<&'static str>,
}

/// `sub_513F70` @ `0x00513F70`: clears `dword_7C4BEC`, sets
/// `dword_82651C = 2`, calls `sub_4FB9C0(2)`, installs field 33 callbacks
/// for escape/create/select/delete (`0x514230`, `0x514280`, `0x514450`,
/// `0x514340`) and for `personalist` fields 43/41/42
/// (`&unk_8526B0`, `0x514C90`, `0x514450`), then calls `sub_4E55E0`.
pub fn sub_513f70_plan(found: [bool; 5]) -> Sub513f70Plan {
    let mut plan = Sub513f70Plan {
        dword_7c4bec: 0,
        dword_82651c: 2,
        callbacks: Vec::new(),
        list_fields: None,
        calls: vec!["sub_4FB9C0(2)", "sub_4E55E0(&unk_8526B0)"],
    };
    if found[0] {
        plan.callbacks.push(("escape", 33, 0x514230));
    }
    if found[1] {
        plan.callbacks.push(("create", 33, 0x514280));
    }
    if found[2] {
        plan.callbacks.push(("select", 33, 0x514450));
    }
    if found[3] {
        plan.callbacks.push(("delete", 33, 0x514340));
    }
    if found[4] {
        plan.callbacks.push(("personalist", 41, 0x514C90));
        plan.callbacks.push(("personalist", 42, 0x514450));
        plan.list_fields = Some([0x514C90, 0x514450, 0x8526B0]);
    }
    plan
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub5139c0Input {
    pub dialog_active: bool,
    pub has_escape: bool,
    pub has_logon: bool,
    pub has_create: bool,
    pub has_accountinfo: bool,
    pub login_prereq: bool,
    pub dword_825d44: bool,
    pub dword_5beed8: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5139c0Plan {
    pub callbacks: Vec<(&'static str, usize, u32)>,
    pub calls: Vec<&'static str>,
    pub logon_flag_or_one: bool,
    pub clear_5beed8: bool,
}

/// `sub_5139C0` @ `0x005139C0`: clears `dword_7C4BEC`; callbacks are
/// escape field 33 -> `0x513B00`, logon field 33 -> `0x513C50`, create field
/// 33 -> `0x4A12B0`, accountinfo field 17 -> `0x513B30`.  Logon either calls
/// `sub_491060` when the prerequisite holds or ORs bit 0 into byte +8.
/// When `dword_825D44 != 0 && dword_5BEED8 != 0` it clears the latter and,
/// with the same prerequisite, calls `sub_513C50`.
pub fn sub_5139c0_plan(input: Sub5139c0Input) -> Sub5139c0Plan {
    let mut plan = Sub5139c0Plan {
        callbacks: Vec::new(),
        calls: Vec::new(),
        logon_flag_or_one: false,
        clear_5beed8: false,
    };
    if input.dialog_active {
        plan.calls.push("sub_517360(0)");
    }
    if input.has_escape {
        plan.callbacks.push(("escape", 33, 0x513B00));
    }
    if input.has_logon {
        plan.callbacks.push(("logon", 33, 0x513C50));
        if input.login_prereq {
            plan.calls.push("sub_491060");
        } else {
            plan.logon_flag_or_one = true;
        }
    }
    if input.has_create {
        plan.callbacks.push(("create", 33, 0x4A12B0));
    }
    if input.has_accountinfo {
        plan.callbacks.push(("accountinfo", 17, 0x513B30));
    }
    if input.dword_825d44 && input.dword_5beed8 {
        plan.clear_5beed8 = true;
        if input.login_prereq {
            plan.calls.push("sub_513C50");
        }
    }
    plan
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub515450Plan {
    pub calls: Vec<&'static str>,
    pub callbacks: Vec<(&'static str, usize, u32)>,
    pub shiftme_text: Option<String>,
    pub lobbylist_fields: Option<[u32; 3]>,
    pub allocated_bytes: u32,
}

/// `sub_515450` @ `0x00515450`: clears menu handlers (two unconditional
/// `sub_517360(0)` plus one per active dialog), installs escape/create/join
/// field 33 callbacks (`0x515690`, `0x5159C0`, `0x5158D0`), formats the
/// shift-me label as `"<lobby> <label>"` into `unk_8526F0` (field 22), sets
/// lobbylist fields 41/42/43 to `0x515FF0`/`0x5158D0`/`&unk_852758`,
/// allocates 25600 bytes into `dword_852754`, then calls `sub_4E55E0`,
/// `sub_45F2B0` and `sub_53B000`.
pub fn sub_515450_plan(
    dialog_active: bool,
    found: [bool; 5],
    lobby_name: &str,
    label: &str,
) -> Sub515450Plan {
    let mut plan = Sub515450Plan {
        calls: Vec::new(),
        callbacks: Vec::new(),
        shiftme_text: None,
        lobbylist_fields: None,
        allocated_bytes: 25600,
    };
    let clears = if dialog_active { 4 } else { 2 };
    for _ in 0..clears {
        plan.calls.push("sub_517360(0)");
    }
    if found[0] {
        plan.callbacks.push(("escape", 33, 0x515690));
    }
    if found[1] {
        plan.callbacks.push(("create", 33, 0x5159C0));
    }
    if found[2] {
        plan.callbacks.push(("join", 33, 0x5158D0));
    }
    if found[3] {
        plan.shiftme_text = Some(format!("{lobby_name} {label}"));
    }
    if found[4] {
        plan.callbacks.push(("lobbylist", 41, 0x515FF0));
        plan.callbacks.push(("lobbylist", 42, 0x5158D0));
        plan.lobbylist_fields = Some([0x515FF0, 0x5158D0, 0x852758]);
    }
    plan.calls.push("sub_4E55E0(&unk_852758)");
    plan.calls.push("sub_45F2B0");
    plan.calls.push("sub_53B000");
    plan
}

// ---------------------------------------------------------------------------
// 0x00515140 / 0x00516170: lobby result transitions
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub515140Outcome {
    pub result: i32,
    pub word: Option<u8>,
    pub ran_dialog: bool,
    pub ran_517680: bool,
}

/// `sub_515140` @ `0x00515140`: only when the item exists and its field 43
/// is non-zero does it run; `word` is 2 when byte +158 is non-zero, else 3.
/// A non-empty lobby (`byte_852EE8 != 0`) runs the connect dialog; a
/// non-zero dialog result returns 5; a zero result continues with
/// `sub_517680()` and returns 0.
pub fn sub_515140_outcome(
    found_item: bool,
    item_has_list: bool,
    byte158_nonzero: bool,
    lobby_nonempty: bool,
    dialog_reply_nonzero: bool,
) -> Sub515140Outcome {
    if !(found_item && item_has_list) {
        return Sub515140Outcome {
            result: 0,
            word: None,
            ran_dialog: false,
            ran_517680: false,
        };
    }
    let word = Some(if byte158_nonzero { 2 } else { 3 });
    if !lobby_nonempty {
        return Sub515140Outcome {
            result: 0,
            word,
            ran_dialog: false,
            ran_517680: false,
        };
    }
    if dialog_reply_nonzero {
        return Sub515140Outcome {
            result: 5,
            word,
            ran_dialog: true,
            ran_517680: false,
        };
    }
    Sub515140Outcome {
        result: 0,
        word,
        ran_dialog: true,
        ran_517680: true,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub516170Plan {
    pub dword_826518: i32,
    pub dword_7c4bec: i32,
    pub dword_8535ac: i32,
    pub dword_7c4d3c: i32,
    pub calls: Vec<&'static str>,
    pub callbacks: Vec<(&'static str, usize, u32)>,
    pub shiftme_text: Option<String>,
}

/// `sub_516170` @ `0x00516170`: sets `dword_826518 = 3` and
/// `dword_7C4BEC = 4`.  With the dialog active, zero `word_82650E` and
/// `word_82650C` set `dword_8535AC = 1` and select `dword_85356C`; then the
/// dialog is cleared and `sub_4FB9C0` runs.  With no dialog and zero
/// `word_82650C`, both `dword_8535AC` and `dword_7C4D3C` copy
/// `dword_852EE0`.  A non-zero `word_82650C` sets `dword_8535AC = 1`.
/// Escape gets field 33 -> `0x516340`; the shift-me label is
/// `"<byte_853228> <label>"`; shiftme gets field 22; then `sub_53B000`,
/// `sub_45F2B0` and `sub_516B90` run.
pub fn sub_516170_plan(
    dialog_active: bool,
    word_82650e: u16,
    word_82650c: u16,
    dword_852ee0: i32,
    has_escape: bool,
    has_shiftme: bool,
    lobby: &str,
    label: &str,
) -> Sub516170Plan {
    let mut plan = Sub516170Plan {
        dword_826518: 3,
        dword_7c4bec: 4,
        dword_8535ac: 0,
        dword_7c4d3c: 0,
        calls: Vec::new(),
        callbacks: Vec::new(),
        shiftme_text: None,
    };
    if dialog_active {
        if word_82650e == 0 && word_82650c == 0 {
            plan.dword_8535ac = 1;
            plan.calls.push("sub_517360(&dword_85356C)");
        }
        plan.calls.push("sub_517360(0)");
        plan.calls.push("sub_4FB9C0");
    } else if word_82650c == 0 {
        plan.dword_7c4d3c = dword_852ee0;
        plan.dword_8535ac = dword_852ee0;
        plan.calls.push("sub_517360(&dword_85356C)");
    }
    if word_82650c != 0 {
        plan.dword_8535ac = 1;
        plan.calls.push("sub_517360(&dword_85356C)");
    }
    if has_escape {
        plan.callbacks.push(("escape", 33, 0x516340));
    }
    plan.shiftme_text = Some(format!("{lobby} {label}"));
    if has_shiftme {
        plan.callbacks.push(("shiftme", 22, 0));
    }
    plan.calls.push("sub_53B000");
    plan.calls.push("sub_45F2B0");
    plan.calls.push("sub_516B90");
    plan
}

// ---------------------------------------------------------------------------
// 0x0051B610: connection wait resend and compare decision
// ---------------------------------------------------------------------------

pub const SUB51B610_RESEND_INTERVAL: i64 = 128;

/// `sub_51B610`: `dword_9E6D54 - v8 - (v10 << 7) > 0`, with `v10` starting
/// at 1 (so the first resend happens after 128 ms).
pub fn sub_51b610_resend_due(elapsed_ms: i64, attempt: i32) -> bool {
    elapsed_ms - i64::from(attempt) * SUB51B610_RESEND_INTERVAL > 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub51b610Input {
    pub word_826518: i32,
    pub start_tick: i32,
    pub stored_tick: i32,
    pub cmp_result: i32,
    pub cmp_less_word: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub51b610Decision {
    pub returned: bool,
    pub word_82650c: u16,
    pub dword_7c4d24: i32,
    pub write_82656a: bool,
}

/// `sub_51B610` @ `0x0051B610` final compare: mode != 2 returns true with no
/// writes.  When `stored_tick > start_tick` it sets word 0, dword 1 and
/// writes `dword_82656A`; when `stored_tick < start_tick` it sets word 1,
/// dword 0 and writes.  Equal ticks compare strings: <0 sets word to the
/// stale `v6` (parameter), dword 1 and writes; ==0 returns false; >0 sets
/// word 1, dword 0 and writes.
pub fn sub_51b610_finalize(input: Sub51b610Input) -> Sub51b610Decision {
    let keep = |returned: bool, word: u16, dword: i32, write: bool| -> Sub51b610Decision {
        Sub51b610Decision {
            returned,
            word_82650c: word,
            dword_7c4d24: dword,
            write_82656a: write,
        }
    };
    if input.word_826518 != 2 {
        return keep(true, 0, 0, false);
    }
    if input.start_tick <= input.stored_tick {
        if input.stored_tick > input.start_tick {
            return keep(true, 0, 1, true);
        }
        if input.cmp_result < 0 {
            return keep(true, input.cmp_less_word, 1, true);
        }
        if input.cmp_result <= 0 {
            return keep(false, 0, 0, false);
        }
    }
    keep(true, 1, 0, true)
}

// ---------------------------------------------------------------------------
// 0x0051A530: nearest eligible list row
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub51a530Entry {
    pub value: i32,
    pub ratio: i32,
    pub kind: i32,
    pub flags: u32,
    pub age: u32,
}

/// `sub_51A530` @ `0x0051A530`: `voice = (a2 == 32) && (dword_8287C0 & 1) ==
/// 0`.  Row `i` (1-based in the decompiled body) must satisfy
/// `dword_7C3D54 + 2 <= row[+20]`, `3 * value == 4 * ratio`,
/// `(kind == 15 || kind == 16) && !voice` or `(kind == 32) && voice`,
/// `(flags & 1) != 0 && (flags & 2) == 0`; among them the closest `value`
/// to the register target (`v9`) wins, ties keeping the earlier row.  When
/// no row matches the fallback index 1 is returned.  The decompiled target
/// register is not visible as a formal argument, so it is passed explicitly.
pub fn sub_51a530_select(
    entries: &[Sub51a530Entry],
    target: i32,
    threshold: u32,
    a2: i32,
    pad_mask: u32,
) -> usize {
    let voice = a2 == 32 && pad_mask & 1 == 0;
    let mut best = 0usize;
    let mut best_distance = i32::MAX;
    for (index, entry) in entries.iter().enumerate() {
        let i = index + 1;
        if entry.age < threshold.wrapping_add(2) {
            continue;
        }
        if entry.value.wrapping_mul(3) != entry.ratio.wrapping_mul(4) {
            continue;
        }
        let kind_ok =
            ((entry.kind == 15 || entry.kind == 16) && !voice) || (entry.kind == 32 && voice);
        if !kind_ok {
            continue;
        }
        if entry.flags & 1 == 0 || entry.flags & 2 != 0 {
            continue;
        }
        let distance = (entry.value - target).abs();
        if best == 0 || distance < best_distance {
            best_distance = distance;
            best = i;
        }
    }
    if best != 0 {
        best
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x0055EDD0: TAPI line-call request padding and task template
// ---------------------------------------------------------------------------

pub const SUB55EDD0_TASK: [u32; 12] = [112, 1, 0, 0, 16, 1, 0, 0, 0, 0, 0, 3000];

/// `v10 = (v9 + 3) & ~3` from `sub_55EDD0` @ `0x0055EDD0`.
pub fn sub_55edd0_padded_size(size: u32) -> u32 {
    size.wrapping_add(3) & !3
}

/// The deterministic request gate of `sub_55EDD0`: result 0 and a missing
/// session (`dword_9EEB60 == 0`) both return 0.  The second call receives
/// the padded buffer, the task template above (112 bytes, field 4 = 16,
/// field 5 = 1, field 11 = 3000), and a negative status writes error 15 and
/// returns 0; otherwise 1.
pub fn sub_55edd0_plan(
    result_arg: i32,
    has_session: bool,
    received: u32,
    status: i32,
) -> (i32, u32, Option<i32>) {
    if result_arg == 0 || !has_session {
        return (0, 0, None);
    }
    let padded = sub_55edd0_padded_size(received);
    if status < 0 {
        (0, padded, Some(15))
    } else {
        (1, padded, None)
    }
}

// ---------------------------------------------------------------------------
// 0x0056A450: integer literal accumulation
// ---------------------------------------------------------------------------

/// The core of `sub_56A450` @ `0x0056A450`: each digit replaces the
/// accumulator by `digit + base * accumulator` (signed 32-bit wrap) and a
/// leading '-' negates at the end.
pub fn sub_56a450_accumulate(base: u32, digits: &[u8], negative: bool) -> i32 {
    let mut value = 0u32;
    for &digit in digits {
        let parsed = match digit {
            b'0'..=b'9' => u32::from(digit - b'0'),
            b'a'..=b'f' => u32::from(digit - b'a') + 10,
            b'A'..=b'F' => u32::from(digit - b'A') + 10,
            _ => continue,
        };
        value = parsed.wrapping_add(base.wrapping_mul(value));
    }
    if negative {
        value = 0u32.wrapping_sub(value);
    }
    value as i32
}

/// Base selection of `sub_56A450`: requested 0 with a leading zero selects
/// 8 unless an x/X follows (then 16); requested 0 without a leading zero
/// selects 10; a non-zero request keeps that base (16 with leading zero/x
/// stays 16).
pub fn sub_56a450_base(requested: u32, first_zero: bool, saw_x: bool) -> u32 {
    if requested == 0 {
        if first_zero {
            if saw_x {
                16
            } else {
                8
            }
        } else {
            10
        }
    } else {
        requested
    }
}

// ---------------------------------------------------------------------------
// 0x00569DA8: bounded character copy
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub569da8Result {
    pub consumed: usize,
    pub written: usize,
    pub wide: bool,
    pub output: Vec<u8>,
}

/// `sub_569DA8` @ `0x00569DA8`: `count == -1` becomes 1.  While `count > 0`
/// the next source character is read; flag bit 1 stops before consuming,
/// otherwise the consumed count increases and the character is written only
/// when flag bit 0 is set.  Flag bit 0x20 selects a two-byte (wide) output.
/// The decompiled `mbtowc_` conversion is not modelled; ASCII bytes are
/// zero-extended for the wide form.
pub fn sub_569da8_copy(count: i32, flags: u8, input: &[u8]) -> Sub569da8Result {
    let wide = flags & 0x20 != 0;
    let mut remaining = if count == -1 { 1 } else { count };
    let mut result = Sub569da8Result {
        consumed: 0,
        written: 0,
        wide,
        output: Vec::new(),
    };
    let mut source = input.iter();
    while remaining > 0 {
        let Some(&byte) = source.next() else {
            break;
        };
        if flags & 2 != 0 {
            break;
        }
        result.consumed += 1;
        remaining -= 1;
        if flags & 1 != 0 {
            if wide {
                result.output.push(byte);
                result.output.push(0);
                result.written += 2;
            } else {
                result.output.push(byte);
                result.written += 1;
            }
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00517E10: network callback table installation
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub517e10Plan {
    pub result: i32,
    pub install_853688: bool,
    pub callbacks: [(usize, u32); 6],
    pub calls: [&'static str; 6],
}

/// `sub_517E10` @ `0x00517E10`: installs the network callbacks
/// `sub_53D300`, 0, `sub_515F80`, `sub_515310`, 0 via `dword_825FFC`; the
/// stack table entries 8/9/10 and 11/12/13 are `0x44F2D0,0x44F370,0`;
/// `dword_825FF8(0x44F2D0, 0x44F370, 0)`; then `dword_826004(0,0,0,0)` and
/// `dword_826000()`, followed by `dword_825F74(&unk_85363C, dword_8535E8,
/// &unk_853798, dword_85399C, 0, 0)`.  The optional callback at `+84` is
/// invoked when non-null; its return value is returned unless v4 is zero,
/// which also sets `dword_853688 = 1`.
pub fn sub_517e10_plan(
    a1: i32,
    has_callback: bool,
    callback_value: i32,
    v4_is_zero: bool,
) -> Sub517e10Plan {
    Sub517e10Plan {
        result: if has_callback { callback_value } else { a1 },
        install_853688: v4_is_zero,
        callbacks: [
            (8, 0x44F2D0),
            (9, 0x44F370),
            (10, 0),
            (11, 0x44F2D0),
            (12, 0x44F370),
            (13, 0),
        ],
        calls: [
            "dword_825FFC",
            "dword_825FF8",
            "dword_826004(0,0,0,0)",
            "dword_826000",
            "dword_825F74",
            "optional_+84",
        ],
    }
}

// ---------------------------------------------------------------------------
// 0x0051E990: HUD panel atlas (partial)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub51e990Atlas {
    pub slot: u32,
    pub id: u32,
    pub width: i32,
    pub height: i32,
    pub x: i32,
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
}

/// The four `sub_51E420` atlas calls of `sub_51E990` @ `0x0051E990`
/// (`slot` 16/36/584/598, id 8/8/8/14, sizes 32x20 and 20x20).  The last
/// rectangle's v range is 0.83984375..0.91796875 when `dword_853B6C != 0`,
/// otherwise 0.921875..1.0.  The earlier six `sub_51DC70` clip-rect calls
/// and `sub_519FA0` are outside this atlas model (partial).
pub fn sub_51e990_atlas(timer_nonzero: bool) -> [Sub51e990Atlas; 4] {
    [
        Sub51e990Atlas {
            slot: 16,
            id: 8,
            width: 32,
            height: 20,
            x: 0,
            u0: 0.26171875,
            v0: 0.703125,
            u1: 0.34765625,
            v1: 0.83203125,
        },
        Sub51e990Atlas {
            slot: 36,
            id: 8,
            width: 32,
            height: 20,
            x: 548,
            u0: 0.34765625,
            v0: 0.703125,
            u1: 0.375,
            v1: 0.83203125,
        },
        Sub51e990Atlas {
            slot: 584,
            id: 8,
            width: 32,
            height: 20,
            x: 40,
            u0: 0.37695312,
            v0: 0.703125,
            u1: 0.51171875,
            v1: 0.83203125,
        },
        Sub51e990Atlas {
            slot: 598,
            id: 14,
            width: 20,
            height: 20,
            x: 20,
            u0: 0.2578125,
            v0: if timer_nonzero { 0.83984375 } else { 0.921875 },
            u1: 0.3359375,
            v1: if timer_nonzero { 0.91796875 } else { 1.0 },
        },
    ]
}

/// The return expression of `sub_51E990`: `428 * v4 / 640`.
pub fn sub_51e990_width(v4: i32) -> i32 {
    428 * v4 / 640
}

// ---------------------------------------------------------------------------
// 0x00514280: create-account input dialog (partial)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub514280Dialog {
    pub copied_default: bool,
    pub label_index: i32,
    pub mode: i32,
    pub buttons: i32,
    pub max_len: i32,
    pub flags: i32,
    pub callback: i32,
    pub tail: i32,
}

/// `sub_514280` @ `0x00514280`: a logged-in player returns 0 with no dialog.
/// Otherwise `v0 = strlen(input) + 1`; `v0 == 1` (empty input) copies the
/// default text from `byte_7C4B30`.  `dword_852644 = sub_530080(v0 - 1)`,
/// `dword_852640` holds the prompt pointer, and `sub_4820F0` is called with
/// `(1, &prompt, &dword_852644, 2, 0, &input, 0xA, 3, sub_514760, -1)`.
/// The second label source (`sub_530080(v5)`) uses an unset slot in the
/// decompiled listing and is not modelled (partial).
pub fn sub_514280_dialog(logged_in: bool, input_len: usize) -> Option<Sub514280Dialog> {
    if logged_in {
        return None;
    }
    let len_plus_one = input_len as i32 + 1;
    Some(Sub514280Dialog {
        copied_default: len_plus_one == 1,
        label_index: len_plus_one - 1,
        mode: 1,
        buttons: 2,
        max_len: 0xA,
        flags: 3,
        callback: 0x514760,
        tail: -1,
    })
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_545640_layout_matches_decompiled_offsets() {
        let layout = sub_545640_layout(0, 0x1000, 0x4000, 0x10, 0x20, true, false);
        assert_eq!(layout.low_offset, 0x1080);
        assert_eq!(layout.high_offset, 0x4FC0);
        assert_eq!(layout.mid_bytes, 0x3F30);
        assert_eq!(layout.low_flags, 0x8200);
        assert_eq!(layout.high_flags, 0x8210);
        assert_eq!(layout.header_offset, 0x1010);
        assert_eq!(layout.header_start, 0x1000);
        assert_eq!(layout.header_end, 0x4FC0);
        assert_eq!(layout.tag, 16979);
        let both = sub_545640_layout(0x0F, 0x1000, 0x4000, 0x10, 0x20, true, true);
        assert_eq!(both.header_flags, 0x30F);
        assert_eq!(both.low_flags, 0x830F);
        assert_eq!(both.high_flags, 0x831F);
    }

    #[test]
    fn sub_534940_and_sub_533370_sizes_are_exact() {
        let k3 = sub_534940_descriptor(3).unwrap();
        assert_eq!((k3.code, k3.flag, k3.alloc_bytes), (126, 1, 2068));
        let k4 = sub_534940_descriptor(4).unwrap();
        assert_eq!((k4.code, k4.flag, k4.alloc_bytes), (120, 0, 2068));
        let k6 = sub_534940_descriptor(6).unwrap();
        assert_eq!((k6.code, k6.flag, k6.alloc_bytes), (125, 0, 4116));
        assert_eq!((k3.width, k3.height), (32, 32));
        assert!(sub_534940_descriptor(0).is_none());
        assert!(sub_534940_descriptor(5).is_none());

        assert_eq!(sub_533370_clamp(2, 4, 10, 8, 1), (4, 84));
        assert_eq!(sub_533370_clamp(2, 4, 10, 8, 6), (6, 164));
        assert_eq!(sub_533370_clamp(2, 4, 10, 8, 20), (8, 276));
        assert_eq!(sub_533370_clamp(10, 5, 3, 9, 5), (10, 420));
        assert_eq!(sub_533370_clamp(10, 5, 3, 9, 12), (3, 56));
    }

    #[test]
    fn sub_55b4f0_and_sub_55cef0_bit_formulas() {
        assert_eq!(
            sub_55b4f0_swap_nibbles(&[0x12, 0xAB, 0x0F, 0xF0], 4, 2),
            vec![0x21, 0xBA, 0xF0, 0x0F]
        );
        assert_eq!(
            sub_55b4f0_swap_nibbles(&[0x34, 0x56, 0x78], 3, 3),
            vec![0x43, 0x65, 0x87]
        );

        let s0 = sub_55cef0_layout(0);
        assert_eq!(
            (s0.base, s0.handler_slot, s0.initial_one, s0.initial_max),
            (0, 88, 1, 255)
        );
        let s3 = sub_55cef0_layout(3);
        assert_eq!(s3.base, 312);
        assert_eq!(
            (s3.tick_slot, s3.event_slot, s3.timer_slot, s3.thread_slot),
            (336, 340, 396, 404)
        );
        assert_eq!((s3.handler_slot, s3.stride), (400, 104));
    }

    #[test]
    fn sub_55eb10_and_sub_55b940_classify_status() {
        let ok = sub_55eb10_outcome(true, true, true, false, true, true);
        assert!(ok.connected);
        assert_eq!(ok.mode_flags, 1);
        assert!(ok.post_action);
        assert_eq!(
            sub_55eb10_outcome(true, true, true, true, true, false).mode_flags,
            4
        );
        assert!(!sub_55eb10_outcome(false, true, true, true, true, true).connected);
        assert!(!sub_55eb10_outcome(true, true, true, true, false, true).connected);
        assert!(!sub_55eb10_outcome(true, false, true, true, true, true).connected);
        assert!(!sub_55eb10_outcome(true, true, false, true, true, true).connected);

        let unavailable = sub_55b940_outcome(false, 0, 0, true, false);
        assert_eq!((unavailable.returned, unavailable.code_5c5a20), (1, -1));
        assert_eq!(unavailable.message, Sub55b940Message::None);
        let cleared = sub_55b940_outcome(true, -2, 0, false, true);
        assert_eq!(
            (cleared.code_5c5a20, cleared.message),
            (0, Sub55b940Message::None)
        );
        let retry = sub_55b940_outcome(true, 5, -1, false, false);
        assert_eq!(
            (retry.code_5c5a20, retry.message),
            (-1, Sub55b940Message::Retry)
        );
        let mode = sub_55b940_outcome(true, 5, 0, false, false);
        assert_eq!(
            (mode.code_5c5a20, mode.message),
            (0, Sub55b940Message::Mode)
        );
        let flushed = sub_55b940_outcome(true, 5, 9, true, true);
        assert_eq!(
            (flushed.code_5c5a20, flushed.message),
            (0, Sub55b940Message::None)
        );
        let kept = sub_55b940_outcome(true, 5, 9, false, true);
        assert_eq!(
            (kept.code_5c5a20, kept.message),
            (0, Sub55b940Message::KeepPrevious)
        );
        let failed = sub_55b940_outcome(true, 5, 9, false, false);
        assert_eq!(
            (failed.code_5c5a20, failed.message),
            (-1, Sub55b940Message::Retry)
        );
    }

    #[test]
    fn sub_573de0_and_sub_51f270_dispatch_tables() {
        let p = sub_573de0_plan(0, true, 0);
        assert_eq!((p.height, p.error_code, p.result), (480, 1, 1));
        assert_eq!(sub_573de0_plan(-1, true, 0).height, 768);
        assert_eq!(sub_573de0_plan(502, true, 0).error_code, 17);
        assert_eq!(sub_573de0_plan(822, true, 9).error_code, 18);
        assert_eq!(sub_573de0_plan(640, true, 0).error_code, 1);
        assert_eq!(sub_573de0_plan(640, true, 7).error_code, 7);
        assert_eq!(sub_573de0_plan(640, false, 7).result, 0);

        assert_eq!(sub_51f270_dispatch(0), Sub51f270Action::ShowB90);
        assert_eq!(sub_51f270_dispatch(1), Sub51f270Action::ShowF800);
        assert_eq!(sub_51f270_dispatch(2), Sub51f270Action::ShowF3D0);
        assert_eq!(sub_51f270_dispatch(7), Sub51f270Action::Raw(7));
        assert_eq!(sub_51f270_selected_index(-1, 12), 12);
        assert_eq!(sub_51f270_selected_index(0, 12), 0);
        assert_eq!(sub_51f270_selected_index(5, 12), 5);
    }

    #[test]
    fn sub_51c230_switch_arms_pin_flags_and_calls() {
        let c1 = sub_51c230_plan(1, 0, 0, 0, 0);
        assert_eq!(
            c1.calls,
            vec![
                "sub_534570",
                "sub_42E420",
                "sub_4C00F0",
                "sub_4DF600(1)",
                "sub_4DF6E0(28)",
                "sub_49EA00(27)"
            ]
        );
        assert_eq!((c1.dword_5bf26c, c1.dword_853b24), (Some(0), Some(0)));
        let c2 = sub_51c230_plan(2, 0, 0, 0, 0);
        assert_eq!(
            (
                c2.dword_853b1c,
                c2.dword_853b18,
                c2.dword_853b20,
                c2.dword_853b3c,
                c2.dword_8290a0
            ),
            (Some(1), Some(1), Some(0), Some(0), Some(0))
        );
        let c3 = sub_51c230_plan(3, 0, 0, 0, 41);
        assert_eq!(c3.dword_853b38, Some(41));
        let c4 = sub_51c230_plan(4, 0, 0, 0, 0);
        assert_eq!(c4.dword_853b38, Some(2));
        let c5 = sub_51c230_plan(5, 0, 3, 1, 0);
        assert!(c5.calls.contains(&"sub_420B90"));
        assert!(c5.calls.contains(&"sub_421720"));
        assert_eq!(c5.dword_853b38, Some(1));
        let c5b = sub_51c230_plan(5, 0, 0, 0, 0);
        assert!(!c5b.calls.contains(&"sub_420B90"));
        assert!(!c5b.calls.contains(&"sub_421720"));
        let c6 = sub_51c230_plan(6, 0, 0, 0, 0);
        assert_eq!((c6.dword_853b18, c6.dword_853b20), (Some(1), Some(1)));
        let c7 = sub_51c230_plan(7, 0, 0, 0, 0);
        assert_eq!((c7.dword_853b18, c7.dword_853b20), (Some(1), Some(0)));
        assert!(sub_51c230_plan(0, 0, 0, 0, 0).calls.is_empty());
        assert!(sub_51c230_plan(9, 0, 0, 0, 0).calls.is_empty());
        assert!(!sub_51c230_plan(1, 1, 0, 0, 0).calls.contains(&"sub_42E420"));
    }

    #[test]
    fn sub_520f20_gate_and_ordered_sequence() {
        assert!(sub_520f20_early_success(0, 2, 1));
        assert!(!sub_520f20_early_success(1, 2, 1));
        assert!(!sub_520f20_early_success(0, 1, 1));
        assert!(!sub_520f20_early_success(0, 2, 0));
        assert_eq!(
            sub_520f20_sequence(0, 0),
            vec!["sub_4205E0", "sub_4F7340", "sub_41FDD0(100)", "sub_4F7340"]
        );
        let s1 = sub_520f20_sequence(1, 0);
        assert_eq!(&s1[4..], &["sub_42B920", "sub_4F7340"]);
        let last = sub_520f20_sequence(6, 2);
        assert!(last.ends_with(&["sub_51D4F0", "sub_521030", "sub_4F7340"]));
        let local = sub_520f20_sequence(6, 1);
        assert!(local.ends_with(&["sub_521030", "sub_4F7340"]));
        assert!(!local.contains(&"sub_51D4F0"));
    }

    #[test]
    fn sub_517680_error_classification() {
        let p = |code| sub_517680_plan(code);
        assert_eq!(p(0).message, Sub517680Message::None);
        assert_eq!(p(-51).message, Sub517680Message::Direct);
        assert_eq!(
            (p(-106).message, p(-106).width),
            (Sub517680Message::AccountReset, 1024)
        );
        assert_eq!(p(-99).message, Sub517680Message::NpsDll);
        assert_eq!(p(-34).message, Sub517680Message::Reboot);
        for code in [-23, -24, -52, -98, -80, -107, -500, 5] {
            assert_eq!(p(code).message, Sub517680Message::Resource);
            assert_eq!(p(code).width, 640);
        }
    }

    #[test]
    fn sub_51acf0_and_sub_51af50_gate_tables() {
        let inactive = sub_51acf0_plan(Sub51acf0Input::default());
        assert!(!inactive.active);
        let mut input = Sub51acf0Input {
            feature_enabled: true,
            word146: 1,
            dword10_hi: 41,
            flags: 0,
            word134: 1,
            word140: 0,
            value_148: 1000,
            value_156: 2000,
            ..Sub51acf0Input::default()
        };
        let plan = sub_51acf0_plan(input);
        assert!(plan.active);
        assert!(!plan.reset_colors);
        assert_eq!(plan.top_draw, Some(42));
        assert_eq!(plan.team_draw, Some(1000));
        assert_eq!(plan.second_draw, None);
        input.flags = 0xFF;
        input.probe_148 = true;
        input.word136 = 1;
        input.probe_156 = false;
        input.word138 = 1;
        let plan = sub_51acf0_plan(input);
        assert_eq!((plan.team_draw, plan.second_draw), (Some(1000), Some(2000)));
        input.probe_148 = false;
        input.word132 = 0;
        input.word136 = 0;
        input.probe_156 = true;
        input.word142 = 0;
        input.word138 = 0;
        let plan = sub_51acf0_plan(input);
        assert_eq!((plan.team_draw, plan.second_draw), (None, None));
        let reset = sub_51acf0_plan(Sub51acf0Input {
            feature_enabled: true,
            word146: 0,
            ..Sub51acf0Input::default()
        });
        assert!(reset.reset_colors);
        assert_eq!(reset.top_draw, None);
        assert_eq!(SUB51ACF0_RESET_COLOR, -16777210);
        assert_eq!(SUB51ACF0_RESET_BORDER, -16757826);
        let off = sub_51acf0_plan(Sub51acf0Input {
            logged_in: true,
            feature_enabled: true,
            word146: 1,
            ..Sub51acf0Input::default()
        });
        assert!(!off.active);
        assert_eq!(SUB51AF50_CLEANUP_ARGS, (37, 127));

        let base = Sub51af50Input {
            key: 0x4900,
            flags: 2,
            has_dialog: true,
            has_handler: true,
            menu_active: true,
            left_probe: true,
            right_probe: false,
        };
        assert_eq!(
            sub_51af50_outcome(base),
            Sub51af50Outcome::InvokeThenCleanup
        );
        let mut f = base;
        f.flags = 1;
        assert_eq!(sub_51af50_outcome(f), Sub51af50Outcome::CleanupOnly);
        let mut f = base;
        f.has_handler = false;
        assert_eq!(sub_51af50_outcome(f), Sub51af50Outcome::CleanupOnly);
        assert_eq!(
            sub_51af50_outcome(Sub51af50Input { key: 0x4901, ..f }),
            Sub51af50Outcome::Ignore
        );
        assert_eq!(
            sub_51af50_outcome(Sub51af50Input {
                key: 0x5000,
                flags: 4,
                ..base
            }),
            Sub51af50Outcome::InvokeThenCleanup
        );
        assert_eq!(
            sub_51af50_outcome(Sub51af50Input {
                key: 0x5100,
                flags: 4,
                ..base
            }),
            Sub51af50Outcome::InvokeThenCleanup
        );
        assert_eq!(
            sub_51af50_outcome(Sub51af50Input {
                key: 0x5200,
                ..base
            }),
            Sub51af50Outcome::Ignore
        );
        assert_eq!(
            sub_51af50_outcome(Sub51af50Input { key: 0x0C, ..base }),
            Sub51af50Outcome::Ignore
        );
        assert_eq!(
            sub_51af50_outcome(Sub51af50Input { key: 0x0D, ..base }),
            Sub51af50Outcome::InvokeThenCleanup
        );
        assert_eq!(
            sub_51af50_outcome(Sub51af50Input {
                key: 0x0D,
                left_probe: false,
                right_probe: true,
                flags: 4,
                ..base
            }),
            Sub51af50Outcome::InvokeThenCleanup
        );
        assert_eq!(
            sub_51af50_outcome(Sub51af50Input {
                key: 0x0D,
                menu_active: false,
                ..base
            }),
            Sub51af50Outcome::CleanupOnly
        );
        assert_eq!(
            sub_51af50_outcome(Sub51af50Input {
                key: 0x4800,
                ..base
            }),
            Sub51af50Outcome::InvokeThenCleanup
        );
        assert_eq!(
            sub_51af50_outcome(Sub51af50Input {
                key: 0x4800,
                flags: 4,
                ..base
            }),
            Sub51af50Outcome::CleanupOnly
        );
    }

    #[test]
    fn sub_51bec0_action_list_and_axis_slots() {
        let mut none = [false; 30];
        let plan = sub_51bec0_plan(&none, 0, 0, 5);
        assert!(plan.calls.is_empty());
        assert_eq!(plan.globals, [0; 6]);
        let all = [true; 30];
        let plan = sub_51bec0_plan(&all, 1, 0, 1);
        assert_eq!(plan.calls.len(), 12);
        assert_eq!(plan.calls[0], "sub_438550");
        assert_eq!(plan.globals, [1, 1, 1, 1, 1, 1]);
        let swapped = sub_51bec0_plan(&all, 1, 1, 1);
        assert_eq!(swapped.globals, [1, 1, 1, 1, 1, 1]);
        none[23] = true;
        let restricted = sub_51bec0_plan(&none, 0, 0, 2);
        assert!(restricted.calls.is_empty());
        let allowed = sub_51bec0_plan(&none, 0, 0, 1);
        assert_eq!(allowed.calls, vec!["sub_43DF50(0)"]);
        let mut only25 = [false; 30];
        only25[25] = true;
        assert!(sub_51bec0_plan(&only25, 0, 0, 0).calls.is_empty());
        assert_eq!(
            sub_51bec0_plan(&only25, 1, 0, 0).calls,
            vec!["sub_43DF50(1)"]
        );
        let mut axes = [false; 30];
        axes[22] = true;
        axes[24] = true;
        axes[26] = true;
        axes[29] = true;
        let single = sub_51bec0_plan(&axes, 0, 0, 9);
        assert_eq!(single.globals, [1, 0, 1, 0, 0, 0]);
        let two_player = sub_51bec0_plan(&axes, 1, 1, 9);
        assert_eq!(two_player.globals, [1, 1, 0, 1, 1, 0]);
    }

    #[test]
    fn clip_flags_and_quad_geometry() {
        let bounds = Sub5365a0Bounds {
            min_x: 10,
            max_x: 100,
            min_y: 20,
            max_y: 200,
            upper_y: 300,
        };
        assert_eq!(sub_5365a0_clip_flags(50, 50, bounds), 0);
        assert_eq!(sub_5365a0_clip_flags(-1, 50, bounds), 0x01);
        assert_eq!(sub_5365a0_clip_flags(101, 50, bounds), 0x02);
        assert_eq!(sub_5365a0_clip_flags(50, 19, bounds), 0x08);
        assert_eq!(sub_5365a0_clip_flags(50, 201, bounds), 0x04);
        assert_eq!(sub_5365a0_clip_flags(50, 300, bounds), 0x10);
        assert_eq!(sub_5365a0_clip_flags(5, 19, bounds), 0x09);
        assert_eq!(sub_5365a0_clip_flags(101, 250, bounds), 0x06);
        let quad_bounds = Sub5365a0Bounds {
            upper_y: 2_000_000_000,
            ..bounds
        };
        let quad = sub_5384d0_quad(50, 50, 10, quad_bounds);
        assert_eq!(quad.points, [[50, 50], [60, 50], [60, 60], [50, 60]]);
        assert_eq!(quad.flags, [0, 0, 0, 0]);
        assert_eq!(quad.top_y_bits, 0.99998474f32.to_bits());
        assert_eq!(quad.tiny_bits, 0.000015259022f32.to_bits());
        let bad = sub_5384d0_quad(-5, 250, 10, quad_bounds);
        assert_eq!(bad.flags, [0x05, 0x05, 0x05, 0x05]);
        let above = sub_5384d0_quad(
            50,
            50,
            10,
            Sub5365a0Bounds {
                upper_y: 1000,
                ..bounds
            },
        );
        assert_eq!(above.flags[0], 0x10);
    }

    #[test]
    fn sub_53bfa0_and_sub_53cc00_row_styles() {
        let s = sub_53bfa0_style(2, false, false, 2, 0);
        assert_eq!(
            (s.text_primary, s.outline, s.secondary_color, s.icon_index),
            (-1, -9189121, -3618616, 790)
        );
        let s = sub_53bfa0_style(2, false, false, 1, 0x10);
        assert_eq!(
            (s.text_primary, s.outline, s.secondary_color, s.icon_index),
            (-14109481, -16716288, -16777204, 790)
        );
        assert!(s.draw_button);
        assert!(!s.show_progress_bar);
        let s = sub_53bfa0_style(2, true, true, 1, 0x0C);
        assert_eq!(
            (s.text_primary, s.secondary_color, s.icon_index),
            (-7307136, -3618616, 789)
        );
        assert!(!s.draw_button);
        assert!(s.show_progress_bar);
        let s = sub_53bfa0_style(2, true, false, 1, 0x04);
        assert_eq!((s.text_primary, s.icon_index), (-1, 789));
        let mut st = Sub53cc00State::default();
        assert!(!sub_53cc00_admit(&mut st, 3, 4, false));
        assert!(sub_53cc00_admit(&mut st, 0, 4, false));
        assert_eq!(st.row_slot, 1);
        for row in 1..8 {
            assert!(sub_53cc00_admit(&mut st, row, 99, false));
        }
        assert_eq!(st.row_slot, 8);
        assert!(!sub_53cc00_admit(&mut st, 8, 99, false));
        let mut m = Sub53cc00State {
            row_slot: 0,
            current_slot: 5,
            mode_slot: 7,
        };
        assert!(!sub_53cc00_admit(&mut m, 1, 6, true));
        assert_eq!((m.row_slot, m.current_slot), (0, 5));
        assert!(sub_53cc00_admit(&mut m, 3, 7, true));
        assert_eq!((m.row_slot, m.current_slot), (1, 3));
    }

    #[test]
    fn sub_52a470_sub_52dc50_and_sub_52d470_arithmetic() {
        let s = sub_52a470_configure(2, "AUDIO/", "rock", 11, 22, 33, true);
        assert_eq!(s.slot_index, 116);
        assert_eq!(s.sound_name, "AUDIO/rock");
        assert_eq!(
            (s.field20, s.field60, s.field64, s.returned_a3),
            (33, 22, 11, Some(11))
        );
        let f = sub_52a470_configure(2, "AUDIO/", "rock", 11, 22, 33, false);
        assert!(!f.active);
        assert_eq!(f.returned_a3, None);

        let mut memory = [0u32; 12];
        memory[0] = 1;
        memory[1] = 16;
        memory[4] = 2;
        memory[5] = 8;
        memory[6] = 99;
        memory[7] = 4;
        let span = sub_52dc50_span(&memory, 0, 99, 10).unwrap();
        assert_eq!((span.total, span.records), (38, 3));
        memory[4] = 99;
        memory[5] = 4;
        let direct = sub_52dc50_span(&memory, 4, 99, 0).unwrap();
        assert_eq!((direct.total, direct.records), (4, 1));
        memory[1] = 0;
        assert!(sub_52dc50_span(&memory, 0, 99, 0).is_none());

        let l = sub_52d470_layout(2, 3, 2, 30000, 0).unwrap();
        assert_eq!(l.level_count, 2);
        assert_eq!(l.dwords[0], 1297241171);
        assert_eq!(l.dwords[2], 92);
        assert_eq!(l.dwords[4], 684);
        assert_eq!(l.dwords[6], 720);
        assert_eq!(l.dwords[8], 752);
        assert_eq!(l.dwords[9], 30000);
        assert_eq!((l.dwords[11], l.dwords[12]), (150, 50));
        assert_eq!(l.dwords[16], 752);
        assert_eq!(l.dwords[22], 92);
        assert_eq!(l.return_value, 720);
        assert!(sub_52d470_layout(1, 3, 2, 30000, 0).is_none());
        assert!(sub_52d470_layout(2, 17, 2, 30000, 0).is_none());
        assert!(sub_52d470_layout(2, 3, 4, 30000, 0).is_none());
        assert!(sub_52d470_layout(2, 3, 2, 30000, 6000).is_none());
    }

    #[test]
    fn sub_549400_decodes_family_model_stepping() {
        let intel = sub_549400_decode(Sub549400Vendor::Intel, 0x6F3);
        assert_eq!((intel.family, intel.model, intel.stepping), (6, 15, 3));
        assert_eq!(intel.extended_request, 1);
        assert!(intel.level5 && intel.level6);
        assert_eq!(intel.score, 2);
        let amd = sub_549400_decode(Sub549400Vendor::Amd, 0x5F0);
        assert_eq!(amd.extended_request, 0x8000_0001);
        assert_eq!((amd.family, amd.model, amd.stepping), (5, 15, 0));
        assert!(amd.level5 && !amd.level6);
        assert_eq!(amd.score, 1);
        let cyrix = sub_549400_decode(Sub549400Vendor::Cyrix, 0x4F2);
        assert_eq!(cyrix.extended_request, 1);
        assert_eq!((cyrix.family, cyrix.model, cyrix.stepping), (4, 15, 2));
        assert_eq!(cyrix.score, 0);
        let other = sub_549400_decode(Sub549400Vendor::Other, 0xA00);
        assert_eq!((other.family, other.score), (10, 2));
        assert_eq!(sub_549400_early(0), Some(12));
        assert_eq!(sub_549400_early(-1), Some(12));
        assert_eq!(sub_549400_early(1), None);
    }

    #[test]
    fn sub_53a7b0_words_and_slot_follow_availability() {
        let base = Sub53a7b0Input {
            mode_two: true,
            avail2: true,
            avail3: false,
            avail4: true,
            mismatch: true,
            word_82650c: 0,
            probe_515880: true,
            lookup_ok: true,
            lookup_index: 5,
            roster_base: 100,
            slot: 0,
        };
        let out = sub_53a7b0_outcome(base);
        assert_eq!(out.words, [1, 1, 0]);
        assert_eq!(out.slot_after, 0);
        assert_eq!(out.dword_8af53c, 105);
        assert!(!out.dword_8af54c_zero);
        assert_eq!(
            out.calls,
            vec![
                "sub_53D190",
                "sub_515890",
                "sub_516DC0",
                "sub_53BC60",
                "sub_53A9F0"
            ]
        );
        let out = sub_53a7b0_outcome(Sub53a7b0Input {
            word_82650c: 1,
            slot: 2,
            ..base
        });
        assert_eq!(out.words, [1, 1, 0]);
        assert_eq!(out.slot_after, 1);
        assert!(out.calls.contains(&"sub_516F30"));
        assert!(!out.calls.contains(&"sub_515890"));
        let out = sub_53a7b0_outcome(Sub53a7b0Input {
            avail3: true,
            slot: 2,
            lookup_index: -1,
            ..base
        });
        assert_eq!(out.slot_after, 2);
        assert_eq!(out.words[2], 1);
        assert!(out.dword_8af54c_zero);
        assert_eq!(out.dword_8af53c, -1);
        let local = sub_53a7b0_outcome(Sub53a7b0Input {
            mode_two: false,
            lookup_ok: false,
            ..base
        });
        assert_eq!(local.calls, vec!["sub_4EA310(1)", "sub_53A9F0"]);
        assert_eq!(local.words, [0, 0, 0]);
        assert_eq!(local.dword_8af53c, -1);
    }

    #[test]
    fn sub_52dfb0_queue_and_record_walk() {
        assert_eq!(sub_52dfb0_queue_pop_count(&[1, 2, 1, 0, 2]), 3);
        assert_eq!(sub_52dfb0_queue_pop_count(&[3, 1]), 0);
        let mut memory = vec![0u8; 64];
        memory[0..4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        memory[16..20].copy_from_slice(&5u32.to_le_bytes());
        memory[20..24].copy_from_slice(&8u32.to_le_bytes());
        memory[24..28].copy_from_slice(&7u32.to_le_bytes());
        memory[28..32].copy_from_slice(&16u32.to_le_bytes());
        let walk = sub_52dfb0_walk(&mut memory, 0, 40, 16, 2).unwrap();
        assert_eq!((walk.steps, walk.restarts, walk.code_after), (2, 1, 0));
        assert_eq!(&memory[16..20], &0xFFFF_FFFEu32.to_le_bytes());
        assert_eq!(&memory[20..24], &8u32.to_le_bytes());
        assert_eq!(
            sub_52dfb0_walk(&mut memory, 0, 40, 16, 5)
                .unwrap()
                .code_after,
            5
        );
        assert!(sub_52dfb0_walk(&mut memory, 0, 40, 0xFFFF_FFFF, 2).is_none());
    }

    #[test]
    fn sub_513f70_sub_5139c0_and_sub_515450_plans() {
        let none = sub_513f70_plan([false; 5]);
        assert!(none.callbacks.is_empty());
        assert_eq!((none.dword_7c4bec, none.dword_82651c), (0, 2));
        assert_eq!(none.calls, vec!["sub_4FB9C0(2)", "sub_4E55E0(&unk_8526B0)"]);
        let all = sub_513f70_plan([true; 5]);
        assert_eq!(all.callbacks.len(), 6);
        assert_eq!(all.callbacks[0], ("escape", 33, 0x514230));
        assert_eq!(all.callbacks[4], ("personalist", 41, 0x514C90));
        assert_eq!(all.list_fields, Some([0x514C90, 0x514450, 0x8526B0]));

        let p = sub_5139c0_plan(Sub5139c0Input {
            dialog_active: true,
            has_escape: true,
            has_logon: true,
            has_create: true,
            has_accountinfo: true,
            login_prereq: false,
            dword_825d44: true,
            dword_5beed8: true,
        });
        assert_eq!(p.calls, vec!["sub_517360(0)"]);
        assert!(p.logon_flag_or_one);
        assert!(p.clear_5beed8);
        assert_eq!(p.callbacks.len(), 4);
        assert_eq!(p.callbacks[3], ("accountinfo", 17, 0x513B30));
        let prereq = sub_5139c0_plan(Sub5139c0Input {
            has_logon: true,
            login_prereq: true,
            dword_825d44: true,
            dword_5beed8: true,
            ..Sub5139c0Input::default()
        });
        assert_eq!(prereq.calls, vec!["sub_491060", "sub_513C50"]);
        assert!(!prereq.logon_flag_or_one);
        assert!(prereq.clear_5beed8);

        let l = sub_515450_plan(true, [true; 5], "lobby", "Shift");
        assert_eq!(l.calls.iter().filter(|c| **c == "sub_517360(0)").count(), 4);
        assert_eq!(l.shiftme_text.as_deref(), Some("lobby Shift"));
        assert_eq!(l.lobbylist_fields, Some([0x515FF0, 0x5158D0, 0x852758]));
        assert_eq!(l.allocated_bytes, 25600);
        assert!(l.calls.ends_with(&["sub_45F2B0", "sub_53B000"]));
        let l0 = sub_515450_plan(false, [false; 5], "x", "y");
        assert_eq!(
            l0.calls.iter().filter(|c| **c == "sub_517360(0)").count(),
            2
        );
        assert!(l0.callbacks.is_empty());
        assert_eq!(l0.shiftme_text, None);
    }

    #[test]
    fn sub_515140_and_sub_516170_state_transitions() {
        let missing = sub_515140_outcome(false, true, true, true, true);
        assert_eq!((missing.result, missing.word), (0, None));
        let ok = sub_515140_outcome(true, true, false, true, false);
        assert_eq!((ok.result, ok.word), (0, Some(3)));
        assert!(ok.ran_dialog && ok.ran_517680);
        let busy = sub_515140_outcome(true, true, true, true, true);
        assert_eq!((busy.result, busy.word), (5, Some(2)));
        let silent = sub_515140_outcome(true, true, true, false, true);
        assert_eq!((silent.result, silent.ran_dialog), (0, false));

        let active = sub_516170_plan(true, 0, 0, 77, true, true, "bob", "Room");
        assert_eq!((active.dword_826518, active.dword_7c4bec), (3, 4));
        assert_eq!(active.dword_8535ac, 1);
        assert_eq!(
            active.calls,
            vec![
                "sub_517360(&dword_85356C)",
                "sub_517360(0)",
                "sub_4FB9C0",
                "sub_53B000",
                "sub_45F2B0",
                "sub_516B90"
            ]
        );
        assert_eq!(
            active.callbacks,
            vec![("escape", 33, 0x516340), ("shiftme", 22, 0)]
        );
        assert_eq!(active.shiftme_text.as_deref(), Some("bob Room"));
        let active_nonzero = sub_516170_plan(true, 3, 0, 77, false, false, "bob", "Room");
        assert_eq!(active_nonzero.dword_8535ac, 0);
        assert_eq!(
            active_nonzero
                .calls
                .iter()
                .filter(|c| **c == "sub_517360(&dword_85356C)")
                .count(),
            0
        );
        let idle = sub_516170_plan(false, 0, 0, 77, false, false, "bob", "Room");
        assert_eq!((idle.dword_8535ac, idle.dword_7c4d3c), (77, 77));
        let blocked = sub_516170_plan(false, 0, 2, 77, false, false, "bob", "Room");
        assert_eq!((blocked.dword_8535ac, blocked.dword_7c4d3c), (1, 0));
        assert_eq!(
            blocked
                .calls
                .iter()
                .filter(|c| **c == "sub_517360(&dword_85356C)")
                .count(),
            1
        );
    }

    #[test]
    fn sub_51b610_resend_and_finalize() {
        assert!(!sub_51b610_resend_due(0, 1));
        assert!(!sub_51b610_resend_due(128, 1));
        assert!(sub_51b610_resend_due(129, 1));
        assert!(!sub_51b610_resend_due(256, 2));
        assert!(sub_51b610_resend_due(257, 2));

        let input = Sub51b610Input {
            word_826518: 1,
            start_tick: 100,
            stored_tick: 50,
            cmp_result: 1,
            cmp_less_word: 0,
        };
        let d = sub_51b610_finalize(input);
        assert!(d.returned && !d.write_82656a);
        let input = Sub51b610Input {
            word_826518: 2,
            start_tick: 100,
            stored_tick: 101,
            cmp_result: 1,
            cmp_less_word: 0,
        };
        let d = sub_51b610_finalize(input);
        assert_eq!(
            (d.returned, d.word_82650c, d.dword_7c4d24, d.write_82656a),
            (true, 0, 1, true)
        );
        let input = Sub51b610Input {
            word_826518: 2,
            start_tick: 100,
            stored_tick: 99,
            cmp_result: 1,
            cmp_less_word: 0,
        };
        let d = sub_51b610_finalize(input);
        assert_eq!(
            (d.returned, d.word_82650c, d.dword_7c4d24, d.write_82656a),
            (true, 1, 0, true)
        );
        let input = Sub51b610Input {
            word_826518: 2,
            start_tick: 100,
            stored_tick: 100,
            cmp_result: -1,
            cmp_less_word: 0,
        };
        let d = sub_51b610_finalize(input);
        assert_eq!(
            (d.returned, d.word_82650c, d.dword_7c4d24, d.write_82656a),
            (true, 0, 1, true)
        );
        let input = Sub51b610Input {
            word_826518: 2,
            start_tick: 100,
            stored_tick: 100,
            cmp_result: 0,
            cmp_less_word: 0,
        };
        let d = sub_51b610_finalize(input);
        assert_eq!((d.returned, d.write_82656a), (false, false));
        let input = Sub51b610Input {
            word_826518: 2,
            start_tick: 100,
            stored_tick: 100,
            cmp_result: 1,
            cmp_less_word: 0,
        };
        let d = sub_51b610_finalize(input);
        assert_eq!(
            (d.returned, d.word_82650c, d.dword_7c4d24, d.write_82656a),
            (true, 1, 0, true)
        );
    }

    #[test]
    fn sub_51a530_selects_nearest_eligible_row() {
        let e = |value, kind, flags, age| Sub51a530Entry {
            value,
            ratio: value * 3 / 4,
            kind,
            flags,
            age,
        };
        let entries = [
            e(60, 16, 1, 12),
            e(72, 16, 1, 500),
            e(84, 16, 1, 12),
            e(72, 32, 1, 500),
        ];
        assert_eq!(sub_51a530_select(&entries, 72, 10, 0, 0), 2);
        assert_eq!(sub_51a530_select(&entries[..1], 72, 10, 0, 0), 1);
        assert_eq!(sub_51a530_select(&entries, 72, 10, 32, 0), 4);
        assert_eq!(sub_51a530_select(&entries, 72, 10, 32, 1), 2);
        let ineligible = [
            e(72, 16, 2, 500),
            e(72, 16, 0, 500),
            e(72, 16, 1, 11),
            e(73, 16, 1, 500),
            e(72, 17, 1, 500),
        ];
        assert_eq!(sub_51a530_select(&ineligible, 72, 10, 0, 0), 1);
    }

    #[test]
    fn sub_55edd0_padding_and_task_template() {
        assert_eq!(sub_55edd0_padded_size(0), 0);
        assert_eq!(sub_55edd0_padded_size(1), 4);
        assert_eq!(sub_55edd0_padded_size(2), 4);
        assert_eq!(sub_55edd0_padded_size(4), 4);
        assert_eq!(sub_55edd0_padded_size(5), 8);
        assert_eq!(SUB55EDD0_TASK[0], 112);
        assert_eq!(SUB55EDD0_TASK[1], 1);
        assert_eq!(SUB55EDD0_TASK[4], 16);
        assert_eq!(SUB55EDD0_TASK[5], 1);
        assert_eq!(SUB55EDD0_TASK[11], 3000);
        assert_eq!(sub_55edd0_plan(0, true, 9, 0), (0, 0, None));
        assert_eq!(sub_55edd0_plan(1, false, 9, 0), (0, 0, None));
        assert_eq!(sub_55edd0_plan(1, true, 9, 0), (1, 12, None));
        assert_eq!(sub_55edd0_plan(1, true, 9, -3), (0, 12, Some(15)));
    }

    #[test]
    fn sub_56a450_accumulate_and_base_choice() {
        assert_eq!(sub_56a450_accumulate(10, b"123", false), 123);
        assert_eq!(sub_56a450_accumulate(10, b"45", true), -45);
        assert_eq!(sub_56a450_accumulate(16, b"1A", false), 26);
        assert_eq!(sub_56a450_accumulate(16, b"FF", false), 255);
        assert_eq!(sub_56a450_accumulate(8, b"10", false), 8);
        assert_eq!(sub_56a450_accumulate(10, b"0", false), 0);
        assert_eq!(sub_56a450_base(0, true, false), 8);
        assert_eq!(sub_56a450_base(0, true, true), 16);
        assert_eq!(sub_56a450_base(0, false, false), 10);
        assert_eq!(sub_56a450_base(16, true, true), 16);
        assert_eq!(sub_56a450_base(16, true, false), 16);
        assert_eq!(sub_56a450_base(2, true, false), 2);
    }

    #[test]
    fn sub_569da8_bounded_copy() {
        let r = sub_569da8_copy(5, 1, b"hello!");
        assert_eq!((r.consumed, r.written, r.wide), (5, 5, false));
        assert_eq!(r.output, b"hello");
        let r = sub_569da8_copy(5, 0, b"hello!");
        assert_eq!((r.consumed, r.written), (5, 0));
        let r = sub_569da8_copy(5, 3, b"hello!");
        assert_eq!((r.consumed, r.written), (0, 0));
        let r = sub_569da8_copy(-1, 1, b"abc");
        assert_eq!((r.consumed, r.output), (1, vec![b'a']));
        let r = sub_569da8_copy(2, 0x21, b"hi");
        assert_eq!(
            (r.written, r.wide, r.output),
            (4, true, vec![b'h', 0, b'i', 0])
        );
        let r = sub_569da8_copy(4, 1, b"ab");
        assert_eq!((r.consumed, r.output), (2, vec![b'a', b'b']));
    }

    #[test]
    fn sub_517e10_callback_install_plan() {
        let p = sub_517e10_plan(17, false, 0, true);
        assert_eq!((p.result, p.install_853688), (17, true));
        assert_eq!(p.callbacks[0], (8, 0x44F2D0));
        assert_eq!(p.callbacks[1], (9, 0x44F370));
        assert_eq!(p.callbacks[2], (10, 0));
        assert_eq!(p.callbacks[3], (11, 0x44F2D0));
        assert_eq!(p.callbacks[4], (12, 0x44F370));
        assert_eq!(p.callbacks[5], (13, 0));
        let p = sub_517e10_plan(17, true, 55, false);
        assert_eq!((p.result, p.install_853688), (55, false));
    }

    #[test]
    fn sub_51e990_atlas_and_sub_514280_dialog() {
        let atlas = sub_51e990_atlas(false);
        assert_eq!(
            (
                atlas[0].slot,
                atlas[0].id,
                atlas[0].width,
                atlas[0].height,
                atlas[0].x
            ),
            (16, 8, 32, 20, 0)
        );
        assert_eq!((atlas[1].slot, atlas[1].x), (36, 548));
        assert_eq!((atlas[2].slot, atlas[2].x), (584, 40));
        assert_eq!(
            (
                atlas[3].slot,
                atlas[3].id,
                atlas[3].width,
                atlas[3].height,
                atlas[3].x
            ),
            (598, 14, 20, 20, 20)
        );
        assert_eq!((atlas[3].v0, atlas[3].v1), (0.921875, 1.0));
        let timed = sub_51e990_atlas(true);
        assert_eq!((timed[3].v0, timed[3].v1), (0.83984375, 0.91796875));
        assert_eq!(
            (atlas[0].u0, atlas[0].u1, atlas[0].v0, atlas[0].v1),
            (0.26171875, 0.34765625, 0.703125, 0.83203125)
        );
        assert_eq!(sub_51e990_width(640), 428);
        assert_eq!(sub_51e990_width(1280), 856);
        assert_eq!(sub_51e990_width(0), 0);

        assert_eq!(sub_514280_dialog(true, 0), None);
        let d = sub_514280_dialog(false, 0).unwrap();
        assert!(d.copied_default);
        assert_eq!(
            (
                d.label_index,
                d.mode,
                d.buttons,
                d.max_len,
                d.flags,
                d.callback,
                d.tail
            ),
            (0, 1, 2, 0xA, 3, 0x514760, -1)
        );
        let d = sub_514280_dialog(false, 4).unwrap();
        assert!(!d.copied_default);
        assert_eq!(d.label_index, 4);
    }
}
