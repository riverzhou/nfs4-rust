//! Retail 4.50 function alignment batch 242.
//!
//! Every model below is derived from the Hex-Rays body (or the recorded
//! disassembly fallback for `sub_517890`) under `re/decompiled/all/` (index
//! `re/decompiled/index.json`).  The section comment names the original entry
//! address (image base `0x00400000`).  All addressed functions are
//! `untouched`, non-library, non-thunk, `decompiled_ok` rows of
//! `docs/data/function_inventory.json` whose names did not occur in
//! `docs/FUNCTION_ALIGNMENT.md`, `crates/**/*.rs` or another pending snippet
//! when this batch was selected.  Assertions pin decompiled constants, field
//! offsets and arithmetic; helpers which stop at an OS/engine callback only
//! model the deterministic part and are marked `partial` in the ledger.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00517890: menu-event predicate (frame event / escape handling)
// ---------------------------------------------------------------------------

/// `sub_517890` @ `0x00517890`.
///
/// The decompiled body reads `sub_49EA40(1)`, then either asks
/// `sub_484A70(v5, ...)` when the network path (`sub_480190() != 0`) is
/// active, or treats key 27 (Escape) as handled.  The return value is
/// `v4 == 1`.  When `v5 == 0` on the network path the original leaves `v4`
/// untouched, so this model conservatively reports "not handled".
pub fn sub_517890_escape_or_handled(
    network_active: bool,
    menu_key: i32,
    handled_by_menu: bool,
) -> bool {
    if !network_active {
        menu_key == 27
    } else if menu_key == 0 {
        false
    } else {
        handled_by_menu
    }
}

// ---------------------------------------------------------------------------
// 0x00516810: network start gate and failure cleanup
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub516810Outcome {
    pub status: u8,
    /// The failure path sets `dword_853568 = -2` when it was zero.
    pub clears_minus_two: bool,
    /// The filter-registration failure path releases `byte_852760`.
    pub releases_filter: bool,
}

/// `sub_516810` @ `0x00516810`.  Returns 1 only when both
/// `sub_4F1630(...)` and `sub_4FC3F0(0, sub_517890, ..., byte_852760)` succeed.
pub fn sub_516810_outcome(setup_ok: bool, filter_ok: bool) -> Sub516810Outcome {
    if !setup_ok {
        Sub516810Outcome {
            status: 0,
            clears_minus_two: true,
            releases_filter: false,
        }
    } else if !filter_ok {
        Sub516810Outcome {
            status: 0,
            clears_minus_two: false,
            releases_filter: true,
        }
    } else {
        Sub516810Outcome {
            status: 1,
            clears_minus_two: false,
            releases_filter: false,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00517240: LAN startup result mapping
// ---------------------------------------------------------------------------

/// `sub_517240` @ `0x00517240`.
///
/// Already enabled returns 1 immediately.  Otherwise a zero context-init
/// result is propagated unchanged; a non-zero result runs the removal path
/// and only sets the enabled flag (`dword_8535D4`) when `sub_5465A0` succeeds.
pub fn sub_517240_start(already_enabled: bool, init_result: i32, context_ok: bool) -> (i32, bool) {
    if already_enabled {
        return (1, true);
    }
    if init_result != 0 {
        if context_ok {
            (1, true)
        } else {
            (0, false)
        }
    } else {
        (init_result, false)
    }
}

// ---------------------------------------------------------------------------
// 0x00514FF0: lobby menu wait loops
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub514ff0Outcome {
    Escape,
    EnterLobby,
}

/// `sub_514FF0` @ `0x00514FF0`.
///
/// The menu table is `[sub_515270, sub_515E10, sub_515200]` with slots
/// `v5[4]=832, v5[5]=0, v5[6]=1`.  After the pre-reset wait loop the second
/// loop turns a pending event into `dword_7C4BEC=4`, `dword_826518=3` and
/// returns 1.  The decompiled wait loops have no iteration bound of their own,
/// so this plan only abstracts their observable outcome.
pub fn sub_514ff0_plan(
    init_ok: bool,
    waits_before_reset: bool,
    escape_before_reset: bool,
    pending_at_check: bool,
) -> (Sub514ff0Outcome, bool, bool) {
    if init_ok && waits_before_reset && escape_before_reset {
        return (Sub514ff0Outcome::Escape, false, false);
    }
    if pending_at_check {
        (Sub514ff0Outcome::EnterLobby, true, true)
    } else {
        (Sub514ff0Outcome::Escape, false, false)
    }
}

// ---------------------------------------------------------------------------
// 0x00554320: audio stream-node release plan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub554320Node {
    pub kind: u32,
    pub field28: u32,
    pub field24: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub554320Plan {
    pub released_field28: Option<u32>,
    pub released_field24: Option<u32>,
    pub cleared_field28: bool,
    pub cleared_field24: bool,
    pub retried_after_empty: bool,
}

/// `sub_554320` @ `0x00554320`.
///
/// A found node with kind 1 or 2 and a non-zero `+28` field is released and
/// cleared.  On an empty first lookup the code calls `sub_553C40`, retries,
/// and clears `+24`; that field is released only when non-zero and different
/// from the shared `*(dword_9E9510 + 20)` owner.
pub fn sub_554320_release(
    first: Option<Sub554320Node>,
    retry: Option<Sub554320Node>,
    shared_field24: u32,
) -> Sub554320Plan {
    if let Some(node) = first {
        let mut plan = Sub554320Plan {
            released_field28: None,
            released_field24: None,
            cleared_field28: false,
            cleared_field24: false,
            retried_after_empty: false,
        };
        if (node.kind == 1 || node.kind == 2) && node.field28 != 0 {
            plan.released_field28 = Some(node.field28);
            plan.cleared_field28 = true;
        }
        return plan;
    }
    let mut plan = Sub554320Plan {
        released_field28: None,
        released_field24: None,
        cleared_field28: false,
        cleared_field24: false,
        retried_after_empty: true,
    };
    if let Some(node) = retry {
        if node.field24 != 0 && node.field24 != shared_field24 {
            plan.released_field24 = Some(node.field24);
        }
        plan.cleared_field24 = true;
    }
    plan
}

// ---------------------------------------------------------------------------
// 0x005448E0: fixed-rate division and percentage budget
// ---------------------------------------------------------------------------

/// `sub_5448E0` @ `0x005448E0`: `dword_7C3D44` 1 halves, 2 quarters (the
/// decompiled signed/4 sequence is equivalent to truncating division), other
/// values leave the budget unchanged.  `dword_8B1BAC * budget / 100` is kept
/// as wrapping 32-bit arithmetic followed by signed truncation.
pub fn sub_5448e0_scale(value: i32, mode: u32) -> i32 {
    match mode {
        1 => value / 2,
        2 => value / 4,
        _ => value,
    }
}

/// `sub_5448E0` @ `0x005448E0`: percentage budget after the mode divisor.
pub fn sub_5448e0_budget(value: i32, mode: u32, percent: i32) -> i32 {
    sub_5448e0_scale(value, mode).wrapping_mul(percent) / 100
}

// ---------------------------------------------------------------------------
// 0x00528A20: scorelist / spawnlist label and slot table plan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub528a20Label {
    SpecialChbn,
    SpecialChbd,
    Spawn { prefix: &'static str, index: u32 },
    Score { index: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub528a20Slot {
    pub first: Option<Sub528a20Label>,
    pub second: Option<Sub528a20Label>,
    pub first_entry_addr: u32,
    pub second_entry_addr: u32,
}

/// `sub_528A20` @ `0x00528A20`.
///
/// For present first-table entries, index 12 in the 4-player mode picks the
/// `aChbn`/`aChbd` literal, all others format `SN%02d` when
/// `dword_7C4CF8 != 0`, else `SP%02d`.  Present second-table entries always
/// format `SL%02d`.  Entry addresses are `0x87F5EC + 12*i` and
/// `0x87F6AC + 12*i`.
pub fn sub_528a20_slot(
    index: u32,
    first_present: bool,
    second_present: bool,
    mode4: bool,
    special_twelve: bool,
    use_b: bool,
) -> Sub528a20Slot {
    let first = if !first_present {
        None
    } else if index == 12 && mode4 {
        Some(if special_twelve {
            Sub528a20Label::SpecialChbn
        } else {
            Sub528a20Label::SpecialChbd
        })
    } else if use_b {
        Some(Sub528a20Label::Spawn {
            prefix: "SN",
            index,
        })
    } else {
        Some(Sub528a20Label::Spawn {
            prefix: "SP",
            index,
        })
    };
    let second = if second_present {
        Some(Sub528a20Label::Score { index })
    } else {
        None
    };
    Sub528a20Slot {
        first,
        second,
        first_entry_addr: 0x0087_F5ECu32.wrapping_add(12u32.wrapping_mul(index)),
        second_entry_addr: 0x0087_F6ACu32.wrapping_add(12u32.wrapping_mul(index)),
    }
}

// ---------------------------------------------------------------------------
// 0x00548A20: timer resolution clamp and period arithmetic
// ---------------------------------------------------------------------------

/// `sub_548A20` @ `0x00548A20`: requests outside 1..=10000 become 100.
pub fn sub_548a20_interval(requested: i32) -> i32 {
    if requested <= 0 || requested > 10_000 {
        100
    } else {
        requested
    }
}

/// `sub_548A20` @ `0x00548A20`: `dword_9E6D00 = 65_536_000 / interval`.
pub fn sub_548a20_period_us(requested: i32) -> i32 {
    65_536_000 / sub_548a20_interval(requested)
}

// ---------------------------------------------------------------------------
// 0x0056BFD0: token leading-byte dispatch and header layout
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub56bfd0Action {
    DirectPayload,
    StyledWrite,
    CopyThenConvert,
    ConvertWrite,
    WriteOnly,
    Classify,
    QuoteThenWrite,
    HashClassify,
    Default,
}

/// `sub_56BFD0` @ `0x0056BFD0`: 0x29 returns the payload pointer directly;
/// the other leading bytes dispatch to the handlers visible in the switch.
pub fn sub_56bfd0_action(tag: u8) -> Sub56bfd0Action {
    match tag {
        0x29 => Sub56bfd0Action::DirectPayload,
        b'$' => Sub56bfd0Action::StyledWrite,
        b'.' => Sub56bfd0Action::CopyThenConvert,
        b'-' => Sub56bfd0Action::ConvertWrite,
        b'*' => Sub56bfd0Action::WriteOnly,
        b',' => Sub56bfd0Action::Classify,
        b'"' => Sub56bfd0Action::QuoteThenWrite,
        b'#' => Sub56bfd0Action::HashClassify,
        _ => Sub56bfd0Action::Default,
    }
}

/// `sub_56BFD0` @ `0x0056BFD0`: dword at header+2, high 16 bits (the word at
/// +4) is the record size, and the payload starts at +16.
pub fn sub_56bfd0_header(bytes: &[u8]) -> Option<(u8, u16, usize)> {
    if bytes.len() < 16 {
        None
    } else {
        Some((bytes[0], u16::from_le_bytes([bytes[4], bytes[5]]), 16))
    }
}

// ---------------------------------------------------------------------------
// 0x00575870: serial slot cleanup state table
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub575870Cleanup {
    pub purge: Option<u32>,
    pub clear_12_16: bool,
    pub clear_560_564: bool,
    pub close_and_release: bool,
    pub next_state: u32,
}

/// `sub_575870` @ `0x00575870`: per-slot action for `*(DWORD *)slot` and the
/// following `*(DWORD *)slot = 0`.  State 2 purges 0x0A and clears +12/+16;
/// state 3 purges 5 and clears +560/+564; state 4 purges 0x0F, closes the
/// handle, releases +40/+588 and drops one of the 16 slots.
pub fn sub_575870_slot_cleanup(state: u32) -> Sub575870Cleanup {
    match state {
        2 => Sub575870Cleanup {
            purge: Some(0x0A),
            clear_12_16: true,
            clear_560_564: false,
            close_and_release: false,
            next_state: 0,
        },
        3 => Sub575870Cleanup {
            purge: Some(5),
            clear_12_16: false,
            clear_560_564: true,
            close_and_release: false,
            next_state: 0,
        },
        4 => Sub575870Cleanup {
            purge: Some(0x0F),
            clear_12_16: false,
            clear_560_564: false,
            close_and_release: true,
            next_state: 0,
        },
        _ => Sub575870Cleanup {
            purge: None,
            clear_12_16: false,
            clear_560_564: false,
            close_and_release: false,
            next_state: 0,
        },
    }
}

// ---------------------------------------------------------------------------
// 0x0052CB10: stream chunk header consumption step
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub52cb10Outcome {
    NeedMore,
    Blocked,
    Complete,
    Cancelled,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52cb10Input {
    pub available: u32,
    pub record_size: u32,
    pub lookup: i32,
    pub mode: u32,
    pub first_dword: u32,
    pub target: u32,
    pub total_before: u32,
    pub threshold: u32,
    pub pending_before: bool,
    pub area_old_acc: u32,
    pub area_base: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52cb10Step {
    pub outcome: Sub52cb10Outcome,
    pub consumed: u32,
    pub total: u32,
    pub area_accum_after: u32,
    pub area_ptr_set: bool,
    pub pending: bool,
    pub first_dword: u32,
    pub tagged: u32,
    pub flagged_minus_two: bool,
}

/// `sub_52CB10` @ `0x0052CB10`: one iteration of the chunk loop.
///
/// Requires 8 bytes, rejects a record size whose high byte is non-zero
/// (`sub_4010E0`), and blocks when `pos + size > end`.  A non-negative lookup
/// tags `*(DWORD *)(p + 4) |= lookup << 24`; the area slot is addressed as
/// `16*lookup - 16 + base`.  Mode 4 cancels without advancing.  Crossing
/// `+52` clears the pending flag at `+56`; `lookup == -2` logs an error and
/// writes `-2` over the first dword.
pub fn sub_52cb10_step(input: &Sub52cb10Input) -> Sub52cb10Step {
    let untouched = Sub52cb10Step {
        outcome: Sub52cb10Outcome::NeedMore,
        consumed: 0,
        total: input.total_before,
        area_accum_after: input.area_old_acc,
        area_ptr_set: false,
        pending: input.pending_before,
        first_dword: input.first_dword,
        tagged: input.record_size,
        flagged_minus_two: false,
    };
    if input.available < 8 {
        return untouched;
    }
    if input.record_size & 0xFF00_0000 != 0 {
        return Sub52cb10Step {
            outcome: Sub52cb10Outcome::Error,
            ..untouched
        };
    }
    if input.available < input.record_size {
        return Sub52cb10Step {
            outcome: Sub52cb10Outcome::Blocked,
            ..untouched
        };
    }
    let mut out = untouched;
    if input.lookup >= 0 {
        out.tagged = input.record_size | ((input.lookup as u32) << 24);
        if input.mode != 4 {
            out.area_accum_after = input.area_old_acc.wrapping_add(input.record_size);
            out.area_ptr_set = input.area_old_acc == 0;
            out.consumed = input.record_size;
            out.total = input.total_before.wrapping_add(input.record_size);
            if input.total_before < input.threshold && out.total >= input.threshold {
                out.pending = false;
            }
        }
        out.outcome = if input.mode == 4 {
            Sub52cb10Outcome::Cancelled
        } else if input.first_dword == input.target {
            Sub52cb10Outcome::Complete
        } else {
            Sub52cb10Outcome::NeedMore
        };
    } else {
        if input.lookup == -2 {
            out.flagged_minus_two = true;
        }
        if input.mode != 4 {
            out.first_dword = 0xFFFF_FFFE;
            out.consumed = input.record_size;
        }
        out.outcome = if input.mode == 4 {
            Sub52cb10Outcome::Cancelled
        } else if out.first_dword == input.target {
            Sub52cb10Outcome::Complete
        } else {
            Sub52cb10Outcome::NeedMore
        };
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00577110: read callback accumulation and compaction
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub577110Outcome {
    pub a1_8: i32,
    pub consumed: i32,
    pub remaining: i32,
    pub done: bool,
}

/// `sub_577110` @ `0x00577110`.
///
/// In the direct path (`*(u8 *)(handler+31) != 0`) the callback supplies the
/// new total stored at `+8`; the parse helper runs once when it is non-zero.
/// Otherwise the callback result is added to the old `+8`, the parser is
/// called repeatedly after the accumulated byte count, and only the unparsed
/// tail is kept.  Decompiled constants `+8`, `+6`, `+40`, `+24` are pinned by
/// the caller's fields.
pub fn sub_577110_read(
    direct_buffer: bool,
    field6: i32,
    a1_8_before: i32,
    callback_result: i32,
    parse_results: &[i32],
    stop_flag: bool,
    parse_done: bool,
) -> Sub577110Outcome {
    if direct_buffer {
        if callback_result == 0 {
            return Sub577110Outcome {
                a1_8: 0,
                consumed: 0,
                remaining: 0,
                done: false,
            };
        }
        let consumed = parse_results.first().copied().unwrap_or(0);
        return Sub577110Outcome {
            a1_8: callback_result,
            consumed,
            remaining: callback_result.wrapping_sub(consumed),
            done: parse_done,
        };
    }
    let total = callback_result.wrapping_add(a1_8_before);
    if total == 0 {
        return Sub577110Outcome {
            a1_8: 0,
            consumed: 0,
            remaining: 0,
            done: false,
        };
    }
    let _ = field6;
    let mut consumed = 0i32;
    let mut idx = 0usize;
    loop {
        let v = parse_results.get(idx).copied().unwrap_or(0);
        consumed = consumed.wrapping_add(v);
        idx += 1;
        if !(v > 0 && !stop_flag) {
            break;
        }
        if idx >= parse_results.len() {
            break;
        }
    }
    Sub577110Outcome {
        a1_8: total,
        consumed,
        remaining: total.wrapping_sub(consumed),
        done: false,
    }
}

// ---------------------------------------------------------------------------
// 0x0053A280: menu geometry and list counts
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub53a280Row {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub53a280Geometry {
    pub list_counts: [u32; 3],
    pub marker_v3: i32,
    pub rows: [Sub53a280Row; 8],
}

/// `sub_53A280` @ `0x0053A280`.
///
/// The three list chunks at `unk_8AF090` (stride 288 = 72 dwords) hold 6, 2
/// and 6 entries.  Each of the eight score rows is
/// `(275, 14*i + 123, 614, 14*i + 137)` with width 339 and height 14; the
/// calls `sub_530080` fill label pointers which are outside this model.
pub fn sub_53a280_geometry(marker_v3: i32) -> Sub53a280Geometry {
    let mut rows = [Sub53a280Row {
        x0: 0,
        y0: 0,
        x1: 0,
        y1: 0,
        width: 0,
        height: 0,
    }; 8];
    for (i, row) in rows.iter_mut().enumerate() {
        let i = i as i32;
        let y0 = 14 * i + 123;
        let y1 = y0 + 14;
        *row = Sub53a280Row {
            x0: 275,
            y0,
            x1: 614,
            y1,
            width: 614 - 275,
            height: y1 - y0,
        };
    }
    Sub53a280Geometry {
        list_counts: [6, 2, 6],
        marker_v3,
        rows,
    }
}

// ---------------------------------------------------------------------------
// 0x00518550: LAN lookup retry / bind plan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub518550Plan {
    pub status: i32,
    pub attempts: u32,
    pub handle_cleared: bool,
    pub flag_853694: bool,
    pub callback_called: bool,
}

fn bind_outcome(bind_result: i32, attempts: u32) -> (i32, u32, bool, bool) {
    if bind_result == 1 {
        (0, attempts, false, true)
    } else if bind_result == 0 {
        // `v23 == 0` survives the failed bind, so the subsequent
        // `if (v23 == 0) dword_853694 = 1` still executes.
        (-20, attempts, true, true)
    } else {
        (-20, attempts, true, false)
    }
}

/// `sub_518550` @ `0x00518550`.
///
/// The lookup runs at most twice while it returns `-2`; `dword_825DE4` is
/// called with 10 entries.  A non-negative handle is bound with
/// `dword_825DEC(handle, 55, 1, ..., 0x4000)`; success is exactly result 1,
/// otherwise `dword_825E0C` closes the handle and the status becomes -20.
/// The callback at `+84` is called on the configured context, and the global
/// enable flag is set only for status 0.
pub fn sub_518550_plan(
    already_enabled: bool,
    probe_ok: bool,
    lookup_results: [i32; 2],
    bind_result: i32,
) -> Sub518550Plan {
    if already_enabled {
        return Sub518550Plan {
            status: 0,
            attempts: 0,
            handle_cleared: false,
            flag_853694: true,
            callback_called: false,
        };
    }
    if !probe_ok {
        return Sub518550Plan {
            status: 0,
            attempts: 0,
            handle_cleared: false,
            flag_853694: false,
            callback_called: false,
        };
    }
    let first = lookup_results[0];
    let (status, attempts, handle_cleared, bound_flag) = if first >= 0 {
        bind_outcome(bind_result, 1)
    } else if first == -2 {
        let second = lookup_results[1];
        if second >= 0 {
            bind_outcome(bind_result, 2)
        } else {
            (second, 2, false, false)
        }
    } else {
        (first, 1, false, false)
    };
    Sub518550Plan {
        status,
        attempts,
        handle_cleared,
        flag_853694: bound_flag,
        callback_called: true,
    }
}

// ---------------------------------------------------------------------------
// 0x00514660: lobby wait completion marker
// ---------------------------------------------------------------------------

/// `sub_514660` @ `0x00514660`.  The function always returns 0; the extra
/// byte pointer receives 1 only when the wait loop ends with
/// `dword_853568 == -17` (and an earlier Escape path skips the write).
pub fn sub_514660_outcome(
    escape_before_wait: bool,
    final_status: i32,
    marker_ptr_present: bool,
) -> (u8, bool) {
    if escape_before_wait {
        return (0, false);
    }
    if final_status == -17 && marker_ptr_present {
        (0, true)
    } else {
        (0, false)
    }
}

// ---------------------------------------------------------------------------
// 0x005156D0: lobby mode mapping and wait result
// ---------------------------------------------------------------------------

/// `sub_5156D0` @ `0x005156D0`: knockout maps to 2, tournament to 1, others 0.
pub fn sub_5156d0_mode(is_knockout: bool, is_tournament: bool) -> i32 {
    if is_knockout {
        2
    } else if is_tournament {
        1
    } else {
        0
    }
}

/// `sub_5156D0` @ `0x005156D0`: the wait loop returns 1 when the pending
/// predicate wins; a non-zero status or Escape returns 0.
pub fn sub_5156d0_wait(pending_wins: bool, signal_seen: bool) -> u8 {
    if pending_wins && !signal_seen {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00515B20: join preconditions
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub515b20Plan {
    pub marker: bool,
    pub delegates_to_5163f0: bool,
    pub clears_byte_853250: bool,
    pub calls_515a70: bool,
}

/// `sub_515B20` @ `0x00515B20`.
///
/// Mode 3 sets the marker; mode 1 checks `sub_4819F0() == 1`, then the empty
/// name, then `sub_4E5350`.  A successful non-empty join with
/// `word_853258 != 1` clears `byte_853250` and tail-calls `sub_5163F0(1)`,
/// otherwise it reports through `sub_515A70`; all paths return 0 from the
/// caller's perspective.
pub fn sub_515b20_plan(
    mode: i32,
    already_connected: bool,
    send_result_nonzero: bool,
    lobby_flag_is_one: bool,
) -> Sub515b20Plan {
    if mode != 1 {
        return Sub515b20Plan {
            marker: mode == 3,
            delegates_to_5163f0: false,
            clears_byte_853250: false,
            calls_515a70: false,
        };
    }
    if already_connected {
        return Sub515b20Plan {
            marker: true,
            delegates_to_5163f0: false,
            clears_byte_853250: false,
            calls_515a70: false,
        };
    }
    if send_result_nonzero && !lobby_flag_is_one {
        Sub515b20Plan {
            marker: false,
            delegates_to_5163f0: true,
            clears_byte_853250: true,
            calls_515a70: false,
        }
    } else {
        Sub515b20Plan {
            marker: false,
            delegates_to_5163f0: false,
            clears_byte_853250: false,
            calls_515a70: true,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0051CCE0: pause / resume gating
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub51cce0Plan {
    pub return_value: i32,
    pub pause_flags: Option<[i32; 5]>,
    pub set_853b38: Option<i32>,
    pub set_word_82650e: bool,
    pub command: Option<(i32, i32)>,
    pub clears_deadline: bool,
    pub sets_5bf26c: bool,
}

/// `sub_51CCE0` @ `0x0051CCE0`.
///
/// `dword_7C4BEC < 2 || dword_7C4BE4 > 1` passes through the input.  With
/// `dword_82651C == 2`, a pause request sets the five globals
/// `[5BF26C, 853B24, 853B1C, 853B20, 853B18] = [1, 0, 1, 0, 0]`, calls
/// `sub_52BAE0`, sets `853B38 = 2`, `word_82650E = 1` and commands 23.
/// Otherwise completion requires a pending request, a non-zero deadline and
/// `now >= deadline`; it then sets `5BF26C = 1`, commands `(30, 8)` and
/// clears the request/deadline, returning 1.
pub fn sub_51cce0_plan(
    gate_disabled: bool,
    pass_through_value: i32,
    selector_two: bool,
    pause_request: bool,
    pending: bool,
    now: i64,
    target: i64,
) -> Sub51cce0Plan {
    let empty = Sub51cce0Plan {
        return_value: 0,
        pause_flags: None,
        set_853b38: None,
        set_word_82650e: false,
        command: None,
        clears_deadline: false,
        sets_5bf26c: false,
    };
    if gate_disabled {
        return Sub51cce0Plan {
            return_value: pass_through_value,
            ..empty
        };
    }
    if selector_two {
        if !pause_request {
            return empty;
        }
        return Sub51cce0Plan {
            pause_flags: Some([1, 0, 1, 0, 0]),
            set_853b38: Some(2),
            set_word_82650e: true,
            command: Some((23, 0)),
            ..empty
        };
    }
    if pending && now >= target {
        return Sub51cce0Plan {
            return_value: 1,
            command: Some((30, 8)),
            clears_deadline: true,
            sets_5bf26c: true,
            ..empty
        };
    }
    empty
}

// ---------------------------------------------------------------------------
// 0x00550A80: display-mode update transition
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub550a80Outcome {
    pub return_value: i32,
    pub stored_id: u32,
    pub stored_aux: u32,
    pub flag_5c398c: u8,
    pub flag_5c4384: bool,
    pub flag_5c437c_minus_one: bool,
}

/// `sub_550A80` @ `0x00550A80`.
///
/// Re-requesting the active id returns 1 without changes, as does a zero
/// request (while clearing `dword_5C398C`).  A forced failure
/// (`15387565` = 0xEADB2D) or a minimised window fails the update: the id and
/// aux are zeroed, `dword_5C437C = -1`, `dword_5C4384 = 0`,
/// `dword_5C398C = 1` and 0 is returned.  Success stores the id and aux
/// `v10[9]`, clears byte +1092, sets `dword_5C4384 = 1` (only when zero),
/// calls `sub_56AA90` when requested, clears `dword_5C398C` and returns 1.
pub fn sub_550a80_transition(
    prev_id: u32,
    prev_aux: u32,
    requested_id: u32,
    new_aux: u32,
    update_result: u32,
    force_blocked: bool,
    window_minimized: bool,
) -> Sub550a80Outcome {
    if requested_id != 0 && requested_id == prev_id {
        return Sub550a80Outcome {
            return_value: 1,
            stored_id: prev_id,
            stored_aux: prev_aux,
            flag_5c398c: 0,
            flag_5c4384: false,
            flag_5c437c_minus_one: false,
        };
    }
    if requested_id == 0 {
        return Sub550a80Outcome {
            return_value: 1,
            stored_id: prev_id,
            stored_aux: prev_aux,
            flag_5c398c: 0,
            flag_5c4384: false,
            flag_5c437c_minus_one: false,
        };
    }
    let v7 = if force_blocked || window_minimized {
        15_387_565
    } else {
        update_result
    };
    if v7 == 0 {
        Sub550a80Outcome {
            return_value: 1,
            stored_id: requested_id,
            stored_aux: new_aux,
            flag_5c398c: 0,
            flag_5c4384: true,
            flag_5c437c_minus_one: false,
        }
    } else {
        Sub550a80Outcome {
            return_value: 0,
            stored_id: 0,
            stored_aux: 0,
            flag_5c398c: 1,
            flag_5c4384: false,
            flag_5c437c_minus_one: true,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0055F130: audio service loop exit and cleanup
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub55f130Exit {
    ThreadStop,
    CallbackStop,
    TimeNegative,
    FieldEmpty,
}

/// `sub_55F130` @ `0x0055F130`: loop condition checked in body order.
/// `None` means the loop continues (and sleeps `1000 / dword_5C397C` ms).
pub fn sub_55f130_loop_exit(
    stop_flag: bool,
    callback_stop: bool,
    time_negative: bool,
    field_empty: bool,
) -> Option<Sub55f130Exit> {
    if stop_flag {
        return Some(Sub55f130Exit::ThreadStop);
    }
    if callback_stop {
        return Some(Sub55f130Exit::CallbackStop);
    }
    if time_negative {
        return Some(Sub55f130Exit::TimeNegative);
    }
    if field_empty {
        return Some(Sub55f130Exit::FieldEmpty);
    }
    None
}

/// `sub_55F130` @ `0x0055F130`: cleanup runs when the service did not exit
/// normally (`dword_9EEB88 != 9`) or the stop flag is still set.
pub fn sub_55f130_cleanup(stop_flag: bool, status: i32) -> bool {
    stop_flag || status != 9
}

/// `sub_55F130` @ `0x0055F130`: final handle recording condition.
pub fn sub_55f130_records_field60(field56_nonzero: bool, status: i32, hook_present: bool) -> bool {
    field56_nonzero && status == 9 && hook_present
}

/// `sub_55F130` @ `0x0055F130`: initial state written before the thread is
/// created (`field60=-1`, `field56=0`, status=0, enabled=1).
pub const SUB_55F130_INITIAL: (i32, i32, i32, i32) = (-1, 0, 0, 1);

// ---------------------------------------------------------------------------
// 0x0052DD70: stream cancel walk selection
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52dd70Selection {
    pub status: u8,
    pub new_state: Option<u32>,
    pub walk_start: Option<u32>,
    pub walk_end: Option<u32>,
    pub cancel_now: bool,
}

/// `sub_52DD70` @ `0x0052DD70`.
///
/// Not found (or already state 4) returns status 1.  State 1 cancels the
/// record immediately.  Other states become 4; the walk starts at the head
/// value when the record is `v7[19]`, else at `v8[73]`, and ends at `v8[3]`
/// field +292 unless its +4 field equals 1, in which case `v7[17]` is used.
pub fn sub_52dd70_select(
    found: bool,
    state: u32,
    is_head: bool,
    head_value: u32,
    alternate: u32,
    default_end: u32,
    aux_ptr: u32,
    aux_mode: u32,
    aux_292: u32,
) -> Sub52dd70Selection {
    if !found || state == 4 {
        return Sub52dd70Selection {
            status: 1,
            new_state: None,
            walk_start: None,
            walk_end: None,
            cancel_now: false,
        };
    }
    if state == 1 {
        return Sub52dd70Selection {
            status: 0,
            new_state: None,
            walk_start: None,
            walk_end: None,
            cancel_now: true,
        };
    }
    let start = if is_head { head_value } else { alternate };
    let end = if aux_ptr != 0 && aux_mode != 1 {
        aux_292
    } else {
        default_end
    };
    Sub52dd70Selection {
        status: 0,
        new_state: Some(4),
        walk_start: Some(start),
        walk_end: Some(end),
        cancel_now: false,
    }
}

// ---------------------------------------------------------------------------
// 0x0056FD60: socket send loop plan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub56fd60Item {
    pub kind: u32,
    pub payload_len: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub56fd60Plan {
    pub flag_42_during_loop: u8,
    pub flag_42_after: u8,
    pub destination: &'static str,
    pub payload_offset: u32,
    pub address_len: u32,
    pub frame_44_released: bool,
    pub callback_called: bool,
}

/// `sub_56FD60` @ `0x0056FD60`.
///
/// The outer loop runs while byte +40 is non-zero and sets byte +42 around
/// it.  Each queued item uses `sub_56FB30` when its dword at +24 is non-zero,
/// else `sub_56FAD0`, then `sendto(sock, item+40, item[9], 0, &to, 16)` and
/// returns the item to its pool.  An empty queue with a `+36` callback calls
/// it; `sub_546A20` is the wait when `sub_56E170` reports empty.
pub fn sub_56fd60_plan(
    initial_enabled: bool,
    items: &[Sub56fd60Item],
    callback_present: bool,
) -> Sub56fd60Plan {
    let first = items.first().copied().unwrap_or(Sub56fd60Item {
        kind: 0,
        payload_len: 0,
    });
    Sub56fd60Plan {
        flag_42_during_loop: if initial_enabled { 1 } else { 0 },
        flag_42_after: 0,
        destination: if first.kind != 0 {
            "sub_56FB30"
        } else {
            "sub_56FAD0"
        },
        payload_offset: 40,
        address_len: 16,
        frame_44_released: true,
        callback_called: callback_present && items.is_empty() && initial_enabled,
    }
}

// ---------------------------------------------------------------------------
// 0x00508AD0: FCE asset load plan
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub508ad0Plan {
    pub filename: String,
    pub handle_offset_delta: i32,
    pub field_1998: u32,
    pub field_1998_byte_offset: usize,
    pub post_load_hook: bool,
}

/// `sub_508AD0` @ `0x00508AD0`: builds `"%s.fce"`, adds `a3` to the second
/// word returned by `sub_54C0B0`, copies the owner word at `*(ctx+2584)+7992`
/// into `v10[1998]` (byte offset 7992) and runs the optional `sub_4ECCF0`
/// pass when `dword_7C4CF4 != 0`.
pub fn sub_508ad0_plan(
    base: &str,
    handle_key2: i32,
    a3: i32,
    owner_field_1998: u32,
    dword_7c4cf4_nonzero: bool,
) -> Sub508ad0Plan {
    Sub508ad0Plan {
        filename: format!("{base}.fce"),
        handle_offset_delta: handle_key2.wrapping_add(a3),
        field_1998: owner_field_1998,
        field_1998_byte_offset: 1998 * 4,
        post_load_hook: dword_7c4cf4_nonzero,
    }
}

// ---------------------------------------------------------------------------
// 0x005591D0: car descriptor initialisation gate
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5591d0Plan {
    pub stage: u8,
    pub returned: u32,
    pub flag_41_set: bool,
    pub flag_7_cleared: bool,
    pub stored_field4: u32,
}

/// `sub_5591D0` @ `0x005591D0`: string copies and field offsets.
pub const SUB_5591D0_LAYOUT: [(u32, u32); 3] = [(148, 16), (76, 51), (128, 19)];

/// `sub_5591D0` @ `0x005591D0`.
///
/// `sub_559170(a3, a1[3] + 4)` must succeed, then the vtable call at +20
/// yields `dword_5C58F0` (and the return value), the call at +28 yields
/// `a1[4]`, and only when both are non-zero is the +68 callback run,
/// `a1[41] = 1`, `a1[7] = 0`, 16 bytes at +148 copied, and the two names
/// copied with limits 51 and 19.
pub fn sub_5591d0_init(precheck_ok: bool, cb20_result: u32, cb28_result: u32) -> Sub5591d0Plan {
    if !precheck_ok {
        return Sub5591d0Plan {
            stage: 0,
            returned: 0,
            flag_41_set: false,
            flag_7_cleared: false,
            stored_field4: 0,
        };
    }
    if cb20_result == 0 {
        return Sub5591d0Plan {
            stage: 1,
            returned: 0,
            flag_41_set: false,
            flag_7_cleared: false,
            stored_field4: 0,
        };
    }
    if cb28_result == 0 {
        return Sub5591d0Plan {
            stage: 2,
            returned: 0,
            flag_41_set: false,
            flag_7_cleared: false,
            stored_field4: 0,
        };
    }
    Sub5591d0Plan {
        stage: 3,
        returned: cb20_result,
        flag_41_set: true,
        flag_7_cleared: true,
        stored_field4: cb28_result,
    }
}

// ---------------------------------------------------------------------------
// 0x00571810: car network state commit
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub571810Plan {
    pub returned: i32,
    pub cleared_43: bool,
    pub copied_fields: Option<[u32; 5]>,
    pub copied_92: bool,
    pub name_copied: bool,
    pub cleared_byte_60: bool,
    pub second_call_len: u32,
    pub state_arg: u32,
}

/// `sub_571810` @ `0x00571810`.
///
/// With `a1[43] != 0` a failed `sub_5572A0(a1, 0)` returns 1; success calls
/// `sub_5571D0` and clears `a1[43]`.  The five dwords of `a2` land at
/// `a1[9..13]`, 92 bytes are copied from `a1[14]`, and a name copies 16
/// bytes (or clears the byte at `*(a1[7] + 60)`).  `sub_5708F0` is called
/// with block length 136 and `2*dword_5C397C`; its table word 1 is returned.
pub fn sub_571810_commit(
    had_pending: bool,
    precheck_result: i32,
    vector: [u32; 5],
    name_present: bool,
    cycle_arg: u32,
    table_result: i32,
) -> Sub571810Plan {
    if had_pending && precheck_result != 0 {
        return Sub571810Plan {
            returned: 1,
            cleared_43: false,
            copied_fields: None,
            copied_92: false,
            name_copied: false,
            cleared_byte_60: false,
            second_call_len: 0,
            state_arg: 0,
        };
    }
    Sub571810Plan {
        returned: table_result,
        cleared_43: had_pending,
        copied_fields: Some(vector),
        copied_92: true,
        name_copied: name_present,
        cleared_byte_60: !name_present,
        second_call_len: 136,
        state_arg: cycle_arg,
    }
}

// ---------------------------------------------------------------------------
// 0x00512E40: car slot cleanup loop plan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub512e40Plan {
    pub loop_count: u32,
    pub init_selector: u32,
    pub freed_offsets: [u32; 2],
    pub conditional_unlock: bool,
    pub unlock_scale: f32,
}

/// `sub_512E40` @ `0x00512E40`: `sub_54D970(v0, 167596)` precedes a loop over
/// `dword_7C4D44` slots; every slot frees `slot+2676` and `slot+1368`; when
/// the per-slot temp handle is non-zero an extra temporary is released,
/// `sub_4ED8A0(*(slot+2584), temp, 1.0)` runs and `sub_545B30` clears it.
pub fn sub_512e40_plan(slot_count: u32, conditional_unlock: bool) -> Sub512e40Plan {
    Sub512e40Plan {
        loop_count: slot_count,
        init_selector: 167_596,
        freed_offsets: [2676, 1368],
        conditional_unlock,
        unlock_scale: 1.0,
    }
}

// ---------------------------------------------------------------------------
// 0x00571D80: pending-state copy and bitmask scan
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub571d80Scan {
    pub selected: Vec<u32>,
    pub aborted: bool,
}

/// `sub_571D80` @ `0x00571D80`: copy the next five dwords only when `a2` is
/// present and `a1[43] == 0`; returns 0 in the other two cases.
pub fn sub_571d80_copy(
    a2_present: bool,
    field43_nonzero: bool,
    current: [u32; 5],
    next: [u32; 5],
) -> Option<[u32; 5]> {
    if a2_present && !field43_nonzero {
        Some(next)
    } else {
        let _ = current;
        None
    }
}

/// `sub_571D80` @ `0x00571D80`: the mask loop stops when
/// `index >= slot_count - 1` (the decompiled `count - 1 <= index` break) and
/// invokes the callback with `1` first, then `0` for each set bit at
/// `slot_base + 136 + 100*index`.  A zero callback result aborts the scan.
pub fn sub_571d80_scan(mask: u32, slot_count: u32, callback_results: &[bool]) -> Sub571d80Scan {
    let mut selected = Vec::new();
    let mut aborted = false;
    if slot_count > 1 {
        let limit = slot_count - 1;
        let mut index = 0u32;
        let mut callback_index = 0usize;
        while index < limit {
            if mask & (1u32 << index) != 0 {
                let ok = callback_results
                    .get(callback_index)
                    .copied()
                    .unwrap_or(true);
                if !ok {
                    aborted = true;
                    break;
                }
                selected.push(index);
                callback_index += 1;
            }
            index += 1;
        }
    }
    Sub571d80Scan { selected, aborted }
}

// ---------------------------------------------------------------------------
// 0x005611B0: percent-directive scanner
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5611b0Scan {
    pub literals: u32,
    pub directives: u32,
    pub percent_n: u32,
    pub ended_on_nul: bool,
}

/// `sub_5611B0` @ `0x005611B0`: literal bytes increment `v5`; after `%` the
/// next byte is fetched by `sub_561558`; a zero ends the scan with status 0,
/// `%n` takes the pointer form (`*a4 += 4; **ptr = 0`), all other directives
/// run `sub_5619B4` and advance by its returned byte count.  Width, padding
/// and argument consumption are left to that helper, so only the scanner
/// skeleton is modelled here.
pub fn sub_5611b0_scan(format: &[u8]) -> Sub5611b0Scan {
    let mut scan = Sub5611b0Scan {
        literals: 0,
        directives: 0,
        percent_n: 0,
        ended_on_nul: false,
    };
    let mut i = 0usize;
    loop {
        let Some(&byte) = format.get(i) else {
            return scan;
        };
        if byte == 0 {
            scan.ended_on_nul = true;
            return scan;
        }
        if byte == b'%' {
            i += 1;
            let directive = format.get(i).copied().unwrap_or(0);
            if directive == 0 {
                return scan;
            }
            i += 1;
            if directive == b'%' {
                continue;
            }
            scan.directives += 1;
            if directive == b'n' {
                scan.percent_n += 1;
            }
        } else {
            scan.literals += 1;
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0056A08C: character-class membership predicate
// ---------------------------------------------------------------------------

/// `sub_56A08C` @ `0x0056A08C`: leading `^` is a negation marker; a set bit
/// yields `v23 = false`, and the loop breaks on `v23 == v21`, i.e. when
/// `present != negated`.  `bits` is the eight-byte table at `byte_5C6CEC`.
pub fn sub_56a08c_matches(mask: &[u8; 32], bit: u8, bits: &[u8; 8], negated: bool) -> bool {
    let present = mask[(bit >> 3) as usize] & bits[(bit & 7) as usize] != 0;
    present != negated
}

// ---------------------------------------------------------------------------
// 0x00569E90: string extraction sizing / argument advance
// ---------------------------------------------------------------------------

/// `sub_569E90` @ `0x00569E90`: output element width is 2 when flag 0x20 is
/// set, else 1; an output argument advances 8 bytes for flags 1|4, 4 bytes
/// for flag 1, and not at all when flag 1 is clear.
pub fn sub_569e90_char_width(flags: u8) -> usize {
    if flags & 0x20 != 0 {
        2
    } else {
        1
    }
}

pub fn sub_569e90_arg_advance(flags: u8) -> usize {
    if flags & 1 == 0 {
        0
    } else if flags & 4 != 0 {
        8
    } else {
        4
    }
}

/// `sub_569E90` @ `0x00569E90`: write a zero terminator only for the output
/// flag (bit 0) and a positive extracted count; the width picks 0u8/0u16.
pub fn sub_569e90_terminator(flags: u8, extracted: i32, width: usize) -> Option<u16> {
    if flags & 1 != 0 && extracted > 0 {
        Some(if width == 1 { 0x00 } else { 0x0000 })
    } else {
        None
    }
}

/// `sub_569E90` @ `0x00569E90`: `flags & 2` resets the count instead of
/// decrementing `field12`, and reaching a zero prior count skips the loop.
pub fn sub_569e90_remaining(flags: u8, remaining: i32) -> Option<i32> {
    if flags & 2 != 0 {
        Some(0)
    } else if remaining != 0 {
        Some(remaining.wrapping_sub(1))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x00576F60: framed-record scan and skip
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub576f60Scan {
    pub returned: u32,
    pub accepted: bool,
    pub marker: bool,
    pub got_record: bool,
}

/// `sub_576F60` @ `0x00576F60`.
///
/// With scanning enabled (`*(*(a1+4)+31) == 0`), the prefix ends at the first
/// 0xFE; without a marker the whole length is returned.  A marker needs
/// six header bytes.  A size byte larger than `field12` skips 1 (0xFE) or 2
/// bytes; a record that does not fit is left for the next call; a validator
/// failure rewinds the index to 3; a valid record of `size+6` bytes is
/// accepted and `v19` becomes its length, so `field36` is incremented only
/// when `v5 > v19`.
pub fn sub_576f60_scan(
    bytes: &[u8],
    scan_enabled: bool,
    max_size: u32,
    validator_ok: bool,
) -> Sub576f60Scan {
    let len = bytes.len() as u32;
    let mut v5 = 0u32;
    if scan_enabled {
        while (v5 as usize) < bytes.len() && bytes[v5 as usize] != 0xFE {
            v5 += 1;
        }
    }
    if !scan_enabled || v5 as usize >= bytes.len() || bytes[v5 as usize] != 0xFE {
        return Sub576f60Scan {
            returned: if scan_enabled { v5 } else { len },
            accepted: false,
            marker: false,
            got_record: false,
        };
    }
    let mut returned = v5;
    let mut accepted = false;
    let mut got_record = false;
    if v5 + 6 <= len {
        let size = bytes[(v5 + 1) as usize] as u32;
        if size > max_size {
            v5 += if size == 0xFE { 1 } else { 2 };
            returned = v5;
        } else if size + v5 + 6 <= len {
            let total = size + 6;
            if validator_ok {
                v5 = total;
                returned = total;
                accepted = true;
                got_record = true;
            } else {
                v5 = 3;
                returned = 3;
            }
        }
    }
    let _ = got_record;
    Sub576f60Scan {
        returned,
        accepted,
        marker: true,
        got_record: accepted && v5 > 0,
    }
}

// ---------------------------------------------------------------------------
// 0x0051A9D0: text box layout word map and fallback
// ---------------------------------------------------------------------------

/// `sub_51A9D0` @ `0x0051A9D0`: word copies `(dst, src)` in order, then the
/// six default string pointers at +100..+120 when zero, and the two fallback
/// words `if dst[88] == 0 { dst[88] = dst[152] }` and
/// `if dst[90] == 0 { dst[90] = dst[162] + dst[154] + 180 }`.
pub const SUB_51A9D0_COPY_MAP: [(usize, usize); 4] = [(150, 12), (148, 14), (152, 88), (154, 90)];

/// `sub_51A9D0` @ `0x0051A9D0`: which of the six pointer slots need the
/// default string (`aUda3_1`..`aDda5_0`).
pub fn sub_51a9d0_defaults(fields_zero: [bool; 6]) -> [bool; 6] {
    fields_zero
}

/// `sub_51A9D0` @ `0x0051A9D0`: fallback y coordinate.
pub fn sub_51a9d0_fallback_y(dst162: u16, dst154: u16) -> u16 {
    dst162.wrapping_add(dst154).wrapping_add(180)
}

/// `sub_51A9D0` @ `0x0051A9D0`: `sub_5346E0` results are stored into i16
/// fields and clamped to zero when the signed value is not positive.
pub fn sub_51a9d0_clamp_word(value: i16) -> i16 {
    if value <= 0 {
        0
    } else {
        value
    }
}

// ---------------------------------------------------------------------------
// 0x0054B760: physics render-slot frame/time update helpers
// ---------------------------------------------------------------------------

/// `sub_54B760` @ `0x0054B760`: 32 slots advance by 25 dwords (100 bytes)
/// each, and `BYTE1(dword_9EF372)` counts active nesting on entry/exit.
pub const SUB_54B760_SLOT_COUNT: usize = 32;
pub const SUB_54B760_SLOT_BYTES: usize = 25 * 4;

/// `sub_54B760` @ `0x0054B760`: frame index increment with wrap at `count`.
pub fn sub_54b760_next_frame(index: u8, count: u8) -> u8 {
    let next = index.wrapping_add(1);
    if next >= count {
        0
    } else {
        next
    }
}

/// `sub_54B760` @ `0x0054B760`: position/velocity clamp for a non-zero
/// velocity (`v5[7] += v5[5]`; on crossing `v5[6]` both are pinned).
pub fn sub_54b760_clamp_position(pos: i32, vel: i32, limit: i32) -> (i32, i32) {
    if vel == 0 {
        return (pos, 0);
    }
    let next = pos.wrapping_add(vel);
    if vel < 0 {
        if next <= limit {
            (limit, 0)
        } else {
            (next, vel)
        }
    } else if next >= limit {
        (limit, 0)
    } else {
        (next, vel)
    }
}

/// `sub_54B760` @ `0x0054B760`: keyed slope
/// `((next << 16) - accum) / duration`; a negative key count becomes
/// `0x7FFFFFFF`; zero is reported as `None` rather than dividing by zero.
pub fn sub_54b760_slope(key_duration: i32, next_accum: i32, accum: i32) -> Option<i32> {
    let duration = if key_duration < 0 {
        i32::MAX
    } else {
        key_duration
    };
    if duration == 0 {
        None
    } else {
        Some(next_accum.wrapping_shl(16).wrapping_sub(accum) / duration)
    }
}

// ---------------------------------------------------------------------------
// 0x0052A9D0: audio stream tick accumulation
// ---------------------------------------------------------------------------

/// `sub_52A9D0` @ `0x0052A9D0`: magic values at the two stream heads.
pub const SUB_52A9D0_MAGIC_A: u32 = 1_698_971_981;
pub const SUB_52A9D0_MAGIC_B: u32 = 1_799_635_277;

/// `sub_52A9D0` @ `0x0052A9D0`: 10 stream slots with a 58-dword stride.
pub fn sub_52a9d0_layout() -> (u32, u32) {
    (10, 58 * 4)
}

/// `sub_52A9D0` @ `0x0052A9D0`: `v7 += v49; v6 += v7 >> 16` with the updated
/// fractional word (arithmetic shift).
pub fn sub_52a9d0_advance(position: i32, fraction: i32, rate: i32) -> (i32, i32) {
    let fraction = fraction.wrapping_add(rate);
    (position.wrapping_add(fraction >> 16), fraction)
}

/// `sub_52A9D0` @ `0x0052A9D0`: the catch-up loop condition
/// `v1[6] - v5 < 67` while the stream head is still the second magic value.
pub fn sub_52a9d0_under_threshold(position: i32, current: i32) -> bool {
    position.wrapping_sub(current) < 67
}

// ---------------------------------------------------------------------------
// 0x005699B0: printf format-letter handler table
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub5699b0Handler {
    NumberSigned,
    NumberUnsigned,
    NumberOne,
    StringExtract,
    BoundedCopy,
    ExtAt,
    Nop,
}

/// `sub_5699B0` @ `0x005699B0`: maps the letter after `%` to the switch arm.
/// The second component is the `flags |= 0x20` side effect for `S`/`C`.
/// `%` is handled by the literal-percent comparison before the switch and
/// unknown letters are ignored.
pub fn sub_5699b0_letter(letter: u8) -> (Option<Sub5699b0Handler>, bool) {
    match letter {
        b'd' | b'i' | b'o' | b'p' | b'x' | b'X' => (Some(Sub5699b0Handler::NumberSigned), false),
        b'u' => (Some(Sub5699b0Handler::NumberUnsigned), false),
        b'e' | b'f' | b'g' | b'G' | b'E' => (Some(Sub5699b0Handler::NumberOne), false),
        b's' => (Some(Sub5699b0Handler::StringExtract), false),
        b'S' => (Some(Sub5699b0Handler::StringExtract), true),
        b'c' => (Some(Sub5699b0Handler::BoundedCopy), false),
        b'C' => (Some(Sub5699b0Handler::BoundedCopy), true),
        b'[' => (Some(Sub5699b0Handler::ExtAt), false),
        b'n' => (Some(Sub5699b0Handler::Nop), false),
        _ => (None, false),
    }
}

// ---------------------------------------------------------------------------
// 0x005041C0: renderer profile selection
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5041c0Plan {
    pub selector: u32,
    pub calls: Vec<(u32, u32)>,
    pub flags: [u8; 4],
    pub ofba4: Option<u32>,
    pub default_error_code: Option<u32>,
}

/// `sub_5041C0` @ `0x005041C0`.
///
/// Selector 0 configures the default profile with calls `(10,2),(3,0),
/// (4,0),(6,0),(2,0)` and all four flags zero.  Selector 1/2 uses
/// `(10,2),(4,1),(2,0),(21,4)`, flags `[1,1,1,1]` and `5BEFA4=0x800000`.
/// Selector 3 uses `(10,2),(104,0),(4,1),(6,1),(2,0),(21,4)`; flags
/// `8287CC`/`8287C8` are 1, `8287D0`/`8287D8` are the result of call 21;
/// `5BEFA4` is `0x800000` when `(v13+116)&0xF == 1`, otherwise `(v13+112)/2`.
/// Unknown selectors call `sub_504530(a3, 5)`.
pub fn sub_5041c0_plan(
    selector: u32,
    twenty_one_ok: bool,
    v13_mode_low: bool,
    v13_half: u32,
) -> Sub5041c0Plan {
    match selector {
        0 => Sub5041c0Plan {
            selector,
            calls: vec![(10, 2), (3, 0), (4, 0), (6, 0), (2, 0)],
            flags: [0, 0, 0, 0],
            ofba4: None,
            default_error_code: None,
        },
        1 | 2 => Sub5041c0Plan {
            selector,
            calls: vec![(10, 2), (4, 1), (2, 0), (21, 4)],
            flags: [1, 1, 1, 1],
            ofba4: Some(0x0080_0000),
            default_error_code: None,
        },
        3 => {
            let ok = u8::from(twenty_one_ok);
            Sub5041c0Plan {
                selector,
                calls: vec![(10, 2), (104, 0), (4, 1), (6, 1), (2, 0), (21, 4)],
                flags: [1, 1, ok, ok],
                ofba4: Some(if v13_mode_low {
                    0x0080_0000
                } else {
                    v13_half / 2
                }),
                default_error_code: None,
            }
        }
        _ => Sub5041c0Plan {
            selector,
            calls: Vec::new(),
            flags: [0, 0, 0, 0],
            ofba4: None,
            default_error_code: Some(5),
        },
    }
}

// ---------------------------------------------------------------------------
// 0x00505090: startup environment / init sequence gate
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub505090Plan {
    pub env_setup_round: bool,
    pub returns: u8,
    pub steps: Vec<&'static str>,
    pub restores_5c3998: bool,
}

const SUB_505090_STEPS: [&str; 12] = [
    "55C790",
    "548A20",
    "549400",
    "5C3998=16",
    "55C940",
    "4BFCA0",
    "5C3998_restore",
    "5520C0",
    "55CDE0",
    "552000",
    "55D730",
    "55E3A0",
];

/// `sub_505090` @ `0x00505090`.
///
/// `dword_5C3908 == 0` runs the environment setup round; if it is still zero
/// the function returns 0.  Otherwise the init sequence runs with
/// `dword_5C3998` temporarily set to 16 and restored, `sub_55CA00` runs only
/// when `dword_5C390C == 0` (not modelled), and the function returns 1.
pub fn sub_505090_plan(already_configured: bool, env_setup_succeeds: bool) -> Sub505090Plan {
    let configured = already_configured || env_setup_succeeds;
    if !configured {
        return Sub505090Plan {
            env_setup_round: !already_configured,
            returns: 0,
            steps: Vec::new(),
            restores_5c3998: false,
        };
    }
    Sub505090Plan {
        env_setup_round: !already_configured,
        returns: 1,
        steps: SUB_505090_STEPS.to_vec(),
        restores_5c3998: true,
    }
}

// ---------------------------------------------------------------------------
// 0x00513C90: connection result marker
// ---------------------------------------------------------------------------

/// `sub_513C90` @ `0x00513C90`: returns 5 and writes 1 through `a2` only when
/// the wait path completes and `sub_514180()` is non-zero; all abort paths
/// return 0 without the marker.
pub fn sub_513c90_outcome(connected: bool, extra_check_ok: bool) -> (i32, bool) {
    if connected && extra_check_ok {
        (5, true)
    } else {
        (0, false)
    }
}

// ---------------------------------------------------------------------------
// 0x0055F840: row-cursor forward/reset/backward arithmetic
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55f840Cursor {
    pub cc: i32,
    pub p9c: i32,
    pub pd0: i32,
    pub pe4: i32,
    pub v1: i32,
    pub stride: i32,
    pub origin: i32,
    pub orig_cc: i32,
    pub orig_9c: i32,
    pub orig_d0: i32,
}

impl Sub55f840Cursor {
    /// `sub_55F840` @ `0x0055F840` entry state before the forward scan.
    pub fn new(
        orig_cc: i32,
        orig_9c: i32,
        orig_d0: i32,
        line_height: i32,
        stride: i32,
        origin: i32,
    ) -> Self {
        Self {
            cc: orig_cc,
            p9c: orig_9c,
            pd0: orig_d0,
            pe4: origin,
            v1: line_height.wrapping_mul(2),
            stride,
            origin,
            orig_cc,
            orig_9c,
            orig_d0,
        }
    }

    /// Forward scan body: `9C += 4*E0; D0 += E0; CC += E4; E4 += 2*height`.
    pub fn forward_step(&mut self) {
        self.p9c = self.p9c.wrapping_add(4i32.wrapping_mul(self.stride));
        self.pd0 = self.pd0.wrapping_add(self.stride);
        self.cc = self.cc.wrapping_add(self.pe4);
        self.pe4 = self.pe4.wrapping_add(self.v1);
    }

    /// Post-scan reset: `CC = origCC - (origin - v1)`, `9C = orig9C - 4*E0`,
    /// `E4 = origin - v1`, `D0 = origD0 - E0`.
    pub fn reset(&mut self) {
        self.cc = self.orig_cc.wrapping_sub(self.origin.wrapping_sub(self.v1));
        self.p9c = self.orig_9c.wrapping_sub(4i32.wrapping_mul(self.stride));
        self.pe4 = self.origin.wrapping_sub(self.v1);
        self.pd0 = self.orig_d0.wrapping_sub(self.stride);
    }

    /// Backward scan body: `9C -= 4*E0; D0 -= E0; E4 -= v1; CC -= E4`.
    pub fn backward_step(&mut self) {
        self.p9c = self.p9c.wrapping_sub(4i32.wrapping_mul(self.stride));
        self.pd0 = self.pd0.wrapping_sub(self.stride);
        self.pe4 = self.pe4.wrapping_sub(self.v1);
        self.cc = self.cc.wrapping_sub(self.pe4);
    }
}

// ---------------------------------------------------------------------------
// 0x0055F9E0: second row-cursor arithmetic (cached candidate pair)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55f9e0Cursor {
    pub c0: i32,
    pub d4: i32,
    pub d8: i32,
    pub fc: i32,
    pub f8: i32,
    pub ed00: i32,
    pub ed04: i32,
    pub stride: i32,
    pub v1: i32,
    pub f4: i32,
    pub cc: i32,
    pub p9c: i32,
    pub d0: i32,
}

impl Sub55f9e0Cursor {
    /// `sub_55F9E0` @ `0x0055F9E0` initial cache from the current globals.
    pub fn new(
        orig_cc: i32,
        orig_9c: i32,
        orig_d0: i32,
        line_height: i32,
        stride: i32,
        origin: i32,
    ) -> Self {
        Self {
            c0: orig_9c,
            d4: orig_d0,
            d8: orig_cc,
            fc: orig_cc,
            f8: origin,
            ed00: orig_9c,
            ed04: orig_d0,
            stride,
            v1: line_height.wrapping_mul(2),
            f4: origin,
            cc: orig_cc,
            p9c: orig_9c,
            d0: orig_d0,
        }
    }

    /// Forward body with `v4 = f8`: both read pointers step by
    /// `4*stride`/`stride`, both cached positions by `v4`, and `f8 += v1`.
    pub fn forward_step(&mut self) {
        let v4 = self.f8;
        self.c0 = self.c0.wrapping_add(4i32.wrapping_mul(self.stride));
        self.ed00 = self.ed00.wrapping_add(4i32.wrapping_mul(self.stride));
        self.d4 = self.d4.wrapping_add(self.stride);
        self.ed04 = self.ed04.wrapping_add(self.stride);
        self.d8 = self.d8.wrapping_add(v4);
        self.fc = self.fc.wrapping_add(v4);
        self.f8 = self.v1.wrapping_add(v4);
    }

    /// Post-scan reset relative to the current values.
    pub fn reset(&mut self) {
        let base8 = self.cc.wrapping_sub(self.f4.wrapping_sub(self.v1));
        self.d8 = base8;
        self.fc = base8;
        let basec = self.p9c.wrapping_sub(4i32.wrapping_mul(self.stride));
        self.c0 = basec;
        self.ed00 = basec;
        self.f8 = self.f4.wrapping_sub(self.v1);
        let based = self.d0.wrapping_sub(self.stride);
        self.d4 = based;
        self.ed04 = based;
    }

    /// Backward body subtracting the already-updated `f8`.
    pub fn backward_step(&mut self) {
        self.c0 = self.c0.wrapping_sub(4i32.wrapping_mul(self.stride));
        self.ed00 = self.ed00.wrapping_sub(4i32.wrapping_mul(self.stride));
        self.ed04 = self.ed04.wrapping_sub(self.stride);
        self.d4 = self.d4.wrapping_sub(self.stride);
        self.f8 = self.f8.wrapping_sub(self.v1);
        self.d8 = self.d8.wrapping_sub(self.f8);
        self.fc = self.fc.wrapping_sub(self.f8);
    }
}

// ---------------------------------------------------------------------------
// 0x005657C8: 32-slot device dispatch scanning arithmetic
// ---------------------------------------------------------------------------

/// `sub_5657C8` @ `0x005657C8`: the scan walks at most 32 slots, each
/// 889 function pointers (3556 bytes) wide, and skips slots whose first byte
/// is zero.
pub const SUB_5657C8_SLOT_COUNT: usize = 32;
pub const SUB_5657C8_SLOT_BYTES: usize = 889 * 4;

/// `sub_5657C8` @ `0x005657C8`: per-slot byte offsets for
/// `v3+857` (+3428), `v3[874]` (+3496), `v3[877]` (+3508), `v3[878]` (+3512)
/// and `v3[880]` (+3520).
pub const SUB_5657C8_SLOT_FIELDS: [usize; 5] = [3428, 3496, 3508, 3512, 3520];

/// `sub_5657C8` @ `0x005657C8`: `v7 = a2 - matched` and dispatch only when
/// non-zero; the final return is `2 * total`.
pub fn sub_5657c8_delta(requested: i32, matched: i32) -> i32 {
    requested.wrapping_sub(matched)
}

pub fn sub_5657c8_return(total: i32) -> i32 {
    total.wrapping_mul(2)
}

/// `sub_5657C8` @ `0x005657C8`: `dword_9F55A0 + 4 * (v11 << shift)`.
pub fn sub_5657c8_target_addr(base: u32, v11: u32, shift: u8) -> u32 {
    base.wrapping_add(4u32.wrapping_mul(v11.wrapping_shl(u32::from(shift))))
}

// ---------------------------------------------------------------------------
// 0x0056C230: token class pair decision table
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub56c230Handler {
    Sub56b760,
    Sub56b860,
    Sub56b8c0,
    Sub56b700,
    Sub56b800,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub56c230Decision {
    pub allowed: bool,
    pub table_is_d8c: bool,
    pub handler: Option<Sub56c230Handler>,
}

/// `sub_56C230` @ `0x0056C230`.
///
/// The early-out is `!(orig_class <= 8 && selected_class > 8)` where the two
/// class bytes come from `byte_5C6CFC[byte & 0x7F]`.  The selected table is
/// `off_5C6D8C` when `a3 != 0`, else `off_5C6E8C`.  Byte 109 (`'m'`) first;
/// otherwise class 15/16 pick all four direction callbacks (the a3 flag
/// chooses 56B700/56B800 versus 56B760/56B860).
pub fn sub_56c230_decide(
    orig_class: u8,
    selected_class: u8,
    a3_nonzero: bool,
    second_byte_is_m: bool,
) -> Sub56c230Decision {
    let allowed = orig_class <= 8 && selected_class > 8;
    if !allowed {
        return Sub56c230Decision {
            allowed: false,
            table_is_d8c: a3_nonzero,
            handler: None,
        };
    }
    let handler = if second_byte_is_m {
        Some(Sub56c230Handler::Sub56b8c0)
    } else if a3_nonzero {
        match selected_class {
            15 => Some(Sub56c230Handler::Sub56b700),
            16 => Some(Sub56c230Handler::Sub56b800),
            _ => None,
        }
    } else {
        match selected_class {
            15 => Some(Sub56c230Handler::Sub56b760),
            16 => Some(Sub56c230Handler::Sub56b860),
            _ => None,
        }
    };
    Sub56c230Decision {
        allowed: true,
        table_is_d8c: a3_nonzero,
        handler,
    }
}

// ---------------------------------------------------------------------------
// 0x00571730: wait-object loop / exit plan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub571730Loop {
    Reenter,
    Continue,
    Break,
}

/// `sub_571730` @ `0x00571730`: `v8` copies 20 dwords from `dword_570554[3]`,
/// sets `v8[0]=0, v8[3]=a3, v8[4]=a1, v8[5]=a2`, stores it at `a1[8]`,
/// calls `sub_5706F0(a1+148, v9)` and `sub_570750(a4)`, then loops around
/// the virtual +48 call and the wait predicate.
pub const SUB_571730_COPY_DWORDS: usize = 20;

/// `sub_571730` @ `0x00571730`: one iteration after the wait step.
/// Breaking occurs on a negative wait with a true wait predicate, a non-zero
/// `sub_570760`, or a null `v8[5]`; only otherwise does `v5 == 0` re-enter at
/// the +48 virtual call (`LABEL_2`).
pub fn sub_571730_loop_action(
    wait_predicate_true: bool,
    wait_negative: bool,
    message_nonzero: bool,
    field5_null: bool,
    v5_zero: bool,
) -> Sub571730Loop {
    if (wait_predicate_true && wait_negative) || message_nonzero || field5_null {
        return Sub571730Loop::Break;
    }
    if v5_zero {
        Sub571730Loop::Reenter
    } else {
        Sub571730Loop::Continue
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub571730Exit {
    pub calls_vtable_52: bool,
    pub clears_ctx8: bool,
    pub returns_zero: bool,
}

/// `sub_571730` @ `0x00571730`: after the loop, a non-zero `v5` calls the
/// virtual +52 and returns its value; otherwise 0 is returned.  `a1[8]` is
/// cleared in both cases.
pub fn sub_571730_exit(v5_nonzero: bool) -> Sub571730Exit {
    Sub571730Exit {
        calls_vtable_52: v5_nonzero,
        clears_ctx8: true,
        returns_zero: !v5_nonzero,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_predicate_matches_decompiled_branches() {
        assert!(sub_517890_escape_or_handled(false, 27, false));
        assert!(!sub_517890_escape_or_handled(false, 13, true));
        assert!(!sub_517890_escape_or_handled(true, 27, false));
        assert!(sub_517890_escape_or_handled(true, 13, true));
        assert!(!sub_517890_escape_or_handled(true, 0, true));
    }

    #[test]
    fn init_outcome_records_cleanup_paths() {
        let a = sub_516810_outcome(false, false);
        assert_eq!(
            (a.status, a.clears_minus_two, a.releases_filter),
            (0, true, false)
        );
        let b = sub_516810_outcome(true, false);
        assert_eq!(
            (b.status, b.clears_minus_two, b.releases_filter),
            (0, false, true)
        );
        let c = sub_516810_outcome(true, true);
        assert_eq!(
            (c.status, c.clears_minus_two, c.releases_filter),
            (1, false, false)
        );
    }

    #[test]
    fn lan_start_result_table() {
        assert_eq!(sub_517240_start(true, 0, false), (1, true));
        assert_eq!(sub_517240_start(false, 0, true), (0, false));
        assert_eq!(sub_517240_start(false, 5, true), (1, true));
        assert_eq!(sub_517240_start(false, 5, false), (0, false));
    }

    #[test]
    fn lobby_wait_outcome_table() {
        assert_eq!(
            sub_514ff0_plan(true, true, true, true),
            (Sub514ff0Outcome::Escape, false, false)
        );
        assert_eq!(
            sub_514ff0_plan(true, true, false, true),
            (Sub514ff0Outcome::EnterLobby, true, true)
        );
        assert_eq!(
            sub_514ff0_plan(false, true, false, true),
            (Sub514ff0Outcome::EnterLobby, true, true)
        );
        assert_eq!(
            sub_514ff0_plan(true, false, false, false),
            (Sub514ff0Outcome::Escape, false, false)
        );
    }

    #[test]
    fn stream_release_plans() {
        let node = Sub554320Node {
            kind: 1,
            field28: 0x100,
            field24: 0x200,
        };
        let a = sub_554320_release(Some(node), None, 0x300);
        assert_eq!(a.released_field28, Some(0x100));
        assert!(a.cleared_field28);
        assert_eq!(a.released_field24, None);
        assert!(!a.retried_after_empty);
        let other = Sub554320Node {
            kind: 3,
            field28: 0x100,
            field24: 0x200,
        };
        let b = sub_554320_release(Some(other), None, 0x300);
        assert_eq!(b.released_field28, None);
        let c = sub_554320_release(None, Some(node), 0x200);
        assert_eq!(c.released_field24, None);
        assert!(c.cleared_field24);
        assert!(c.retried_after_empty);
        let d = sub_554320_release(None, Some(node), 0x300);
        assert_eq!(d.released_field24, Some(0x200));
        let e = sub_554320_release(None, None, 0x300);
        assert_eq!(e.released_field24, None);
        assert!(e.retried_after_empty);
    }

    #[test]
    fn frame_rate_budget_truncates() {
        assert_eq!(sub_5448e0_scale(100, 0), 100);
        assert_eq!(sub_5448e0_scale(1001, 1), 500);
        assert_eq!(sub_5448e0_scale(1001, 2), 250);
        assert_eq!(sub_5448e0_budget(1001, 0, 50), 500);
        assert_eq!(sub_5448e0_budget(1001, 1, 50), 250);
        assert_eq!(sub_5448e0_budget(1001, 2, 50), 125);
        assert_eq!(sub_5448e0_budget(3, 0, 50), 1);
    }

    #[test]
    fn slot_labels_and_addresses() {
        let a = sub_528a20_slot(12, true, true, true, true, false);
        assert_eq!(a.first, Some(Sub528a20Label::SpecialChbn));
        assert_eq!(a.second, Some(Sub528a20Label::Score { index: 12 }));
        assert_eq!(a.first_entry_addr, 0x0087_F67C);
        assert_eq!(a.second_entry_addr, 0x0087_F73C);
        let b = sub_528a20_slot(3, true, false, true, true, false);
        assert_eq!(
            b.first,
            Some(Sub528a20Label::Spawn {
                prefix: "SP",
                index: 3
            })
        );
        assert_eq!(b.first_entry_addr, 0x0087_F610);
        let c = sub_528a20_slot(2, true, false, false, false, true);
        assert_eq!(
            c.first,
            Some(Sub528a20Label::Spawn {
                prefix: "SN",
                index: 2
            })
        );
        let d = sub_528a20_slot(12, true, false, true, false, true);
        assert_eq!(d.first, Some(Sub528a20Label::SpecialChbd));
        let e = sub_528a20_slot(5, false, false, false, false, false);
        assert_eq!(e.first, None);
        assert_eq!(e.second, None);
    }

    #[test]
    fn timer_interval_and_period() {
        assert_eq!(sub_548a20_interval(0), 100);
        assert_eq!(sub_548a20_interval(1), 1);
        assert_eq!(sub_548a20_interval(10_000), 10_000);
        assert_eq!(sub_548a20_interval(10_001), 100);
        assert_eq!(sub_548a20_period_us(0), 655_360);
        assert_eq!(sub_548a20_period_us(1), 65_536_000);
        assert_eq!(sub_548a20_period_us(10_000), 6_553);
        assert_eq!(sub_548a20_period_us(10_001), 655_360);
    }

    #[test]
    fn token_dispatch_and_frame_header() {
        assert_eq!(sub_56bfd0_action(0x29), Sub56bfd0Action::DirectPayload);
        assert_eq!(sub_56bfd0_action(b'$'), Sub56bfd0Action::StyledWrite);
        assert_eq!(sub_56bfd0_action(b'.'), Sub56bfd0Action::CopyThenConvert);
        assert_eq!(sub_56bfd0_action(b'-'), Sub56bfd0Action::ConvertWrite);
        assert_eq!(sub_56bfd0_action(b'*'), Sub56bfd0Action::WriteOnly);
        assert_eq!(sub_56bfd0_action(b','), Sub56bfd0Action::Classify);
        assert_eq!(sub_56bfd0_action(b'"'), Sub56bfd0Action::QuoteThenWrite);
        assert_eq!(sub_56bfd0_action(b'#'), Sub56bfd0Action::HashClassify);
        assert_eq!(sub_56bfd0_action(b'x'), Sub56bfd0Action::Default);
        let mut header = [0u8; 16];
        header[0] = 0x29;
        header[4] = 0x34;
        header[5] = 0x12;
        assert_eq!(sub_56bfd0_header(&header), Some((0x29, 0x1234, 16)));
        assert_eq!(sub_56bfd0_header(&header[..15]), None);
    }

    #[test]
    fn serial_cleanup_state_table() {
        let a = sub_575870_slot_cleanup(2);
        assert_eq!(a.purge, Some(0x0A));
        assert!(a.clear_12_16);
        let b = sub_575870_slot_cleanup(3);
        assert_eq!(b.purge, Some(5));
        assert!(b.clear_560_564);
        let c = sub_575870_slot_cleanup(4);
        assert_eq!(c.purge, Some(0x0F));
        assert!(c.close_and_release);
        assert_eq!(c.next_state, 0);
        let d = sub_575870_slot_cleanup(1);
        assert_eq!(d.purge, None);
        assert!(!d.close_and_release);
        let e = sub_575870_slot_cleanup(5);
        assert_eq!(e.purge, None);
    }

    fn chunk_input() -> Sub52cb10Input {
        Sub52cb10Input {
            available: 64,
            record_size: 16,
            lookup: 3,
            mode: 0,
            first_dword: 0x1234,
            target: 0x1234,
            total_before: 0,
            threshold: 10,
            pending_before: true,
            area_old_acc: 0,
            area_base: 1000,
        }
    }

    #[test]
    fn chunk_consumer_step_table() {
        let mut i = chunk_input();
        i.available = 4;
        assert_eq!(sub_52cb10_step(&i).outcome, Sub52cb10Outcome::NeedMore);
        let mut i = chunk_input();
        i.record_size = 0x0100_0000;
        assert_eq!(sub_52cb10_step(&i).outcome, Sub52cb10Outcome::Error);
        let mut i = chunk_input();
        i.available = 8;
        assert_eq!(sub_52cb10_step(&i).outcome, Sub52cb10Outcome::Blocked);
        let step = sub_52cb10_step(&chunk_input());
        assert_eq!(step.outcome, Sub52cb10Outcome::Complete);
        assert_eq!(step.tagged, 0x0300_0010);
        assert_eq!(step.consumed, 16);
        assert_eq!(step.total, 16);
        assert!(!step.pending);
        assert!(step.area_ptr_set);
        assert_eq!(step.area_accum_after, 16);
        assert_eq!(16 * 3 - 16 + 1000, 1032);
        let mut i = chunk_input();
        i.lookup = -2;
        i.record_size = 8;
        let step = sub_52cb10_step(&i);
        assert!(step.flagged_minus_two);
        assert_eq!(step.first_dword, 0xFFFF_FFFE);
        assert_eq!(step.consumed, 8);
        assert_eq!(step.outcome, Sub52cb10Outcome::NeedMore);
        let mut i = chunk_input();
        i.mode = 4;
        let step = sub_52cb10_step(&i);
        assert_eq!(step.outcome, Sub52cb10Outcome::Cancelled);
        assert_eq!(step.consumed, 0);
        let mut i = chunk_input();
        i.total_before = 5;
        i.threshold = 100;
        i.record_size = 16;
        assert!(sub_52cb10_step(&i).pending);
    }

    #[test]
    fn read_loop_accumulates_and_clamps() {
        let a = sub_577110_read(false, 64, 100, 30, &[40, 25, -1], false, false);
        assert_eq!(a.a1_8, 130);
        assert_eq!(a.consumed, 64);
        assert_eq!(a.remaining, 66);
        assert!(!a.done);
        let b = sub_577110_read(false, 64, 100, 30, &[40, 25], true, false);
        assert_eq!(b.consumed, 40);
        assert_eq!(b.remaining, 90);
        let c = sub_577110_read(false, 64, 0, 0, &[40], false, false);
        assert_eq!(c.a1_8, 0);
        assert_eq!(c.remaining, 0);
        let d = sub_577110_read(true, 64, 0, 32, &[16], false, true);
        assert_eq!(d.a1_8, 32);
        assert_eq!(d.consumed, 16);
        assert_eq!(d.remaining, 16);
        assert!(d.done);
        let e = sub_577110_read(true, 64, 0, 0, &[16], false, true);
        assert_eq!(e.a1_8, 0);
        assert!(!e.done);
    }

    #[test]
    fn menu_geometry_matches_constant_table() {
        let g = sub_53a280_geometry(7);
        assert_eq!(g.list_counts, [6, 2, 6]);
        assert_eq!(g.marker_v3, 7);
        assert_eq!(
            g.rows[0],
            Sub53a280Row {
                x0: 275,
                y0: 123,
                x1: 614,
                y1: 137,
                width: 339,
                height: 14
            }
        );
        assert_eq!(
            g.rows[7],
            Sub53a280Row {
                x0: 275,
                y0: 221,
                x1: 614,
                y1: 235,
                width: 339,
                height: 14
            }
        );
        assert_eq!(288, 72 * 4);
    }

    #[test]
    fn connect_retry_plan() {
        let a = sub_518550_plan(true, false, [-2, -2], 0);
        assert_eq!(a.attempts, 0);
        assert!(a.flag_853694);
        let b = sub_518550_plan(false, false, [-2, 7], 1);
        assert_eq!((b.attempts, b.status, b.flag_853694), (0, 0, false));
        let c = sub_518550_plan(false, true, [-2, 7], 1);
        assert_eq!((c.attempts, c.status, c.handle_cleared), (2, 0, false));
        assert!(c.flag_853694);
        assert!(c.callback_called);
        let d = sub_518550_plan(false, true, [-2, 7], 0);
        assert_eq!(d.attempts, 2);
        assert!(d.handle_cleared);
        assert!(d.flag_853694);
        let d2 = sub_518550_plan(false, true, [-2, 7], 2);
        assert_eq!(d2.status, -20);
        assert!(d2.handle_cleared);
        assert!(!d2.flag_853694);
        let e = sub_518550_plan(false, true, [-5, 7], 1);
        assert_eq!(e.attempts, 1);
        assert_eq!(e.status, -5);
        assert!(!e.flag_853694);
        let f = sub_518550_plan(false, true, [7, -2], 1);
        assert_eq!(f.attempts, 1);
        assert!(f.flag_853694);
    }

    #[test]
    fn lobby_event_marker() {
        assert_eq!(sub_514660_outcome(false, -17, true), (0, true));
        assert_eq!(sub_514660_outcome(false, -17, false), (0, false));
        assert_eq!(sub_514660_outcome(false, -1, true), (0, false));
        assert_eq!(sub_514660_outcome(true, -17, true), (0, false));
    }

    #[test]
    fn lobby_mode_mapping() {
        assert_eq!(sub_5156d0_mode(true, false), 2);
        assert_eq!(sub_5156d0_mode(false, true), 1);
        assert_eq!(sub_5156d0_mode(true, true), 2);
        assert_eq!(sub_5156d0_mode(false, false), 0);
        assert_eq!(sub_5156d0_wait(true, false), 1);
        assert_eq!(sub_5156d0_wait(true, true), 0);
        assert_eq!(sub_5156d0_wait(false, false), 0);
    }

    #[test]
    fn join_preconditions() {
        let a = sub_515b20_plan(3, false, false, false);
        assert!(a.marker);
        assert!(!a.delegates_to_5163f0);
        let b = sub_515b20_plan(1, true, false, false);
        assert!(b.marker);
        let c = sub_515b20_plan(1, false, true, false);
        assert!(c.delegates_to_5163f0);
        assert!(c.clears_byte_853250);
        assert!(!c.calls_515a70);
        let d = sub_515b20_plan(1, false, true, true);
        assert!(!d.delegates_to_5163f0);
        assert!(d.calls_515a70);
        let e = sub_515b20_plan(1, false, false, true);
        assert!(e.calls_515a70);
        let f = sub_515b20_plan(2, false, false, false);
        assert!(!f.marker);
    }

    #[test]
    fn pause_gating_table() {
        let a = sub_51cce0_plan(true, 42, false, false, false, 0, 0);
        assert_eq!(a.return_value, 42);
        assert_eq!(a.command, None);
        let b = sub_51cce0_plan(false, 0, true, true, false, 0, 0);
        assert_eq!(b.return_value, 0);
        assert_eq!(b.pause_flags, Some([1, 0, 1, 0, 0]));
        assert_eq!(b.set_853b38, Some(2));
        assert!(b.set_word_82650e);
        assert_eq!(b.command, Some((23, 0)));
        let c = sub_51cce0_plan(false, 0, true, false, false, 0, 0);
        assert_eq!(c.pause_flags, None);
        let d = sub_51cce0_plan(false, 0, false, true, false, 100, 100);
        assert_eq!(d.return_value, 0);
        let e = sub_51cce0_plan(false, 0, false, true, true, 100, 100);
        assert_eq!(e.return_value, 1);
        assert_eq!(e.command, Some((30, 8)));
        assert!(e.clears_deadline);
        assert!(e.sets_5bf26c);
        let f = sub_51cce0_plan(false, 0, false, true, true, 99, 100);
        assert_eq!(f.return_value, 0);
    }

    #[test]
    fn surface_transition_table() {
        let same = sub_550a80_transition(5, 9, 5, 0, 1, false, false);
        assert_eq!(
            (same.return_value, same.stored_id, same.stored_aux),
            (1, 5, 9)
        );
        let zero = sub_550a80_transition(5, 9, 0, 0, 1, false, false);
        assert_eq!(
            (zero.return_value, zero.stored_id, zero.flag_5c398c),
            (1, 5, 0)
        );
        let ok = sub_550a80_transition(5, 9, 7, 11, 0, false, false);
        assert_eq!((ok.return_value, ok.stored_id, ok.stored_aux), (1, 7, 11));
        assert!(ok.flag_5c4384);
        assert!(!ok.flag_5c437c_minus_one);
        let fail = sub_550a80_transition(5, 9, 7, 11, 1, false, false);
        assert_eq!(
            (fail.return_value, fail.stored_id, fail.stored_aux),
            (0, 0, 0)
        );
        assert_eq!(fail.flag_5c398c, 1);
        assert!(fail.flag_5c437c_minus_one);
        let blocked = sub_550a80_transition(5, 9, 7, 11, 0, true, false);
        assert_eq!(blocked.return_value, 0);
        let iconic = sub_550a80_transition(5, 9, 7, 11, 0, false, true);
        assert_eq!(iconic.return_value, 0);
    }

    #[test]
    fn audio_loop_exit_table() {
        assert_eq!(
            sub_55f130_loop_exit(true, true, true, true),
            Some(Sub55f130Exit::ThreadStop)
        );
        assert_eq!(
            sub_55f130_loop_exit(false, true, true, true),
            Some(Sub55f130Exit::CallbackStop)
        );
        assert_eq!(
            sub_55f130_loop_exit(false, false, true, true),
            Some(Sub55f130Exit::TimeNegative)
        );
        assert_eq!(
            sub_55f130_loop_exit(false, false, false, true),
            Some(Sub55f130Exit::FieldEmpty)
        );
        assert_eq!(sub_55f130_loop_exit(false, false, false, false), None);
        assert!(sub_55f130_cleanup(true, 9));
        assert!(!sub_55f130_cleanup(false, 9));
        assert!(sub_55f130_cleanup(false, 1));
        assert!(sub_55f130_records_field60(true, 9, true));
        assert!(!sub_55f130_records_field60(false, 9, true));
        assert!(!sub_55f130_records_field60(true, 8, true));
        assert!(!sub_55f130_records_field60(true, 9, false));
        assert_eq!(SUB_55F130_INITIAL, (-1, 0, 0, 1));
        assert_eq!(1000 / 125, 8);
    }

    #[test]
    fn stream_cancel_selection() {
        let none = sub_52dd70_select(false, 1, true, 10, 20, 30, 0, 0, 0);
        assert_eq!(none.status, 1);
        assert!(!none.cancel_now);
        let already = sub_52dd70_select(true, 4, true, 10, 20, 30, 0, 0, 0);
        assert_eq!(already.status, 1);
        assert_eq!(already.new_state, None);
        let immediate = sub_52dd70_select(true, 1, true, 10, 20, 30, 0, 0, 0);
        assert_eq!(immediate.status, 0);
        assert!(immediate.cancel_now);
        assert_eq!(immediate.new_state, None);
        let head = sub_52dd70_select(true, 2, true, 10, 20, 30, 0, 0, 0);
        assert_eq!(head.new_state, Some(4));
        assert_eq!(head.walk_start, Some(10));
        assert_eq!(head.walk_end, Some(30));
        let alt = sub_52dd70_select(true, 3, false, 10, 20, 30, 0, 0, 0);
        assert_eq!(alt.walk_start, Some(20));
        let aux = sub_52dd70_select(true, 2, true, 10, 20, 30, 0x100, 0, 0x200);
        assert_eq!(aux.walk_end, Some(0x200));
        let aux_default = sub_52dd70_select(true, 2, true, 10, 20, 30, 0x100, 1, 0x200);
        assert_eq!(aux_default.walk_end, Some(30));
        let aux_null = sub_52dd70_select(true, 2, true, 10, 20, 30, 0, 2, 0x200);
        assert_eq!(aux_null.walk_end, Some(30));
    }

    #[test]
    fn send_queue_plan() {
        let items = [
            Sub56fd60Item {
                kind: 1,
                payload_len: 20,
            },
            Sub56fd60Item {
                kind: 0,
                payload_len: 8,
            },
        ];
        let a = sub_56fd60_plan(true, &items, true);
        assert_eq!(a.flag_42_during_loop, 1);
        assert_eq!(a.flag_42_after, 0);
        assert_eq!(a.destination, "sub_56FB30");
        assert_eq!(a.payload_offset, 40);
        assert_eq!(a.address_len, 16);
        assert!(a.frame_44_released);
        assert!(!a.callback_called);
        let zero = [Sub56fd60Item {
            kind: 0,
            payload_len: 8,
        }];
        let b = sub_56fd60_plan(true, &zero, true);
        assert_eq!(b.destination, "sub_56FAD0");
        let c = sub_56fd60_plan(true, &[], true);
        assert!(c.callback_called);
        let d = sub_56fd60_plan(false, &items, true);
        assert_eq!(d.flag_42_during_loop, 0);
        assert!(!d.callback_called);
    }

    #[test]
    fn fce_load_name_and_fields() {
        let a = sub_508ad0_plan("car", 5, 3, 0x1234_5678, true);
        assert_eq!(a.filename, "car.fce");
        assert_eq!(a.handle_offset_delta, 8);
        assert_eq!(a.field_1998, 0x1234_5678);
        assert_eq!(a.field_1998_byte_offset, 7992);
        assert!(a.post_load_hook);
        let b = sub_508ad0_plan("COPS/UK", -2, 5, 0, false);
        assert_eq!(b.filename, "COPS/UK.fce");
        assert_eq!(b.handle_offset_delta, 3);
        assert!(!b.post_load_hook);
    }

    #[test]
    fn car_init_gating() {
        assert_eq!(sub_5591d0_init(false, 10, 20).stage, 0);
        assert_eq!(sub_5591d0_init(true, 0, 20).stage, 1);
        assert_eq!(sub_5591d0_init(true, 10, 0).stage, 2);
        let ok = sub_5591d0_init(true, 10, 20);
        assert_eq!(ok.stage, 3);
        assert_eq!(ok.returned, 10);
        assert_eq!(ok.stored_field4, 20);
        assert!(ok.flag_41_set);
        assert!(ok.flag_7_cleared);
        assert_eq!(SUB_5591D0_LAYOUT, [(148, 16), (76, 51), (128, 19)]);
    }

    #[test]
    fn network_commit_plan() {
        let v = [1, 2, 3, 4, 5];
        let a = sub_571810_commit(true, 1, v, true, 6, 9);
        assert_eq!(a.returned, 1);
        assert!(!a.cleared_43);
        assert_eq!(a.copied_fields, None);
        let b = sub_571810_commit(true, 0, v, false, 6, 9);
        assert_eq!(b.returned, 9);
        assert!(b.cleared_43);
        assert_eq!(b.copied_fields, Some(v));
        assert!(b.copied_92);
        assert!(!b.name_copied);
        assert!(b.cleared_byte_60);
        assert_eq!(b.second_call_len, 136);
        assert_eq!(b.state_arg, 6);
        let c = sub_571810_commit(false, 7, v, true, 0, 0);
        assert_eq!(c.returned, 0);
        assert!(!c.cleared_43);
        assert!(c.name_copied);
        assert!(!c.cleared_byte_60);
    }

    #[test]
    fn cleanup_plan_offsets() {
        let a = sub_512e40_plan(3, true);
        assert_eq!(a.loop_count, 3);
        assert_eq!(a.init_selector, 167_596);
        assert_eq!(a.freed_offsets, [2676, 1368]);
        assert!(a.conditional_unlock);
        assert_eq!(a.unlock_scale, 1.0);
        let b = sub_512e40_plan(0, false);
        assert_eq!(b.loop_count, 0);
        assert!(!b.conditional_unlock);
    }

    #[test]
    fn mask_scan_selection() {
        let next = [5, 6, 7, 8, 9];
        assert_eq!(sub_571d80_copy(true, false, [1; 5], next), Some(next));
        assert_eq!(sub_571d80_copy(true, true, [1; 5], next), None);
        assert_eq!(sub_571d80_copy(false, false, [1; 5], next), None);
        let a = sub_571d80_scan(0b1011, 6, &[true, true, true]);
        assert_eq!(a.selected, vec![0, 1, 3]);
        assert!(!a.aborted);
        let b = sub_571d80_scan(0b1011, 6, &[true, true, false]);
        assert_eq!(b.selected, vec![0, 1]);
        assert!(b.aborted);
        let c = sub_571d80_scan(0b1011, 1, &[true, true, true]);
        assert!(c.selected.is_empty());
        assert!(!c.aborted);
        let d = sub_571d80_scan(0, 6, &[]);
        assert!(d.selected.is_empty());
    }

    #[test]
    fn format_scan_counts() {
        let a = sub_5611b0_scan(b"abc\0");
        assert_eq!(
            (a.literals, a.directives, a.percent_n, a.ended_on_nul),
            (3, 0, 0, true)
        );
        let b = sub_5611b0_scan(b"%d %s\0");
        assert_eq!((b.literals, b.directives, b.percent_n), (1, 2, 0));
        let c = sub_5611b0_scan(b"%n\0");
        assert_eq!((c.literals, c.directives, c.percent_n), (0, 1, 1));
        let d = sub_5611b0_scan(b"abc");
        assert!(!d.ended_on_nul);
        let e = sub_5611b0_scan(b"%\0");
        assert!(!e.ended_on_nul);
        let f = sub_5611b0_scan(b"a%%b\0");
        assert_eq!((f.literals, f.directives, f.percent_n), (2, 0, 0));
    }

    #[test]
    fn membership_predicate_matches_xor() {
        let bits = [1u8, 2, 4, 8, 16, 32, 64, 128];
        let mut mask = [0u8; 32];
        mask[0] = 0b0000_0010;
        mask[31] = 0b1000_0000;
        assert!(sub_56a08c_matches(&mask, 1, &bits, false));
        assert!(!sub_56a08c_matches(&mask, 1, &bits, true));
        assert!(sub_56a08c_matches(&mask, 0, &bits, true));
        assert!(!sub_56a08c_matches(&mask, 0, &bits, false));
        assert!(sub_56a08c_matches(&mask, 255, &bits, false));
        assert!(sub_56a08c_matches(&mask, 2, &bits, true));
    }

    #[test]
    fn string_extract_geometry() {
        assert_eq!(sub_569e90_char_width(0), 1);
        assert_eq!(sub_569e90_char_width(0x20), 2);
        assert_eq!(sub_569e90_arg_advance(0), 0);
        assert_eq!(sub_569e90_arg_advance(1), 4);
        assert_eq!(sub_569e90_arg_advance(1 | 8), 4);
        assert_eq!(sub_569e90_arg_advance(1 | 4), 8);
        assert_eq!(sub_569e90_terminator(1, 3, 1), Some(0));
        assert_eq!(sub_569e90_terminator(1, 0, 2), None);
        assert_eq!(sub_569e90_terminator(0, 3, 1), None);
        assert_eq!(sub_569e90_remaining(2, 5), Some(0));
        assert_eq!(sub_569e90_remaining(0, 5), Some(4));
        assert_eq!(sub_569e90_remaining(0, 0), None);
    }

    #[test]
    fn frame_scan_skip() {
        let a = sub_576f60_scan(b"abcd", true, 100, true);
        assert_eq!(a.returned, 4);
        assert!(!a.marker);
        assert!(!a.accepted);
        let b = sub_576f60_scan(&[0x00, 0xFE, 0x02, 0, 0, 0, 0, 0, 0], true, 5, true);
        assert!(b.marker);
        assert!(b.accepted);
        assert_eq!(b.returned, 8);
        let c = sub_576f60_scan(&[0xFE, 0x10, 0, 0, 0, 0], true, 5, true);
        assert_eq!(c.returned, 2);
        assert!(!c.accepted);
        let d = sub_576f60_scan(&[0xFE, 0x02, 0, 0, 0, 0, 0, 0], true, 5, false);
        assert_eq!(d.returned, 3);
        assert!(!d.accepted);
        let e = sub_576f60_scan(&[0xFE, 0x02, 0, 0], true, 5, true);
        assert_eq!(e.returned, 0);
        assert!(!e.accepted);
        let f = sub_576f60_scan(&[0xFE, 0x02, 0, 0, 0, 0, 0, 0], false, 5, true);
        assert_eq!(f.returned, 8);
        assert!(!f.marker);
    }

    #[test]
    fn layout_copy_and_fallback() {
        assert_eq!(
            SUB_51A9D0_COPY_MAP,
            [(150, 12), (148, 14), (152, 88), (154, 90)]
        );
        assert_eq!(
            sub_51a9d0_defaults([true, false, true, false, false, true]),
            [true, false, true, false, false, true]
        );
        assert_eq!(sub_51a9d0_fallback_y(100, 200), 480);
        assert_eq!(sub_51a9d0_fallback_y(0, 0), 180);
        assert_eq!(sub_51a9d0_clamp_word(-3), 0);
        assert_eq!(sub_51a9d0_clamp_word(0), 0);
        assert_eq!(sub_51a9d0_clamp_word(7), 7);
    }

    #[test]
    fn animation_helpers() {
        assert_eq!(SUB_54B760_SLOT_COUNT, 32);
        assert_eq!(SUB_54B760_SLOT_BYTES, 100);
        assert_eq!(sub_54b760_next_frame(1, 3), 2);
        assert_eq!(sub_54b760_next_frame(2, 3), 0);
        assert_eq!(sub_54b760_next_frame(0, 1), 0);
        assert_eq!(sub_54b760_clamp_position(10, 0, 20), (10, 0));
        assert_eq!(sub_54b760_clamp_position(10, 3, 20), (13, 3));
        assert_eq!(sub_54b760_clamp_position(10, 15, 20), (20, 0));
        assert_eq!(sub_54b760_clamp_position(10, -3, 0), (7, -3));
        assert_eq!(sub_54b760_clamp_position(10, -15, 0), (0, 0));
        assert_eq!(sub_54b760_slope(2, 2, 0), Some(65_536));
        assert_eq!(sub_54b760_slope(0, 2, 0), None);
        assert_eq!(sub_54b760_slope(-1, 1, 0), Some(0));
    }

    #[test]
    fn audio_tick_accumulator() {
        assert_eq!(sub_52a9d0_layout(), (10, 232));
        assert_eq!(sub_52a9d0_advance(1000, 0x8000, 0x18000), (1002, 0x20000));
        assert_eq!(sub_52a9d0_advance(-1, 0, 0x10000), (0, 0x10000));
        assert!(sub_52a9d0_under_threshold(1000, 940));
        assert!(!sub_52a9d0_under_threshold(1000, 933));
        assert_eq!(SUB_52A9D0_MAGIC_A, 1_698_971_981);
        assert_eq!(SUB_52A9D0_MAGIC_B, 1_799_635_277);
    }

    #[test]
    fn format_letter_dispatch() {
        for letter in [b'd', b'i', b'o', b'p', b'x', b'X'] {
            assert_eq!(
                sub_5699b0_letter(letter),
                (Some(Sub5699b0Handler::NumberSigned), false)
            );
        }
        assert_eq!(
            sub_5699b0_letter(b'u'),
            (Some(Sub5699b0Handler::NumberUnsigned), false)
        );
        for letter in [b'e', b'f', b'g', b'G', b'E'] {
            assert_eq!(
                sub_5699b0_letter(letter),
                (Some(Sub5699b0Handler::NumberOne), false)
            );
        }
        assert_eq!(
            sub_5699b0_letter(b's'),
            (Some(Sub5699b0Handler::StringExtract), false)
        );
        assert_eq!(
            sub_5699b0_letter(b'S'),
            (Some(Sub5699b0Handler::StringExtract), true)
        );
        assert_eq!(
            sub_5699b0_letter(b'c'),
            (Some(Sub5699b0Handler::BoundedCopy), false)
        );
        assert_eq!(
            sub_5699b0_letter(b'C'),
            (Some(Sub5699b0Handler::BoundedCopy), true)
        );
        assert_eq!(
            sub_5699b0_letter(b'['),
            (Some(Sub5699b0Handler::ExtAt), false)
        );
        assert_eq!(
            sub_5699b0_letter(b'n'),
            (Some(Sub5699b0Handler::Nop), false)
        );
        assert_eq!(sub_5699b0_letter(b'%'), (None, false));
        assert_eq!(sub_5699b0_letter(b'h'), (None, false));
        assert_eq!(sub_5699b0_letter(b'z'), (None, false));
    }

    #[test]
    fn render_profile_case_table() {
        let a = sub_5041c0_plan(0, false, false, 0);
        assert_eq!(a.calls, vec![(10, 2), (3, 0), (4, 0), (6, 0), (2, 0)]);
        assert_eq!(a.flags, [0, 0, 0, 0]);
        assert_eq!(a.ofba4, None);
        let b = sub_5041c0_plan(1, false, false, 0);
        assert_eq!(b.calls, vec![(10, 2), (4, 1), (2, 0), (21, 4)]);
        assert_eq!(b.flags, [1, 1, 1, 1]);
        assert_eq!(b.ofba4, Some(0x0080_0000));
        let c = sub_5041c0_plan(2, false, false, 0);
        assert_eq!(c.calls, b.calls);
        assert_eq!(c.ofba4, Some(0x0080_0000));
        let d = sub_5041c0_plan(3, true, true, 800);
        assert_eq!(
            d.calls,
            vec![(10, 2), (104, 0), (4, 1), (6, 1), (2, 0), (21, 4)]
        );
        assert_eq!(d.flags, [1, 1, 1, 1]);
        assert_eq!(d.ofba4, Some(0x0080_0000));
        let e = sub_5041c0_plan(3, false, false, 800);
        assert_eq!(e.flags, [1, 1, 0, 0]);
        assert_eq!(e.ofba4, Some(400));
        let f = sub_5041c0_plan(9, true, true, 800);
        assert_eq!(f.default_error_code, Some(5));
        assert!(f.calls.is_empty());
    }

    #[test]
    fn init_sequence_gate() {
        let a = sub_505090_plan(false, false);
        assert_eq!(a.returns, 0);
        assert!(a.env_setup_round);
        assert!(a.steps.is_empty());
        let b = sub_505090_plan(false, true);
        assert_eq!(b.returns, 1);
        assert_eq!(b.steps.len(), 12);
        assert_eq!(b.steps[0], "55C790");
        assert_eq!(b.steps[3], "5C3998=16");
        assert_eq!(b.steps[6], "5C3998_restore");
        assert!(b.restores_5c3998);
        let c = sub_505090_plan(true, false);
        assert_eq!(c.returns, 1);
        assert!(!c.env_setup_round);
        assert_eq!(c.steps.len(), 12);
    }

    #[test]
    fn connection_outcome_table() {
        assert_eq!(sub_513c90_outcome(true, true), (5, true));
        assert_eq!(sub_513c90_outcome(true, false), (0, false));
        assert_eq!(sub_513c90_outcome(false, true), (0, false));
        assert_eq!(sub_513c90_outcome(false, false), (0, false));
    }

    #[test]
    fn row_cursor_forward_reset_backward() {
        let mut a = Sub55f840Cursor::new(1000, 200, 50, 10, 8, 100);
        a.forward_step();
        assert_eq!((a.p9c, a.pd0, a.cc, a.pe4), (232, 58, 1100, 120));
        a.forward_step();
        assert_eq!((a.p9c, a.pd0, a.cc, a.pe4), (264, 66, 1220, 140));
        a.reset();
        assert_eq!((a.p9c, a.pd0, a.cc, a.pe4), (168, 42, 920, 80));
        a.backward_step();
        assert_eq!((a.p9c, a.pd0, a.cc, a.pe4), (136, 34, 860, 60));
    }

    #[test]
    fn row_cursor_second_arithmetic() {
        let mut a = Sub55f9e0Cursor::new(1000, 200, 50, 10, 8, 100);
        assert_eq!(
            (a.c0, a.d4, a.d8, a.fc, a.f8, a.ed00, a.ed04),
            (200, 50, 1000, 1000, 100, 200, 50)
        );
        a.forward_step();
        assert_eq!(
            (a.c0, a.d4, a.d8, a.fc, a.f8, a.ed00, a.ed04),
            (232, 58, 1100, 1100, 120, 232, 58)
        );
        a.reset();
        assert_eq!(
            (a.c0, a.d4, a.d8, a.fc, a.f8, a.ed00, a.ed04),
            (168, 42, 920, 920, 80, 168, 42)
        );
        a.backward_step();
        assert_eq!(
            (a.c0, a.d4, a.d8, a.fc, a.f8, a.ed00, a.ed04),
            (136, 34, 860, 860, 60, 136, 34)
        );
    }

    #[test]
    fn module_slot_scan_arithmetic() {
        assert_eq!(SUB_5657C8_SLOT_COUNT, 32);
        assert_eq!(SUB_5657C8_SLOT_BYTES, 3556);
        assert_eq!(SUB_5657C8_SLOT_FIELDS, [3428, 3496, 3508, 3512, 3520]);
        assert_eq!(889 * 4, 3556);
        assert_eq!(sub_5657c8_delta(100, 60), 40);
        assert_eq!(sub_5657c8_delta(60, 60), 0);
        assert_eq!(sub_5657c8_return(40), 80);
        assert_eq!(sub_5657c8_target_addr(0x1000, 3, 2), 0x1030);
        assert_eq!(sub_5657c8_target_addr(0x1000, 1, 0), 0x1004);
    }

    #[test]
    fn token_class_decision_table() {
        let a = sub_56c230_decide(8, 9, false, false);
        assert!(a.allowed);
        assert!(!a.table_is_d8c);
        assert_eq!(a.handler, None);
        assert!(!sub_56c230_decide(9, 9, false, false).allowed);
        assert!(!sub_56c230_decide(8, 8, false, false).allowed);
        assert_eq!(
            sub_56c230_decide(0, 15, false, false).handler,
            Some(Sub56c230Handler::Sub56b760)
        );
        assert_eq!(
            sub_56c230_decide(0, 16, false, false).handler,
            Some(Sub56c230Handler::Sub56b860)
        );
        assert_eq!(
            sub_56c230_decide(0, 15, true, false).handler,
            Some(Sub56c230Handler::Sub56b700)
        );
        assert_eq!(
            sub_56c230_decide(0, 16, true, false).handler,
            Some(Sub56c230Handler::Sub56b800)
        );
        let m = sub_56c230_decide(0, 16, true, true);
        assert_eq!(m.handler, Some(Sub56c230Handler::Sub56b8c0));
        assert!(m.table_is_d8c);
        assert_eq!(
            sub_56c230_decide(0, 16, false, true).handler,
            Some(Sub56c230Handler::Sub56b8c0)
        );
        assert_eq!(sub_56c230_decide(0, 17, false, false).handler, None);
    }

    #[test]
    fn wait_loop_and_exit_table() {
        assert_eq!(SUB_571730_COPY_DWORDS, 20);
        assert_eq!(
            sub_571730_loop_action(true, true, false, false, false),
            Sub571730Loop::Break
        );
        assert_eq!(
            sub_571730_loop_action(false, true, false, false, false),
            Sub571730Loop::Continue
        );
        assert_eq!(
            sub_571730_loop_action(true, false, false, false, false),
            Sub571730Loop::Continue
        );
        assert_eq!(
            sub_571730_loop_action(false, false, true, false, false),
            Sub571730Loop::Break
        );
        assert_eq!(
            sub_571730_loop_action(false, false, false, true, false),
            Sub571730Loop::Break
        );
        assert_eq!(
            sub_571730_loop_action(false, false, false, false, true),
            Sub571730Loop::Reenter
        );
        assert_eq!(
            sub_571730_loop_action(false, false, false, false, false),
            Sub571730Loop::Continue
        );
        let a = sub_571730_exit(true);
        assert!(a.calls_vtable_52);
        assert!(a.clears_ctx8);
        assert!(!a.returns_zero);
        let b = sub_571730_exit(false);
        assert!(!b.calls_vtable_52);
        assert!(b.clears_ctx8);
        assert!(b.returns_zero);
    }
}
