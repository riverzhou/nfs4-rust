//! Round 593 Wave 3B — dump-numeric audit of six Wave-3 input/binding candidates.
//!
//! Evidence is limited to the retail decompilation and the existing memory
//! dumps (no image metric / MAE / SSIM):
//! * `docs/data/pairfinal_state.json` (tick 559) and
//!   `docs/data/gstate_frame1435_state.json` (tick 452),
//! * raw dwords read read-only from `build/rdc/{pairfinal,inputlive,inputlive2,
//!   gstatecheck,gstatecheck2}.full.bin` at the VAs quoted below,
//! * `build/recon/extracted/pairfinal_phase1/input.json` (binding tables).
//!
//! Function map (retail 4.50):
//! * `sub_46D730` @0x0046D730 -> [`r593_sub_46d730`] — **verified**
//!   DIMOUSE-style `GetDeviceData` report (dwOfs 0/4/8/12..15), clamped cursor
//!   `0x689510/0x689514`, buttons/sticky nibble `0x689518`, swap `0x689520`.
//!   The snapshots hold the clamped cursor 365/460 inside 0..3840 x 0..2160,
//!   the DINPUT device pointer at `fSwap` (0x689440) and its vulkana-hooked
//!   vtable slot; `0x821B38` (callback OR accumulator) is 0 with the buttons.
//! * `sub_54F4E0` @0x0054F4E0 -> [`r593_sub_54f4e0`] — **verified (Round647)**:
//!   the 7 dumps' own code runs every branch on a scratch copy of the live
//!   `0x9ED650` context and scratch devices (13 scenarios, 7/7 identical):
//!   request 108, accept 450, release/re-acquire retry, foreground window,
//!   window-object and `off_5C5974` tail all match the model.
//! * `sub_49FF10` @0x0049FF10 -> [`r593_sub_49fe20`],
//!   [`r593_sub_49ff10_tr`], [`r593_sub_49ff10_outer_gate`],
//!   [`r593_sub_49ff10_apply_code`] — **verified (Round647)**: the 7 dumps'
//!   own code runs 45 scenarios (outer gate, BATHURST, TR digits, all 22
//!   codes, race_mode 4 pages/buy/race actions, idempotence) on the live
//!   table strings; the live `dword_7C4808 == 0` gate is forced to 1 only in
//!   the scratch Unicorn copy.
//! * `sub_466C40` @0x00466C40 -> [`r593_sub_466c40`] — **verified**: evaluate
//!   the dump's 15+1 active bindings for player 0 exactly as `sub_4DF090`
//!   does; inputlive2 (W scan 0x11 pressed) gives `0x81AC3B == 7` (binding
//!   slot 12); all other dumps give 0, matching the stored player bytes.
//! * `sub_4ACA70` @0x004ACA70 -> [`r593_sub_4aca70_advance`],
//!   [`r593_sub_4aca70_plain_key`], [`r593_sub_4aca70_list_key`] — **verified
//!   (Round642)**: the dialog dump has 576 populated widgets (51 list widgets
//!   with +72 == 0x4ACA70, six with the +88 callback 0x4EBFD0), and the
//!   pairfinal dump has four plain widgets whose +132 callbacks return
//!   2/2/3/1. Unicorn executing the dumped body on those live nodes observes
//!   both branches. The `used` mask is a `u16[]` (`cmp word ptr`), not bytes.
//! * `sub_56AD10` @0x0056AD10 -> [`r593_sub_56ad10`] — **verified**: the
//!   dump has `0x5C3930 == 16` -> `0x5C448D == 120` and two `DNIW` format
//!   structures at `0x5C44A8` / `0x5C44E0` with +28 = 16, +29 = 120.

#![allow(dead_code)]

// ===========================================================================
// 0x0046D730 — HID/mouse report -> cursor, buttons, sticky callback
// ===========================================================================

/// `dword_689500` / `dword_689504` / `dword_689508` / `dword_68950C`:
/// x minimum, y minimum, x maximum, y maximum. All five dumps.
pub const R593_46D730_X_LO: i32 = 0;
pub const R593_46D730_Y_LO: i32 = 0;
pub const R593_46D730_X_HI: i32 = 3840;
pub const R593_46D730_Y_HI: i32 = 2160;
/// Cursor latched by the function (`dword_689510` / `dword_689514`).
pub const R593_46D730_X: i32 = 365;
pub const R593_46D730_Y: i32 = 460;
/// `dword_689518`: low nibble = buttons held, high nibble = sticky since reset.
pub const R593_46D730_BUTTONS: u32 = 0;
/// `dword_68951C`: direct Z write (DIMOFS_Z = 8, the wheel).
pub const R593_46D730_Z: i32 = 0;
/// `dword_689520`: non-zero swaps 12<->13 and 14<->15 (dump: 0).
pub const R593_46D730_SWAP: bool = false;
/// `fSwap` (0x689440) — pairfinal dump value, equals `input.dinput_device`
/// (232302268) of pairfinal_state.json. inputlive2: 0x1818EE74 = 404287092.
pub const R593_46D730_DEVICE: u32 = 0x0DD8_A6BC;
/// `[fSwap]` = 0x74C4D050, a DINPUT.dll vtable; `[vtable+0x28]` =
/// 0x71274EB0 (hook in vulkana.dll) — the GetDeviceData slot called here.
pub const R593_46D730_VTABLE: u32 = 0x74C4_D050;
pub const R593_46D730_GET_DEVICE_DATA: u32 = 0x7127_4EB0;
/// `off_5C3A10` = 0x004EC6F0: `unk_821B38 |= (sticky nibble)`.
pub const R593_46D730_END_CALLBACK: u32 = 0x004E_C6F0;
/// `unk_821B38` — zero in all five dumps, matching no sticky button event.
pub const R593_46D730_STICKY_ACC: u32 = 0;
/// `v14 = 32` before the first GetDeviceData (max DIDEVICEOBJECTDATA count).
pub const R593_46D730_REPORT_CAP: u32 = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R593HidState {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub buttons: u32,
}

impl R593HidState {
    /// The exact state the dump holds in `0x689510..0x68951C`.
    pub const fn pairfinal_dump() -> Self {
        Self {
            x: R593_46D730_X,
            y: R593_46D730_Y,
            z: R593_46D730_Z,
            buttons: R593_46D730_BUTTONS,
        }
    }
}

/// Retail clamp shape: `if v >= lo { if v > hi { hi } else { v } } else { lo }`.
fn r593_clamp(v: i32, lo: i32, hi: i32) -> i32 {
    if v >= lo {
        if v > hi {
            hi
        } else {
            v
        }
    } else {
        lo
    }
}

/// `sub_46D730` report body after `GetDeviceData` succeeded.
///
/// `report` entries are `(dwOfs, dwData)` = the 16-byte
/// DIDEVICEOBJECTDATA records returned by `fSwap->GetDeviceData`. The return
/// value is true when the non-null `off_5C3A10` callback is about to run
/// (`buttons & 0xF00 != 0`).
///
/// Exact details kept from asm 0x46D79E..0x46DC30:
/// * `buttons &= 0xF` clears the previous sticky nibble *before* the loop;
/// * type 0 / 4 add to x / y and clamp with the asymmetric `>=lo`, `>hi` test;
/// * type 8 overwrites z;
/// * 12..15 use the **signed low byte** of dwData: >=0 toggles low bit and
///   sets the sticky high bit, <0 only ORs the low bit;
/// * with `swap` the 12/13 and 14/15 types are exchanged before this switch.
pub fn r593_sub_46d730(
    report: &[(u32, i32)],
    swap: bool,
    x_range: (i32, i32),
    y_range: (i32, i32),
    state: &mut R593HidState,
) -> bool {
    state.buttons &= 0xF;
    for &(orig_ty, value) in report {
        let mut ty = orig_ty;
        if ty != 0 {
            if ty == 4 {
                state.y = r593_clamp(state.y.wrapping_add(value), y_range.0, y_range.1);
            } else if ty == 8 {
                state.z = value;
            } else {
                if swap {
                    ty = match ty {
                        12 => 13,
                        13 => 12,
                        14 => 15,
                        15 => 14,
                        other => other,
                    };
                }
                if (12..=15).contains(&ty) {
                    let bit = 1u32 << (ty - 12);
                    // `(char)v7[16*i+4] >= 0` tests only the low byte as i8.
                    if (value as u8 as i8) >= 0 {
                        state.buttons ^= bit;
                        state.buttons |= bit << 8;
                    } else {
                        state.buttons |= bit;
                    }
                }
            }
        } else {
            state.x = r593_clamp(state.x.wrapping_add(value), x_range.0, x_range.1);
        }
    }
    state.buttons & 0xF00 != 0
}

/// `sub_4EC6F0` (the `off_5C3A10` target): OR the sticky button word into the
/// accumulator at `unk_821B38`. Dump: accumulator 0, buttons high nibble 0.
pub const fn r593_sub_4ec6f0_or(accumulator: u32, buttons: u32) -> u32 {
    accumulator | buttons
}

/// GetDeviceData error arm at 0x46D7D0: clears buttons (x/y/z stay stale).
pub fn r593_sub_46d730_device_error(state: &mut R593HidState) {
    state.buttons = 0;
}

// ===========================================================================
// 0x0054F4E0 — 108-byte request, accept 450, release/re-acquire retry
// ===========================================================================

/// Initial `*a3 = 108`, checked at the two request sites.
pub const R593_54F4E0_REQUEST: u32 = 108;
/// `u16` status that lets the body continue.
pub const R593_54F4E0_ACCEPT: u16 = 450;
/// Dump context `&dword_9ED650` (all five dumps): fields read by the body.
pub const R593_54F4E0_CTX: u32 = 0x009E_D650;
pub const R593_54F4E0_FIELD_36: u32 = 0; // window/coop object
pub const R593_54F4E0_FIELD_1072: u16 = 0;
pub const R593_54F4E0_FIELD_1074: u16 = 0;
pub const R593_54F4E0_FIELD_1084: u32 = 0; // current request device
pub const R593_54F4E0_FIELD_1088: u32 = 0;
pub const R593_54F4E0_FIELD_1096: u32 = 0; // first device (kb)
pub const R593_54F4E0_FIELD_1100: u32 = 0; // second device
pub const R593_54F4E0_FIELD_1121: u8 = 1; // background -> SetForegroundWindow
pub const R593_54F4E0_FIELD_1123: u8 = 0;
pub const R593_54F4E0_OFF_5C5974: u32 = 0x0055_AF80; // non-null in all dumps
pub const R593_54F4E0_HWND_PAIRFINAL: u32 = 0x0026_0594; // ctx+1112
pub const R593_54F4E0_HWND_INPUTLIVE2: u32 = 0x03AE_074C;

/// Round 647 dump-code observed-state oracle, 7/7 dumps identical.
///
/// Each dump's own 0x0054F4E0 body ran on a scratch context copied from the
/// live `0x9ED650` block, scratch devices and scratch vtables; all vtable
/// slots and API callbacks were recorders.  The 13 scenarios covered every
/// branch (early returns, release/re-acquire retry, foreground window,
/// window-object tail and the optional `off_5C5974` hook).  The live context
/// has ctx+0x448 = ctx+0x44c = ctx+0x24 = 0 and ctx+0x461 = 1, so reaching
/// the 450 branch with a non-null device would dereference a null ctx+0x448;
/// the accepted branch therefore cannot be observed without a scratch ctx.
pub const R647_54F4E0_ORACLE_SCENARIOS: usize = 13;
pub const R647_54F4E0_ORACLE_CTX: u32 = 0x1001_C000;
pub const R647_54F4E0_ORACLE_OUT: u32 = 0x1001_E000;
pub const R647_54F4E0_ORACLE_MAIN: u32 = 0x1002_A000;
pub const R647_54F4E0_ORACLE_DEV_1096: u32 = 0x1002_A100;
pub const R647_54F4E0_ORACLE_DEV_1100: u32 = 0x1002_A200;
pub const R647_54F4E0_ORACLE_WINDOW: u32 = 0x1002_A300;
/// The first call's five stack args observed in every scenario/dump:
/// `(a2, 0, a3, 1, 0)` with `a3` a word that holds 108 at call time.
pub const R647_54F4E0_ORACLE_FIRST_CALL: [u32; 5] = [0x1002_A000, 0, 0x1001_E000, 1, 0];

/// All branch inputs of `sub_54F4E0` that are otherwise COM calls.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R59354f4e0Flow {
    pub context_present: bool,   // a1 != 0
    pub first_status: u16,       // u16 vtable+100(a2, 0, a3, 1, 0)
    pub dev_1096_present: bool,  // *(a1+1096) != 0
    pub dev_1096_same: bool,     // a2 == *(a1+1096)
    pub dev_1096_acquired: bool, // vtable+96(dev) != 0
    pub dev_1100_present: bool,
    pub dev_1100_same: bool,
    pub dev_1100_acquired: bool,
    pub self_acquired: bool,      // vtable+96(a2) != 0 after the releases
    pub second_status: u16,       // vtable+100 second call
    pub retry_status: u16,        // after sub_55BFE0()/critical section
    pub background_flag: bool,    // *(a1+1121) != 0
    pub foreground_hook_ok: bool, // sub_55B040() == 0
    pub window_obj_present: bool, // *(a1+36) != 0
    pub hook_present: bool,       // off_5C5974 != 0
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R59354f4e0Outcome {
    pub requested: u32,
    pub result: u16,
    pub entered: bool,
    pub calls: Vec<&'static str>,
    pub wrote_word_1072: Option<u16>,
    pub wrote_word_1074: Option<u16>,
    pub foreground_requested: bool,
}

/// `sub_54F4E0` control flow with opaque vtable calls abstracted into
/// `flow`. `calls` records the side effects in retail order.
pub fn r593_sub_54f4e0(flow: &R59354f4e0Flow) -> R59354f4e0Outcome {
    let mut out = R59354f4e0Outcome {
        requested: R593_54F4E0_REQUEST,
        result: flow.first_status,
        ..Default::default()
    };
    if !flow.context_present || flow.first_status != R593_54F4E0_ACCEPT {
        return out;
    }
    out.entered = true;
    out.calls.push("device.release");
    if flow.dev_1096_present && !flow.dev_1096_same && flow.dev_1096_acquired {
        out.calls.push("ctx1096.release");
    }
    if flow.dev_1100_present && !flow.dev_1100_same && flow.dev_1100_acquired {
        out.calls.push("ctx1100.release");
    }
    if flow.self_acquired {
        out.result = R593_54F4E0_ACCEPT;
        return out;
    }
    out.requested = R593_54F4E0_REQUEST;
    let mut status = flow.second_status;
    if status != 0 {
        out.calls.push("leave_cs");
        out.calls.push("sub_55BFE0");
        out.calls.push("enter_cs");
        out.requested = R593_54F4E0_REQUEST;
        status = flow.retry_status;
    }
    if status != 0 {
        out.result = status;
        return out;
    }
    if flow.background_flag && flow.foreground_hook_ok {
        out.foreground_requested = true;
        out.calls.push("SetForegroundWindow");
    }
    if flow.window_obj_present {
        out.wrote_word_1072 = Some(256);
        out.wrote_word_1074 = Some(0xFFFF);
        out.calls.push("window.vtable24");
        out.calls.push("ctx1096.vtable124");
    }
    if flow.hook_present {
        out.calls.push("off_5C5974");
    }
    out.result = status;
    out
}

// ===========================================================================
// 0x0049FF10 — cheat-key state machine and 22-code table
// ===========================================================================

pub const R593_49FF10_DWORD_7C4BEC: u32 = 0; // all five dumps
pub const R593_49FF10_DWORD_7C4BF4: u32 = 0;
pub const R593_49FF10_DWORD_7C4808: u32 = 0; // cheat-input gate
pub const R593_49FF10_DWORD_7C480C: u32 = 0;
pub const R593_49FF10_DWORD_7C4D30: u32 = 0;
pub const R593_49FF10_DWORD_7C4D34: u32 = 0;
pub const R593_49FF10_DWORD_72B5A4: u32 = 0;
pub const R593_49FF10_DWORD_72B5A8: u32 = 0;
pub const R593_49FF10_DWORD_7C4810: u32 = 0;
/// `dword_72B5DC[0..22]` — all zero in every dump.
pub const R593_49FF10_CODE_PROGRESS_ZERO: u32 = 0;
/// Raw stored byte string at 0x5B8560: subtract 9 from each byte yields the
/// first cheat word ("BATHURST"). The matcher compares stored == toupper(k)+9.
pub const R593_49FF10_BATHURST_RAW: &[u8] = b"KJ]Q^[\\]";
/// 22 raw strings at the pointers in `off_5B856C` (0x5B84A8 ... 0x5B8558).
pub const R593_49FF10_TABLE_RAW: [&[u8]; 22] = [
    b"JLJ[",
    b"KLJ[",
    b"LLJ[",
    b"MLXY",
    b"NLXY",
    b"OLXY",
    b"LJ[\\",
    b"][JLT\\",
    b"PXOJ\\]",
    b"VXWTNb",
    b"VXXW",
    b"VJMUJWM",
    b"\\Tb_RN`",
    b"K^b",
    b"^Y9",
    b"^Y:",
    b"^Y;",
    b"^Y<",
    b"PJ]N\\",
    b"JUU]RN[\\",
    b"X^]Vb`Jb",
    b"[N\\N]bJ",
];
/// Decoded table words (stored byte - 9).
pub const R593_49FF10_TABLE_DECODED: [&str; 22] = [
    "ACAR", "BCAR", "CCAR", "DCOP", "ECOP", "FCOP", "CARS", "TRACKS", "GOFAST", "MONKEY", "MOON",
    "MADLAND", "SKYVIEW", "BUY", "UP0", "UP1", "UP2", "UP3", "GATES", "ALLTIERS", "OUTMYWAY",
    "RESETYA",
];

/// ASCII upper-casing used before the `+9` compare (retail `toupper_`).
pub fn r593_toupper(c: u32) -> u32 {
    if (b'a' as u32..=b'z' as u32).contains(&c) {
        c - 32
    } else {
        c
    }
}

/// `sub_49FE20`: literal matcher. Stored byte == toupper(key) + 9.
/// On a match progress increments; a completed string returns true; mismatch
/// resets progress to zero. `code` is the stored (obfuscated) byte string.
pub fn r593_sub_49fe20(key: u32, code: &[u8], progress: &mut u32) -> bool {
    let want = r593_toupper(key) + 9;
    let idx = *progress as usize;
    let got = code.get(idx).copied().unwrap_or(0) as u32;
    if got == want {
        *progress += 1;
        if code.get(*progress as usize).copied().unwrap_or(0) == 0 {
            return true;
        }
    } else {
        *progress = 0;
    }
    false
}

/// `toupper(key) + 9` inverse: stored byte -> cleartext ASCII.
pub fn r593_decode_stored_code(raw: &[u8]) -> Vec<u8> {
    raw.iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c.wrapping_sub(9))
        .collect()
}

/// Outer gate at 0x49FF3C: `dword_7C4BEC <= 1 && dword_7C4BF4 in {0,3,4}`.
pub fn r593_sub_49ff10_outer_gate(ec: u32, race_mode: u32) -> bool {
    ec <= 1 && matches!(race_mode, 0 | 3 | 4)
}

/// The else arm (`and byte ptr [0x7C4D30], 2`): keeps only bit 1.
pub const fn r593_sub_49ff10_else_keep_bit1(v: u32) -> u32 {
    v & 2
}

/// `TR<two digits>` state (`dword_72B5A4` 0..3, `dword_72B5A8` value).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R593CheatTr {
    pub state: u32,
    pub value: u32,
}

/// The 4-way switch at 0x49FFB9: "T" (84), "R" (82), then two ASCII digits
/// (48..57). The tens digit is `10*(key-48)`; the ones digit is added and the
/// value is accepted iff <= 14 (0xE), written to `dword_7C4D34` with bit 1 of
/// `dword_7C4D30` set. Returns `Some(value)` on acceptance.
pub fn r593_sub_49ff10_tr(tr: &mut R593CheatTr, key: u32) -> Option<u32> {
    match tr.state {
        0 => {
            if key == b'T' as u32 {
                tr.state = 1;
            }
        }
        1 => {
            if key == b'R' as u32 {
                tr.state = 2;
            } else {
                tr.state = 0;
            }
        }
        2 => {
            if (b'0' as u32..=b'9' as u32).contains(&key) {
                tr.value = 10 * (key - b'0' as u32);
                tr.state = 3;
            } else {
                tr.state = 0;
            }
        }
        3 => {
            tr.state = 0;
            if (b'0' as u32..=b'9' as u32).contains(&key) {
                tr.value += key - b'0' as u32;
                if tr.value <= 0xE {
                    return Some(tr.value);
                }
            }
        }
        _ => {}
    }
    None
}

/// Round 647 dump-code observed-state oracle for the 22-code action table.
///
/// All 7 dumps' own 0x0049FF10 body ran on that dump's own memory.  The
/// live `dword_7C4808` is 0 (main state machine skipped), so a scratch copy
/// sets it to 1 and drives the decoded code strings through the real
/// `sub_49FE20` matcher.  `toupper_`, `sub_49FE20` and `sub_473450` ran the
/// dump's own bytes; the other callees are record-only stubs.  45 scenarios
/// x 7 dumps gave identical results.
pub const R647_49FF10_ORACLE_SCENARIOS: usize = 45;
/// `dword_7C480C` / `dword_7C4D30` / `dword_7C4810` after each single code
/// completes from a zeroed state (codes 0..21 in table order).
pub const R647_49FF10_ORACLE_480C: [u8; 22] = [
    0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x3f, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R647_49FF10_ORACLE_4D30: [u8; 22] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0x01, 0x04, 0x08, 0x10, 0x20, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x80,
];
pub const R647_49FF10_ORACLE_4D34: [u32; 22] = [0; 22];
pub const R647_49FF10_ORACLE_4810: [u32; 22] = [
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0xFFFF_FFFF,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
];
/// 42E0F0(21,127) call counts after each single code (index 13..18 only act
/// in race_mode 4; index 19 always calls it).
pub const R647_49FF10_ORACLE_42E0F0: [u8; 22] = [
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1,
];
/// 473D20 call counts (a v16 action 0..6 triggers one).
pub const R647_49FF10_ORACLE_473D20: [u8; 22] = [
    1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
/// `47F0B0` argument list length after each code (only code 7 resets 0..18).
pub const R647_49FF10_ORACLE_47F0B0: [u8; 22] = [
    0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
/// Return value after each single code with the oracle's 473450 map.
pub const R647_49FF10_ORACLE_RET: [u32; 22] = [
    2, 3, 9, 17, 19, 20, 2, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21,
];
/// `sub_473450(&v25)` values for v16=1..6 (`5B846C..80` = 0x29,0x2A,0x27,
/// 0x14,0x24,0x31 looked up in dump map 0x68A15C, run with dump code).
pub const R647_49FF10_ORACLE_V16_MAP: [u32; 6] = [2, 3, 9, 17, 19, 20];
/// Race-mode-4 action 13 call sequence (observed args in the tracker:
/// 451890(1,&v14), 472920(0)->*0x2222, 452170(&v14,0x2222,&v9),
/// 473180(0,0)->0x4444, 473250(0,0x4444,&out,...,0), 451320(&v9,127),
/// 4509D0(), 42E0F0(21,127)).
pub const R647_49FF10_ORACLE_BUY_CHAIN: [&str; 8] = [
    "451890", "472920", "452170", "473180", "473250", "451320", "4509d0", "42e0f0",
];
/// Race-mode-4 single-page actions 14,15,16,17 call 49FDC0 with 0,1,2,3.
pub const R647_49FF10_ORACLE_PAGES: [u32; 4] = [0, 1, 2, 3];
/// `5B846C..80` read in 7/7 dumps: 0x29, 0x2A, 0x27, 0x14, 0x24, 0x31.
pub const R647_49FF10_ORACLE_CODES: [u32; 6] = [0x29, 0x2A, 0x27, 0x14, 0x24, 0x31];

/// Mutable cheat globals after the actions of one matched code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R593CheatCodeState {
    pub flags_480c: u8,
    pub flags_4d30: u8,
    pub flag_4810: i32,
}

/// Observable result of one matched code: calls and final EAX.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R593CheatCodeTrace {
    pub notify_42e0f0: u32,
    pub notify_473d20: u32,
    pub reset_47f0b0: Vec<u32>,
    pub pages_49fdc0: Vec<u32>,
    pub ran_buy_chain: bool,
    pub checked_mode4_race: bool,
    pub ran_tiers: bool,
    pub v16: u32,
    pub ret: u32,
}

/// Apply the switch arm for the completed code `code` (0..21) at 0x4A010D.
/// In race_mode 4, code 13 runs the sub_451890..4509D0 chain and notifies,
/// codes 14..17 page 49FDC0(0..3), code 18 calls 476B80(1, 5000000.0f) and
/// notifies only when it returns 0.  Code 19 always calls 4519C0(7C4B80,127)
/// + notify; 20/21 set bits 0x40/0x80.  After a v16 (1..6) action 473D20 is
/// called and the real 473450 map returns 2/3/9/17/19/20; otherwise the
/// loop's final `v15` leaves EAX=21.
pub fn r593_sub_49ff10_apply_code(
    state: &mut R593CheatCodeState,
    code: u32,
    race_mode: u32,
    notify_rc: u32,
) -> R593CheatCodeTrace {
    let mut tr = R593CheatCodeTrace::default();
    let mut v16 = 0u32;
    match code {
        0..=5 => {
            let bit = 1u8 << code;
            if state.flags_480c & bit == 0 {
                tr.notify_42e0f0 += 1;
                state.flags_480c |= bit;
                v16 = code + 1;
            }
        }
        6 => {
            tr.notify_42e0f0 += 1;
            state.flags_480c |= 0x3f;
            v16 = 1;
        }
        7 => {
            tr.notify_42e0f0 += 1;
            state.flag_4810 = -1;
            tr.reset_47f0b0 = (0..19).collect();
        }
        8..=12 => {
            tr.notify_42e0f0 += 1;
            state.flags_4d30 |= [0x01u8, 0x04, 0x08, 0x10, 0x20][(code - 8) as usize];
        }
        13 => {
            if race_mode == 4 {
                tr.notify_42e0f0 += 1;
                tr.ran_buy_chain = true;
            }
        }
        14..=17 => {
            if race_mode == 4 {
                tr.pages_49fdc0.push(code - 14);
            }
        }
        18 => {
            if race_mode == 4 {
                tr.checked_mode4_race = true;
                if notify_rc == 0 {
                    tr.notify_42e0f0 += 1;
                }
            }
        }
        19 => {
            tr.ran_tiers = true;
            tr.notify_42e0f0 += 1;
        }
        20 => {
            tr.notify_42e0f0 += 1;
            state.flags_4d30 |= 0x40;
        }
        21 => {
            tr.notify_42e0f0 += 1;
            state.flags_4d30 |= 0x80;
        }
        _ => {}
    }
    tr.v16 = v16;
    if v16 != 0 {
        tr.notify_473d20 = 1;
        tr.ret = R647_49FF10_ORACLE_V16_MAP[(v16 - 1) as usize];
    } else {
        tr.ret = 21;
    }
    tr
}

// ===========================================================================
// 0x00466C40 — binding evaluator: kind 4 keyboard, kind 1 axis, table tail
// ===========================================================================

/// `funcs_466D22` = table at 0x5B2B78, low byte of binding selects entry:
/// 0 -> 0x466D30 (returns 0), 1 -> 0x466B00 axis (special-cased in C),
/// 2 -> 0x466A70 button, 3 -> 0x466AB0 POV, 4 -> 0x466C00 keyboard,
/// 5 -> 0x466C40 (recursive tail). Read from pairfinal.full.bin.
pub const R593_466C40_KIND_TABLE: [u32; 6] = [
    0x0046_6D30,
    0x0046_6B00,
    0x0046_6A70,
    0x0046_6AB0,
    0x0046_6C00,
    0x0046_6C40,
];
/// Keyboard scan array 0x5C3AD0 (128 bytes): inputlive scan[0]=1,
/// inputlive2 scan[0x11]=1, pairfinal/gstatecheck/gstatecheck2 all zero.
pub const R593_466C40_SCAN: u32 = 0x005C_3AD0;
/// `dword_682B80` stick bits: 0 in all five dumps.
pub const R593_466C40_STICK_BITS: u32 = 0;
/// `dword_682BD4[0..6] = 0x7FFF` (others 0) in all five dumps.
pub const R593_466C40_AXIS_NEUTRAL: u32 = 0x7FFF;
/// Player-0 active bindings at 0x81AAC0 (16 dwords, 15 + terminator), all dumps.
pub const R593_466C40_ACTIVE_P0: [u32; 16] = [
    0x007F_0001,
    0x0080_FF01,
    0x017F_0001,
    0x0180_FF01,
    0x0000_0002,
    0x0000_0402,
    0x4E00_3104,
    0x0000_0502,
    0x0000_0202,
    0x0000_0302,
    0x0000_0702,
    0x0000_0602,
    0x5700_1104,
    0x4A00_2404,
    0x4B00_2504,
    0x0000_0000,
];
/// Menu bindings at 0x81AB38 (32 dwords); all five dumps equal input.json.
pub const R593_466C40_MENU: [u32; 32] = [
    0,
    0x0000_0104,
    0x0000_0204,
    0x0000_0304,
    0x0000_0404,
    0,
    0,
    0x0000_5804,
    0x0000_5704,
    0x0000_3D04,
    0,
    0x0000_4104,
    0x0000_3F04,
    0x0000_4004,
    0x0000_0F04,
    0x0000_4E04,
    0x0000_4A04,
    0,
    0x0000_4304,
    0,
    0x0000_4404,
    0x0000_4204,
    0x4200_3004,
    0x0000_0102,
    0,
    0,
    0x2C00_3304,
    0,
    0x2E00_3404,
    0,
    0,
    0,
];
/// Result byte at 0x81AC3B (`unk_81AC38[3]`): 0 in four dumps, 7 in inputlive2.
pub const R593_466C40_RESULT_BYTE_PAIRFINAL: u8 = 0;
pub const R593_466C40_RESULT_BYTE_INPUTLIVE: u8 = 0;
pub const R593_466C40_RESULT_BYTE_INPUTLIVE2: u8 = 7;
pub const R593_466C40_RESULT_BYTE_GSTATECHECK: u8 = 0;
pub const R593_466C40_RESULT_BYTE_GSTATECHECK2: u8 = 0;

/// `sub_466B00` axis evaluator. `axes` is the flat `dword_682BD4` array
/// (33 dwords per device). Threshold bytes: v2 = bits 16..23, v3 = bits 8..15.
pub fn r593_sub_466b00(binding: u32, axes: &[u32]) -> i32 {
    let dev = (binding >> 28) as usize;
    let axis = ((binding << 4) >> 28) as usize; // (16*a1)>>28 = bits 24..27
    let raw = axes.get(33 * dev + axis).copied().unwrap_or(0);
    let v4 = (raw >> 8) as i32;
    let v2 = ((binding >> 16) & 0xFF) as i32;
    let v3 = ((binding >> 8) & 0xFF) as i32;
    if v2 < v3 {
        if v4 < v2 {
            return 0;
        }
        if v4 > v3 {
            return 255;
        }
        if v2 != 0 {
            return 2 * (v4 - v2);
        }
        return v4;
    }
    if v2 <= v3 {
        return 0;
    }
    if v4 < v3 {
        return 255;
    }
    if v4 > v2 {
        return 0;
    }
    if v2 == 255 {
        return 255 - v4;
    }
    2 * (v2 - v4)
}

/// `sub_466C40`: evaluate one binding word against the live input tables.
/// `axes` = dword_682BD4, `buttons` = byte_682BB4, `pov` = dword_682BF8,
/// `scan` = byte_5C3AD0.
pub fn r593_sub_466c40(
    binding: u32,
    scan: &[u8],
    stick_bits: u32,
    axes: &[u32],
    buttons: &[u8],
    pov: &[u32],
) -> u32 {
    let kind = binding & 0xFF;
    if kind == 4 {
        let scan_index = ((binding << 8) >> 16) as usize; // BYTE1 + bits16..23
        if scan.get(scan_index).copied().unwrap_or(0) != 0 {
            return 255;
        }
        if stick_bits != 0 {
            if scan_index == 0x4B && stick_bits & 4 != 0 {
                return 255;
            }
            if scan_index == 0x4D && stick_bits & 8 != 0 {
                return 255;
            }
            if scan_index == 0x48 && stick_bits & 1 != 0 {
                return 255;
            }
            if scan_index == 0x50 && stick_bits & 2 != 0 {
                return 255;
            }
            if scan_index == 0x1C && stick_bits & 0x10 != 0 {
                return 255;
            }
        }
        return 0;
    }
    if kind == 1 {
        if r593_sub_466b00(binding, axes) <= 128 {
            return 0;
        }
        return 255;
    }
    match kind {
        0 => 0,
        2 => {
            let dev = (binding >> 28) as usize;
            let idx = ((binding >> 8) & 0xF) as usize; // (16*a1)>>12
            if buttons.get(132 * dev + idx).copied().unwrap_or(0) != 0 {
                255
            } else {
                0
            }
        }
        3 => {
            let dev = (binding >> 28) as usize;
            let idx = ((binding << 4) >> 24) as usize; // (16*a1)>>24
            let want = (binding << 12) >> 20;
            if pov.get(33 * dev + idx).copied().unwrap_or(0) == want {
                255
            } else {
                0
            }
        }
        5 => r593_sub_466c40(binding, scan, stick_bits, axes, buttons, pov),
        _ => 0,
    }
}

/// The player-0 output byte at 0x81AC3B produced by `sub_4DF090` from the 16
/// active bindings: v21 = 1..9 follows slots 6..14, v22 = bit4/bit5 follows
/// slots 4/5, and `v18[3] = v21 | v22`.
pub fn r593_sub_4df090_player0_byte3(
    active: &[u32; 16],
    scan: &[u8],
    stick_bits: u32,
    axes: &[u32],
    buttons: &[u8],
    pov: &[u32],
) -> u8 {
    let eval = |i: usize| -> u32 {
        let b = active[i];
        if b == 0 {
            0
        } else {
            r593_sub_466c40(b, scan, stick_bits, axes, buttons, pov)
        }
    };
    let mut v21 = 0u8;
    let mut v22 = 0u8;
    if eval(4) != 0 {
        v22 = 16;
    }
    if eval(5) != 0 {
        v22 |= 0x20;
    }
    for slot in 6..15 {
        if eval(slot) != 0 {
            v21 = (slot - 5) as u8;
        }
    }
    v21 | v22
}

/// Full `sub_4DF090` player-0 dword `unk_81AC38` (steer, throttle, brake,
/// byte3) as observed in the dump, for the first 16 active bindings.
pub fn r593_sub_4df090_player0_dword(
    active: &[u32; 16],
    scan: &[u8],
    stick_bits: u32,
    axes: &[u32],
    buttons: &[u8],
    pov: &[u32],
) -> u32 {
    let eval = |i: usize| -> i32 {
        let b = active[i];
        if b == 0 {
            0
        } else {
            r593_sub_466c40(b, scan, stick_bits, axes, buttons, pov) as i32
        }
    };
    let steer = ((eval(1) - eval(0)) >> 1) as u8;
    let throttle = eval(2) as u8;
    let brake = eval(3) as u8;
    let flags = r593_sub_4df090_player0_byte3(active, scan, stick_bits, axes, buttons, pov);
    u32::from_le_bytes([steer, throttle, brake, flags])
}

// ===========================================================================
// 0x004ACA70 — menu node handler: list next-index or plain Enter actions
// ===========================================================================

/// `dword_7C4BEC` (0), `word_82650C` (1) and `dword_82651C` (0) in all dumps.
pub const R593_4ACA70_DWORD_7C4BEC: u32 = 0;
pub const R593_4ACA70_WORD_82650C: u16 = 1;
pub const R593_4ACA70_DWORD_82651C: u32 = 0;

// Round642 observed-state oracle: dialog snapshot 0x68DB34 has 576 populated
// widgets; 124 carry a +28 name, 51 of them have +72 == 0x4ACA70 and six of
// those have the +88 callback 0x4EBFD0. Executing sub_4ACA70 with EAX=node,
// ECX=*(node+28) (the list-name string), EBX=13 advances these index globals.
pub const R642_T2_4ACA70_DIALOG_NODES: u32 = 576;
pub const R642_T2_4ACA70_DIALOG_LIST_NODES: u32 = 51;
pub const R642_T2_4ACA70_DIALOG_CB88: u32 = 0x004E_BFD0;
pub const R642_T2_4ACA70_DIALOG_CB132: u32 = 0x004E_BF10;
pub const R642_T2_4ACA70_DIALOG_LIST_IDX: [usize; 6] = [326, 328, 330, 332, 334, 554];
pub const R642_T2_4ACA70_DIALOG_LIST_NAME: [&str; 6] = [
    "laps",
    "direction",
    "mirrored",
    "night",
    "weather",
    "carlight",
];
pub const R642_T2_4ACA70_DIALOG_INDEX_PTR: [u32; 6] = [
    0x7C4C_E8, 0x7C4C_F0, 0x7C4C_F4, 0x7C4C_F8, 0x7C4C_FC, 0x7C3D34,
];
pub const R642_T2_4ACA70_DIALOG_BEFORE: [i32; 6] = [0, 0, 0, 0, 0, 1];
pub const R642_T2_4ACA70_DIALOG_AFTER: [i32; 6] = [1, 1, 1, 1, 1, 0];
/// `words` up to the zero terminator for the six dialog list widgets.
pub const R642_T2_4ACA70_DIALOG_WORDS: [&[u16]; 6] = [
    &[2641, 2643, 2647],
    &[745, 746],
    &[793, 792],
    &[793, 792],
    &[793, 792],
    &[793, 792],
];
/// Only `direction` (entry 10) has a used table: the binary's `cmp word ptr
/// [eax], 0` reads it as u16 `[1, 1]` (the bytes are `01 00 01 00`).
pub const R642_T2_4ACA70_DIALOG_USED: [Option<&[u16]>; 6] =
    [None, Some(&[1, 1]), None, None, None, None];
/// Pairfinal plain widgets with a non-null +132 callback and the return value
/// observed when the real callback runs on the dumped node.
pub const R642_T2_4ACA70_PLAIN_NODES: [usize; 4] = [2, 3, 15, 98];
pub const R642_T2_4ACA70_PLAIN_CB: [u32; 4] = [0x0049_5810, 0x0049_5210, 0x004E_BF10, 0x004E_BF10];
pub const R642_T2_4ACA70_PLAIN_RET: [i32; 4] = [2, 2, 3, 1];

/// Return value / callback flags of the handler.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R593Aca70Result {
    pub ret: Option<i32>,
    pub called_132: bool,
    pub called_88: bool,
    pub called_word104_hook: bool,
}

/// The do-while index advance of 0x4ACA98..0x4ACB26 (list branch, key 13):
/// increment; wrap to 0 when the new word is 0; if a `used` mask exists and
/// points at a zero u16 keep advancing until old == current.  The binary at
/// 0x4ACB06 compares `word ptr [eax]` (and 0x4ACAE7 compares the words table as
/// u16 too), so the mask is `u16[]`, not a byte array.
/// `list` excludes the zero terminator.
pub fn r593_sub_4aca70_advance(current: &mut i32, list: &[u16], used: Option<&[u16]>) {
    let old = *current;
    loop {
        *current += 1;
        if list.get(*current as usize).copied().unwrap_or(0) == 0 {
            *current = 0;
        }
        let skip = used
            .map(|u| u.get(*current as usize).copied().unwrap_or(0) == 0)
            .unwrap_or(false);
        if !(skip && old != *current) {
            break;
        }
    }
}

/// List branch of `sub_4ACA70` (`*(a1+28) != 0`). Only key 13 advances; the
/// other keys return v6 = 0. `word_104 == 16` triggers sub_4ACC60 and the
/// +132 callback; `old != new && +88 != 0` triggers +88. All live list nodes
/// in pairfinal have word_104 = 0, +88 = 0, +132 = 0; dialog has six list
/// nodes with +88 = 0x4EBFD0 (Round642 oracle below).
pub fn r593_sub_4aca70_list_key(
    key: u16,
    current: &mut i32,
    list: &[u16],
    used: Option<&[u16]>,
    word_104: u16,
    has_132: bool,
    has_88: bool,
) -> R593Aca70Result {
    let mut res = R593Aca70Result::default();
    if key != 13 {
        res.ret = Some(0);
        return res;
    }
    let old = *current;
    r593_sub_4aca70_advance(current, list, used);
    if word_104 == 16 {
        res.called_word104_hook = true;
        if has_132 {
            res.called_132 = true;
        }
    }
    if old != *current && has_88 {
        res.called_88 = true;
    }
    if !res.called_132 {
        res.ret = Some(2);
    }
    res
}

/// Non-list branch of `sub_4ACA70` (`*(a1+28) == 0`). `name` is the string at
/// *(a1+24); sub_47ED80 tokenises it on spaces and compares each token with
/// the literal patterns. `ec` = dword_7C4BEC. With the dump value 0 the
/// "racenow" arm returns 6 immediately.
pub fn r593_sub_4aca70_plain_key(
    key: u16,
    name: Option<&str>,
    has_96: bool,
    has_132: bool,
    ec: u32,
) -> R593Aca70Result {
    let mut res = R593Aca70Result::default();
    if key != 13 {
        res.ret = Some(0);
        return res;
    }
    if has_132 {
        res.called_132 = true;
        return res;
    }
    let has_token = |tok: &str| -> bool {
        name.map(|n| n.split(' ').any(|t| t == tok))
            .unwrap_or(false)
    };
    if has_token("racenow") {
        res.ret = Some(if ec < 2 { 6 } else { 0 });
    } else if has_token("exitprogram") {
        res.ret = Some(10);
    } else if has_96 {
        res.ret = Some(5);
    } else {
        res.ret = Some(3);
    }
    res
}

// ===========================================================================
// 0x0056AD10 — bits-per-sample (8/15/16/24/32) to byte code 120..127
// ===========================================================================

/// `dword_5C3930` = 16 (all five dumps), `byte_5C448D` = 120 = 0x78.
pub const R593_56AD10_BITS: u32 = 16;
pub const R593_56AD10_MAPPED: u8 = 120;
/// `0x5C448C` = 16 right before `0x5C448D` = 120.
pub const R593_56AD10_5C448C: u8 = 16;
pub const R593_56AD10_5C448D: u8 = 120;
/// Two DNIW (`0x57494E44`) format structs: +28 = bits, +29 = mapped code.
pub const R593_56AD10_DNIW_A: u32 = 0x005C_44A8;
pub const R593_56AD10_DNIW_B: u32 = 0x005C_44E0;

/// `sub_56AD10`: exact branch order of asm 0x56AD10..0x56AD7B.
pub fn r593_sub_56ad10(a1: u32) -> i32 {
    if a1 >= 0xF {
        if a1 <= 0xF {
            126
        } else if a1 < 0x18 {
            if a1 == 16 {
                120
            } else {
                0
            }
        } else if a1 > 0x18 {
            if a1 == 32 {
                125
            } else {
                0
            }
        } else {
            127
        }
    } else if a1 < 4 {
        if a1 == 1 {
            121
        } else {
            0
        }
    } else if a1 > 4 {
        if a1 == 8 {
            123
        } else {
            0
        }
    } else {
        122
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn pairfinal() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }
    fn gstate() -> Value {
        serde_json::from_str(include_str!(
            "../../../docs/data/gstate_frame1435_state.json"
        ))
        .unwrap()
    }
    fn s<'a>(v: &'a Value, k: &str) -> &'a Value {
        &v["scalars"][k]
    }

    // ---- sub_46D730 -------------------------------------------------------

    #[test]
    fn r593w3b_46d730_dump_cursor_limits_and_state_match_retail_globals() {
        let p = pairfinal();
        let g = gstate();
        // pairfinal_state.json scalars equal the raw dump dwords.
        assert_eq!(s(&p, "display.screen_width").as_i64().unwrap(), 3840);
        assert_eq!(s(&p, "display.screen_height").as_i64().unwrap(), 2160);
        assert_eq!(s(&p, "input.native_cursor_x").as_i64().unwrap(), 365);
        assert_eq!(s(&p, "input.native_cursor_y").as_i64().unwrap(), 460);
        assert_eq!(s(&p, "input.dinput_device").as_i64().unwrap(), 232302268);
        // gstate_frame1435_state.json is the gstatecheck2 snapshot: same
        // cursor and display bounds, its own device pointer 0x1819BADC.
        assert_eq!(s(&g, "display.screen_width").as_i64().unwrap(), 3840);
        assert_eq!(s(&g, "display.screen_height").as_i64().unwrap(), 2160);
        assert_eq!(s(&g, "input.native_cursor_x").as_i64().unwrap(), 365);
        assert_eq!(s(&g, "input.native_cursor_y").as_i64().unwrap(), 460);
        assert_eq!(s(&g, "input.dinput_device").as_i64().unwrap(), 0x1819_BADC);

        assert_eq!(R593_46D730_X_LO, 0);
        assert_eq!(R593_46D730_Y_LO, 0);
        assert_eq!(R593_46D730_X_HI, 3840);
        assert_eq!(R593_46D730_Y_HI, 2160);
        assert_eq!(R593_46D730_X, 365);
        assert_eq!(R593_46D730_Y, 460);
        assert_eq!(R593_46D730_BUTTONS, 0);
        assert_eq!(R593_46D730_Z, 0);
        const {
            assert!(!R593_46D730_SWAP);
        }
        assert_eq!(R593_46D730_DEVICE, 232302268);
        assert_eq!(R593_46D730_VTABLE, 0x74C4_D050);
        assert_eq!(R593_46D730_GET_DEVICE_DATA, 0x7127_4EB0);
        assert_eq!(R593_46D730_END_CALLBACK, 0x004E_C6F0);
        assert_eq!(R593_46D730_STICKY_ACC, 0);
        assert_eq!(R593_46D730_REPORT_CAP, 32);

        // The dumped state is a fixed point of the success path with an
        // empty report (all five captures hold the same x/y/z/buttons).
        let mut st = R593HidState::pairfinal_dump();
        let fired = r593_sub_46d730(
            &[],
            R593_46D730_SWAP,
            (R593_46D730_X_LO, R593_46D730_X_HI),
            (R593_46D730_Y_LO, R593_46D730_Y_HI),
            &mut st,
        );
        assert!(!fired);
        assert_eq!(st, R593HidState::pairfinal_dump());
        // Callback target ORs the sticky nibble into unk_821B38.
        assert_eq!(r593_sub_4ec6f0_or(R593_46D730_STICKY_ACC, st.buttons), 0);
    }

    #[test]
    fn r593w3b_46d730_dump_bounds_define_axis_clamps() {
        let xr = (R593_46D730_X_LO, R593_46D730_X_HI);
        let yr = (R593_46D730_Y_LO, R593_46D730_Y_HI);

        let mut st = R593HidState::pairfinal_dump();
        assert!(!r593_sub_46d730(&[(0, 100)], false, xr, yr, &mut st));
        assert_eq!((st.x, st.y, st.z), (465, 460, 0));
        assert!(!r593_sub_46d730(&[(4, 100)], false, xr, yr, &mut st));
        assert_eq!((st.x, st.y), (465, 560));
        assert!(!r593_sub_46d730(&[(8, -7)], false, xr, yr, &mut st));
        assert_eq!(st.z, -7);

        // 365 - 1000 < 0 -> x lo; 460 + 3000 > 2160 -> y hi.
        assert!(!r593_sub_46d730(
            &[(0, -1000), (4, 3000)],
            false,
            xr,
            yr,
            &mut st
        ));
        assert_eq!((st.x, st.y), (0, 2160));
        // Exact boundaries stay (>= lo and <= hi) and one past clamps.
        assert!(!r593_sub_46d730(
            &[(0, 3840), (4, -2160)],
            false,
            xr,
            yr,
            &mut st
        ));
        assert_eq!((st.x, st.y), (3840, 0));
        assert!(!r593_sub_46d730(&[(0, 1), (4, 1)], false, xr, yr, &mut st));
        assert_eq!((st.x, st.y), (3840, 1));
        // Back to the dumped cursor after inverse deltas.
        assert!(!r593_sub_46d730(
            &[(0, -3475), (4, 459)],
            false,
            xr,
            yr,
            &mut st
        ));
        assert_eq!((st.x, st.y), (R593_46D730_X, R593_46D730_Y));
    }

    #[test]
    fn r593w3b_46d730_button_toggle_sticky_swap_uses_dump_offsets() {
        // dwOfs 12..15 are DIMOUSE buttons; dump flags: swap 0, buttons 0.
        let xr = (R593_46D730_X_LO, R593_46D730_X_HI);
        let yr = (R593_46D730_Y_LO, R593_46D730_Y_HI);
        let mut st = R593HidState::pairfinal_dump();
        // A non-negative value toggles low bit and sets sticky bit 8.
        assert!(r593_sub_46d730(&[(12, 1)], false, xr, yr, &mut st));
        assert_eq!(st.buttons, 0x0000_0101);
        // Toggle again: low clears, sticky stays => callback still fires.
        assert!(r593_sub_46d730(&[(12, 1)], false, xr, yr, &mut st));
        assert_eq!(st.buttons, 0x0000_0100);
        // Every call clears the old sticky nibble first; a negative low byte
        // only ORs into the low nibble and therefore does not fire.
        assert!(!r593_sub_46d730(&[(12, -1)], false, xr, yr, &mut st));
        assert_eq!(st.buttons, 0x0000_0001);
        // 0x80 as low byte is -128 (signed char test), so negative.
        assert!(!r593_sub_46d730(&[(13, 0x80)], false, xr, yr, &mut st));
        assert_eq!(st.buttons, 0x0000_0003);
        // A positive button toggles low and raises the sticky bit again.
        assert!(r593_sub_46d730(&[(12, 1)], false, xr, yr, &mut st));
        assert_eq!(st.buttons, 0x0000_0102);
        // Every successful call first clears the old sticky nibble: 0xA05 -> 5.
        st.buttons = 0x0000_0A05;
        assert!(!r593_sub_46d730(&[], false, xr, yr, &mut st));
        assert_eq!(st.buttons, 0x0000_0005);
        // swap exchanges 12<->13 and 14<->15 before the bit selection.
        let mut sw = R593HidState::pairfinal_dump();
        assert!(r593_sub_46d730(&[(12, 1)], true, xr, yr, &mut sw));
        assert_eq!(sw.buttons, 0x0000_0202);
        assert!(r593_sub_46d730(&[(14, 1), (15, 1)], true, xr, yr, &mut sw));
        // previous sticky cleared: low = 2 | 8 | 4 = 0xE, high = 0x800 | 0x400.
        assert_eq!(sw.buttons, 0x0000_0C0E);
        // Unknown report offsets are ignored.
        let mut ign = R593HidState::pairfinal_dump();
        assert!(!r593_sub_46d730(
            &[(1, 999), (100, 7)],
            false,
            xr,
            yr,
            &mut ign
        ));
        assert_eq!(ign, R593HidState::pairfinal_dump());
    }

    // ---- sub_54F4E0 -------------------------------------------------------

    #[test]
    fn r593w3b_54f4e0_dump_context_is_unpopulated_so_accept_path_unproven() {
        // Raw dwords read from all five full dumps at &dword_9ED650.
        assert_eq!(R593_54F4E0_CTX, 0x009E_D650);
        assert_eq!(R593_54F4E0_REQUEST, 108);
        assert_eq!(R593_54F4E0_ACCEPT, 450);
        assert_eq!(R593_54F4E0_FIELD_36, 0);
        assert_eq!(R593_54F4E0_FIELD_1072, 0);
        assert_eq!(R593_54F4E0_FIELD_1074, 0);
        assert_eq!(R593_54F4E0_FIELD_1084, 0);
        assert_eq!(R593_54F4E0_FIELD_1088, 0);
        assert_eq!(R593_54F4E0_FIELD_1096, 0);
        assert_eq!(R593_54F4E0_FIELD_1100, 0);
        assert_eq!(R593_54F4E0_FIELD_1121, 1);
        assert_eq!(R593_54F4E0_FIELD_1123, 0);
        assert_eq!(R593_54F4E0_OFF_5C5974, 0x0055_AF80);
        assert_eq!(R593_54F4E0_HWND_PAIRFINAL, 0x0026_0594);
        assert_eq!(R593_54F4E0_HWND_INPUTLIVE2, 0x03AE_074C);

        // Early exit: a1 == 0 or status != 450 returns the 16-bit status and
        // only the initial 108-byte request is written.
        let f = R59354f4e0Flow {
            context_present: false,
            first_status: 450,
            ..Default::default()
        };
        let o = r593_sub_54f4e0(&f);
        assert!(!o.entered);
        assert_eq!(o.requested, 108);
        assert_eq!(o.result, 450);
        let f = R59354f4e0Flow {
            context_present: true,
            first_status: 449,
            ..Default::default()
        };
        let o = r593_sub_54f4e0(&f);
        assert!(!o.entered);
        assert_eq!(o.result, 449);
        assert!(o.calls.is_empty());

        // The accepted path releases the device, then bails with 450 when
        // vtable+96 says it is already acquired.
        let f = R59354f4e0Flow {
            context_present: true,
            first_status: 450,
            self_acquired: true,
            ..Default::default()
        };
        let o = r593_sub_54f4e0(&f);
        assert!(o.entered);
        assert_eq!(o.result, 450);
        assert_eq!(o.calls, vec!["device.release"]);

        // A retained acquisition? -> non-zero second status -> the critical
        // section retry via sub_55BFE0 and the third request (still 108).
        let f = R59354f4e0Flow {
            context_present: true,
            first_status: 450,
            second_status: 0x1,
            retry_status: 0,
            background_flag: true,
            foreground_hook_ok: true,
            window_obj_present: true,
            hook_present: true,
            ..Default::default()
        };
        let o = r593_sub_54f4e0(&f);
        assert_eq!(
            o.calls,
            vec![
                "device.release",
                "leave_cs",
                "sub_55BFE0",
                "enter_cs",
                "SetForegroundWindow",
                "window.vtable24",
                "ctx1096.vtable124",
                "off_5C5974"
            ]
        );
        assert_eq!(o.wrote_word_1072, Some(256));
        assert_eq!(o.wrote_word_1074, Some(0xFFFF));
        assert_eq!(o.result, 0);

        // All gates closed: the dump's device pointers are zero, so the
        // accepted body cannot be observed -> partial.
        let f = R59354f4e0Flow {
            context_present: true,
            first_status: 450,
            ..Default::default()
        };
        let o = r593_sub_54f4e0(&f);
        assert!(o.entered);
        assert_eq!(o.calls, vec!["device.release"]);
    }

    /// Round 647: dump-code observed-state oracle for `sub_54F4E0`.
    ///
    /// 7 dumps x 13 scenarios = 91 executions of each dump's own 374-byte
    /// 0x0054F4E0 body on a scratch copy of the live `0x9ED650` context.
    /// All 7 dumps agreed on every scenario (oracle output
    /// build/recon/round647/y5/oracle_54f4e0.json): request word stays 108,
    /// the first vtable+100 call always has stack `(a2, 0, &word, 1, 0)`,
    /// ctx+0x448 must be non-null before the 450 branch (otherwise the dump
    /// code dereferences null at 0x54F529), and the tail call order is the
    /// one asserted below (LeaveCS -> sub_55BFE0 -> EnterCS, then
    /// SetForegroundWindow only when sub_55B040()==0, then window.vtable24 ->
    /// ctx1096.vtable124 with words 256/0xFFFF, then off_5C5974).
    #[test]
    fn r647_54f4e0_dump_code_oracle_branch_matrix() {
        let base = R59354f4e0Flow {
            context_present: true,
            first_status: 450,
            dev_1096_present: true,
            ..Default::default()
        };
        type Case = (
            &'static str,
            R59354f4e0Flow,
            u16,
            &'static [&'static str],
            Option<u16>,
            Option<u16>,
        );
        let cases: [Case; 13] = [
            (
                "a1_null",
                R59354f4e0Flow {
                    context_present: false,
                    first_status: 450,
                    ..Default::default()
                },
                450,
                &[],
                None,
                None,
            ),
            (
                "early_449",
                R59354f4e0Flow {
                    context_present: true,
                    first_status: 449,
                    ..Default::default()
                },
                449,
                &[],
                None,
                None,
            ),
            (
                "self_acquired",
                R59354f4e0Flow {
                    self_acquired: true,
                    ..base.clone()
                },
                450,
                &["device.release"],
                None,
                None,
            ),
            (
                "success_plain",
                base.clone(),
                0,
                &["device.release"],
                None,
                None,
            ),
            (
                "success_live_ctx",
                R59354f4e0Flow {
                    background_flag: true,
                    foreground_hook_ok: true,
                    hook_present: true,
                    ..base.clone()
                },
                0,
                &["device.release", "SetForegroundWindow", "off_5C5974"],
                None,
                None,
            ),
            (
                "foreground_hook_nonzero",
                R59354f4e0Flow {
                    background_flag: true,
                    hook_present: true,
                    ..base.clone()
                },
                0,
                &["device.release", "off_5C5974"],
                None,
                None,
            ),
            (
                "other_both_freed",
                R59354f4e0Flow {
                    dev_1096_acquired: true,
                    dev_1100_present: true,
                    dev_1100_acquired: true,
                    ..base.clone()
                },
                0,
                &["device.release", "ctx1096.release", "ctx1100.release"],
                None,
                None,
            ),
            (
                "other_not_acquired",
                R59354f4e0Flow {
                    dev_1100_present: true,
                    ..base.clone()
                },
                0,
                &["device.release"],
                None,
                None,
            ),
            (
                "other_same_as_main",
                R59354f4e0Flow {
                    dev_1096_same: true,
                    dev_1096_acquired: true,
                    ..base.clone()
                },
                0,
                &["device.release"],
                None,
                None,
            ),
            (
                "retry_to_success",
                R59354f4e0Flow {
                    second_status: 1,
                    retry_status: 0,
                    window_obj_present: true,
                    background_flag: true,
                    foreground_hook_ok: true,
                    hook_present: true,
                    ..base.clone()
                },
                0,
                &[
                    "device.release",
                    "leave_cs",
                    "sub_55BFE0",
                    "enter_cs",
                    "SetForegroundWindow",
                    "window.vtable24",
                    "ctx1096.vtable124",
                    "off_5C5974",
                ],
                Some(256),
                Some(0xFFFF),
            ),
            (
                "retry_fails",
                R59354f4e0Flow {
                    second_status: 1,
                    retry_status: 5,
                    window_obj_present: true,
                    background_flag: true,
                    foreground_hook_ok: true,
                    hook_present: true,
                    ..base.clone()
                },
                5,
                &["device.release", "leave_cs", "sub_55BFE0", "enter_cs"],
                None,
                None,
            ),
            (
                "window_only",
                R59354f4e0Flow {
                    window_obj_present: true,
                    hook_present: true,
                    ..base.clone()
                },
                0,
                &[
                    "device.release",
                    "window.vtable24",
                    "ctx1096.vtable124",
                    "off_5C5974",
                ],
                Some(256),
                Some(0xFFFF),
            ),
            (
                "hook_absent",
                base.clone(),
                0,
                &["device.release"],
                None,
                None,
            ),
        ];

        for (name, flow, want_result, want_calls, want_1072, want_1074) in cases.iter() {
            let o = r593_sub_54f4e0(flow);
            assert_eq!(o.requested, 108, "{name}");
            assert_eq!(o.result, *want_result, "{name}");
            assert_eq!(o.calls, *want_calls, "{name}");
            assert_eq!(o.wrote_word_1072, *want_1072, "{name}");
            assert_eq!(o.wrote_word_1074, *want_1074, "{name}");
            assert_eq!(
                o.entered,
                !matches!(*name, "a1_null" | "early_449"),
                "{name}"
            );
        }
        assert_eq!(R647_54F4E0_ORACLE_SCENARIOS, cases.len());
        assert_eq!(R647_54F4E0_ORACLE_CTX, 0x1001_C000);
        assert_eq!(R647_54F4E0_ORACLE_OUT, 0x1001_E000);
        assert_eq!(R647_54F4E0_ORACLE_MAIN, 0x1002_A000);
        assert_eq!(R647_54F4E0_ORACLE_DEV_1096, 0x1002_A100);
        assert_eq!(R647_54F4E0_ORACLE_DEV_1100, 0x1002_A200);
        assert_eq!(R647_54F4E0_ORACLE_WINDOW, 0x1002_A300);
        assert_eq!(
            R647_54F4E0_ORACLE_FIRST_CALL,
            [0x1002_A000, 0, 0x1001_E000, 1, 0]
        );
    }

    // ---- sub_49FF10 -------------------------------------------------------

    #[test]
    fn r593w3b_49ff10_dump_strings_decode_to_bathurst_and_22_codes() {
        // 0x5B8560 in pairfinal.full.bin: 8 stored bytes -> "BATHURST".
        let first = r593_decode_stored_code(R593_49FF10_BATHURST_RAW);
        assert_eq!(first, b"BATHURST".to_vec());
        assert_eq!(R593_49FF10_BATHURST_RAW.len(), 8);

        for (raw, &plain) in R593_49FF10_TABLE_RAW
            .iter()
            .zip(R593_49FF10_TABLE_DECODED.iter())
        {
            assert_eq!(r593_decode_stored_code(raw), plain.as_bytes());
        }
        assert_eq!(r593_decode_stored_code(b"JLJ["), b"ACAR".to_vec());
        assert_eq!(r593_decode_stored_code(b"[N\\N]bJ"), b"RESETYA".to_vec());

        // Matcher: uppercase key + 9 equals the stored byte. Completing
        // "BATHURST" raises progress from 0 to 8 and returns true once.
        let mut progress = R593_49FF10_CODE_PROGRESS_ZERO;
        let keys = b"BATHURST";
        for (i, &k) in keys.iter().enumerate() {
            let done = r593_sub_49fe20(k as u32, R593_49FF10_BATHURST_RAW, &mut progress);
            assert_eq!(done, i == keys.len() - 1);
            assert_eq!(progress as usize, i + 1);
        }
        // Lower case is uppercased before comparing.
        let mut progress = 0;
        for &k in b"bathurst" {
            let _ = r593_sub_49fe20(k as u32, R593_49FF10_BATHURST_RAW, &mut progress);
        }
        assert_eq!(progress, 8);
        // Wrong byte resets the progress.
        let mut progress = 3;
        assert!(!r593_sub_49fe20(
            b'X' as u32,
            R593_49FF10_BATHURST_RAW,
            &mut progress
        ));
        assert_eq!(progress, 0);
        // The 22 table matchers start with their first stored byte.
        let mut progress = 0;
        assert!(!r593_sub_49fe20(
            b'A' as u32,
            R593_49FF10_TABLE_RAW[0],
            &mut progress
        ));
        assert_eq!(progress, 1);
    }

    #[test]
    fn r593w3b_49ff10_dump_gate_values_match_outer_gate_and_tr_digits() {
        // All five full dumps: 7C4BEC=0, 7C4BF4=0, 7C4808=0, 7C480C=0,
        // 7C4D30=0, 7C4D34=0, 72B5A4=0, 72B5A8=0, 72B5DC[0..22]=0.
        assert_eq!(R593_49FF10_DWORD_7C4BEC, 0);
        assert_eq!(R593_49FF10_DWORD_7C4BF4, 0);
        assert_eq!(R593_49FF10_DWORD_7C4808, 0);
        assert_eq!(R593_49FF10_DWORD_7C480C, 0);
        assert_eq!(R593_49FF10_DWORD_7C4D30, 0);
        assert_eq!(R593_49FF10_DWORD_7C4D34, 0);
        assert_eq!(R593_49FF10_DWORD_72B5A4, 0);
        assert_eq!(R593_49FF10_DWORD_72B5A8, 0);
        assert_eq!(R593_49FF10_DWORD_7C4810, 0);

        assert!(r593_sub_49ff10_outer_gate(
            R593_49FF10_DWORD_7C4BEC,
            R593_49FF10_DWORD_7C4BF4
        ));
        assert!(!r593_sub_49ff10_outer_gate(2, 0));
        assert!(!r593_sub_49ff10_outer_gate(1, 1));
        assert!(r593_sub_49ff10_outer_gate(1, 3));
        assert!(r593_sub_49ff10_outer_gate(1, 4));

        // dword_7C4808 == 0 means the whole cheat state machine is skipped;
        // the dump therefore holds 0 in 72B5A4/7C4D30/7C4D34.
        assert_eq!(R593_49FF10_DWORD_7C4808, 0);
        // Else arm observed via asm: and byte [7C4D30], 2.
        assert_eq!(r593_sub_49ff10_else_keep_bit1(0xFF), 2);
        assert_eq!(r593_sub_49ff10_else_keep_bit1(0x0D), 0);

        // TR 14 accepted: dword_72B5A8=14 -> dword_7C4D34=14, 7C4D30 |= 2.
        let mut tr = R593CheatTr::default();
        assert_eq!(r593_sub_49ff10_tr(&mut tr, b'T' as u32), None);
        assert_eq!(tr.state, 1);
        assert_eq!(r593_sub_49ff10_tr(&mut tr, b'R' as u32), None);
        assert_eq!(tr.state, 2);
        assert_eq!(r593_sub_49ff10_tr(&mut tr, b'1' as u32), None);
        assert_eq!((tr.state, tr.value), (3, 10));
        assert_eq!(r593_sub_49ff10_tr(&mut tr, b'4' as u32), Some(14));
        assert_eq!((tr.state, tr.value), (0, 14));
        // TR 15 rejected (value > 0xE).
        let mut tr = R593CheatTr::default();
        for k in b"TR15" {
            let r = r593_sub_49ff10_tr(&mut tr, *k as u32);
            if *k == b'T' {
                assert_eq!(r, None);
            }
        }
        assert_eq!(tr.value, 15);
        // TR 07 accepted at 7.
        let mut tr = R593CheatTr::default();
        for k in b"TR0" {
            assert_eq!(r593_sub_49ff10_tr(&mut tr, *k as u32), None);
        }
        assert_eq!((tr.state, tr.value), (3, 0));
        assert_eq!(r593_sub_49ff10_tr(&mut tr, b'7' as u32), Some(7));
        // Mismatch resets.
        let mut tr = R593CheatTr::default();
        let _ = r593_sub_49ff10_tr(&mut tr, b'T' as u32);
        let _ = r593_sub_49ff10_tr(&mut tr, b'X' as u32);
        assert_eq!(tr.state, 0);
    }

    /// Round 647: dump-code observed-state oracle for the 22-code action table.
    ///
    /// 7 dumps x 45 scenarios ran each dump's own 0x0049FF10 with
    /// dword_7C4808 forced to 1 in the Unicorn copy (the live snapshots hold
    /// 0).  `toupper_`, `sub_49FE20` (matcher) and `sub_473450` (map lookup)
    /// ran the dump's own code; the remaining callees were recorders.  Every
    /// scenario matched 7/7 dumps: codes 0..6 set 7C480C and return
    /// 2/3/9/17/19/20 via 0x473450 on 0x5B846C..80 = [0x29,0x2A,0x27,0x14,
    /// 0x24,0x31]; code 7 sets 7C4810=-1 and calls 47F0B0(0..18); codes
    /// 8..12 + 20/21 set 7C4D30 bits [1,4,8,0x10,0x20,0x40,0x80]; in
    /// race_mode 4, 13 runs the 8-call buy chain, 14..17 call 49FDC0 with
    /// 0..3, 18 calls 476B80(1,5000000.0f) and 19 always calls
    /// 4519C0(1,127)+notify.  Idempotence: bit actions skip when the bit is
    /// already set, but code 6 always notifies and returns 2.
    #[test]
    fn r647_49ff10_dump_code_oracle_cheat_table_and_actions() {
        for i in 0..22 {
            assert_eq!(
                r593_decode_stored_code(R593_49FF10_TABLE_RAW[i]),
                R593_49FF10_TABLE_DECODED[i].as_bytes(),
                "decoded code {i}"
            );
        }
        for code in 0..22u32 {
            let mut st = R593CheatCodeState::default();
            let tr = r593_sub_49ff10_apply_code(&mut st, code, 0, 0);
            assert_eq!(
                st.flags_480c, R647_49FF10_ORACLE_480C[code as usize],
                "code {code}"
            );
            assert_eq!(
                st.flags_4d30, R647_49FF10_ORACLE_4D30[code as usize],
                "code {code}"
            );
            assert_eq!(
                st.flag_4810 as u32, R647_49FF10_ORACLE_4810[code as usize],
                "code {code}"
            );
            assert_eq!(
                tr.notify_42e0f0, R647_49FF10_ORACLE_42E0F0[code as usize] as u32,
                "code {code}"
            );
            assert_eq!(
                tr.notify_473d20, R647_49FF10_ORACLE_473D20[code as usize] as u32,
                "code {code}"
            );
            assert_eq!(
                tr.reset_47f0b0.len() as u8,
                R647_49FF10_ORACLE_47F0B0[code as usize],
                "code {code}"
            );
            if code == 7 {
                assert_eq!(tr.reset_47f0b0, (0..19).collect::<Vec<u32>>());
            }
            assert_eq!(tr.ret, R647_49FF10_ORACLE_RET[code as usize], "code {code}");
            let want_v16 = if code <= 5 {
                code + 1
            } else if code == 6 {
                1
            } else {
                0
            };
            assert_eq!(tr.v16, want_v16, "code {code}");
            assert!(tr.pages_49fdc0.is_empty(), "code {code}");
            assert!(!tr.ran_buy_chain, "code {code}");
            assert!(!tr.checked_mode4_race, "code {code}");
            assert_eq!(tr.ran_tiers, code == 19, "code {code}");
            assert_eq!(st.flags_480c & 0x40, 0, "code {code}");
            assert_eq!(st.flags_480c & 0x80, 0, "code {code}");
        }
        assert_eq!(R647_49FF10_ORACLE_4D34, [0; 22]);
        assert_eq!(R647_49FF10_ORACLE_V16_MAP, [2, 3, 9, 17, 19, 20]);
        assert_eq!(
            R647_49FF10_ORACLE_CODES,
            [0x29, 0x2A, 0x27, 0x14, 0x24, 0x31]
        );

        // Idempotence / re-entry observations (oracle code00_already / code06_already).
        let mut st = R593CheatCodeState {
            flags_480c: 0x3f,
            ..Default::default()
        };
        let tr = r593_sub_49ff10_apply_code(&mut st, 0, 0, 0);
        assert_eq!((tr.notify_42e0f0, tr.notify_473d20, tr.ret), (0, 0, 21));
        let mut st = R593CheatCodeState {
            flags_480c: 0x3f,
            ..Default::default()
        };
        let tr = r593_sub_49ff10_apply_code(&mut st, 6, 0, 0);
        assert_eq!((tr.notify_42e0f0, tr.notify_473d20, tr.ret), (1, 1, 2));
        assert_eq!(st.flags_480c, 0x3f);

        // Race-mode 4: actions 13..19 (observed code13_mode4..code19_mode4).
        let mut st = R593CheatCodeState::default();
        let tr = r593_sub_49ff10_apply_code(&mut st, 13, 4, 0);
        assert!(tr.ran_buy_chain);
        assert_eq!((tr.notify_42e0f0, tr.notify_473d20, tr.ret), (1, 0, 21));
        assert_eq!(st, R593CheatCodeState::default());
        for page in 0..4u32 {
            let mut st = R593CheatCodeState::default();
            let tr = r593_sub_49ff10_apply_code(&mut st, 14 + page, 4, 0);
            assert_eq!(tr.pages_49fdc0, vec![page]);
            assert_eq!(
                tr.pages_49fdc0,
                vec![R647_49FF10_ORACLE_PAGES[page as usize]]
            );
            assert_eq!((tr.notify_42e0f0, tr.ret), (0, 21));
        }
        let mut st = R593CheatCodeState::default();
        let tr = r593_sub_49ff10_apply_code(&mut st, 18, 4, 0);
        assert!(tr.checked_mode4_race);
        assert_eq!((tr.notify_42e0f0, tr.ret), (1, 21));
        let mut st = R593CheatCodeState::default();
        let tr = r593_sub_49ff10_apply_code(&mut st, 18, 4, 1);
        assert!(tr.checked_mode4_race);
        assert_eq!((tr.notify_42e0f0, tr.ret), (0, 21));
        let mut st = R593CheatCodeState::default();
        let tr = r593_sub_49ff10_apply_code(&mut st, 19, 4, 0);
        assert!(tr.ran_tiers);
        assert_eq!((tr.notify_42e0f0, tr.ret), (1, 21));
        // Mode 0 disables only 13..18; 19 always notifies.
        for code in 13..=18u32 {
            let mut st = R593CheatCodeState::default();
            let tr = r593_sub_49ff10_apply_code(&mut st, code, 0, 0);
            assert_eq!((tr.notify_42e0f0, tr.ret), (0, 21), "mode0 code {code}");
            assert!(tr.pages_49fdc0.is_empty() && !tr.ran_buy_chain);
            assert!(!tr.checked_mode4_race);
        }
        let mut st = R593CheatCodeState::default();
        let tr = r593_sub_49ff10_apply_code(&mut st, 19, 0, 0);
        assert!(tr.ran_tiers);
        assert_eq!(tr.notify_42e0f0, 1);
        assert_eq!(
            R647_49FF10_ORACLE_BUY_CHAIN,
            ["451890", "472920", "452170", "473180", "473250", "451320", "4509d0", "42e0f0"]
        );
        assert_eq!(R647_49FF10_ORACLE_SCENARIOS, 45);

        // TR digits against the oracle (state/value after each sequence).
        let mut tr = R593CheatTr::default();
        let mut got = None;
        for k in b"TR14" {
            got = r593_sub_49ff10_tr(&mut tr, *k as u32);
        }
        assert_eq!(got, Some(14));
        assert_eq!((tr.state, tr.value), (0, 14));
        let mut tr = R593CheatTr::default();
        let mut got = None;
        for k in b"TR15" {
            got = r593_sub_49ff10_tr(&mut tr, *k as u32);
        }
        assert_eq!(got, None);
        assert_eq!((tr.state, tr.value), (0, 15));
        let mut tr = R593CheatTr::default();
        let mut got = None;
        for k in b"TXTR14" {
            got = r593_sub_49ff10_tr(&mut tr, *k as u32);
        }
        assert_eq!(got, Some(14));
        assert_eq!((tr.state, tr.value), (0, 14));
        // The observed inputs from the TR tests (1/4 chars) and outer gate:
        assert!(r593_sub_49ff10_outer_gate(0, 4));
        assert!(!r593_sub_49ff10_outer_gate(2, 0));
        assert!(!r593_sub_49ff10_outer_gate(0, 1));

        // BATHURST matcher: real dump code leaves progress 8 after the 8th
        // char (upper and lower case both match); oracle 480C=1, 473D20=1.
        for keyed in [b"BATHURST".as_slice(), b"bathurst".as_slice()] {
            let mut progress = 0u32;
            let mut done = false;
            for &k in keyed {
                done = r593_sub_49fe20(k as u32, R593_49FF10_BATHURST_RAW, &mut progress);
            }
            assert!(done, "bathurst progress {progress}");
            assert_eq!(progress, 8);
        }

        // Cross-progress from the live matcher loop: typing ACAR leaves the
        // same leftover progress entries as oracle code00
        // [4,0,0,0,0,0,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1].
        let mut prog = [0u32; 22];
        for k in b"ACAR" {
            for i in 0..22 {
                r593_sub_49fe20(*k as u32, R593_49FF10_TABLE_RAW[i], &mut prog[i]);
            }
        }
        assert_eq!(prog[0], 4);
        assert_eq!(prog[6], 3);
        assert_eq!(prog[21], 1);
        assert_eq!(
            prog,
            [4, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
        );
        // ...and typing BCAR leaves [0,4,0,0,0,0,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1].
        let mut prog = [0u32; 22];
        for k in b"BCAR" {
            for i in 0..22 {
                r593_sub_49fe20(*k as u32, R593_49FF10_TABLE_RAW[i], &mut prog[i]);
            }
        }
        assert_eq!(
            prog,
            [0, 4, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
        );
    }

    // ---- sub_466C40 -------------------------------------------------------

    fn dump_input_tables() -> (Vec<u32>, Vec<u8>, Vec<u32>) {
        let mut axes = vec![0u32; 16 * 33];
        for a in axes.iter_mut().take(6) {
            *a = R593_466C40_AXIS_NEUTRAL;
        }
        let buttons = vec![0u8; 16 * 132];
        let pov = vec![0u32; 16 * 33];
        (axes, buttons, pov)
    }

    #[test]
    fn r593w3b_466c40_dump_bindings_evaluate_to_observed_player_bytes() {
        let (axes, buttons, pov) = dump_input_tables();
        assert_eq!(R593_466C40_STICK_BITS, 0);
        assert_eq!(
            R593_466C40_KIND_TABLE,
            [
                0x0046_6D30,
                0x0046_6B00,
                0x0046_6A70,
                0x0046_6AB0,
                0x0046_6C00,
                0x0046_6C40
            ]
        );
        // pairfinal: keyboard scan array is completely zero.
        let zero = [0u8; 128];
        let expect_zero_active = r593_sub_4df090_player0_dword(
            &R593_466C40_ACTIVE_P0,
            &zero,
            R593_466C40_STICK_BITS,
            &axes,
            &buttons,
            &pov,
        );
        assert_eq!(expect_zero_active, 0);
        assert_eq!(expect_zero_active, R593_466C40_RESULT_BYTE_PAIRFINAL as u32);
        for (i, &b) in R593_466C40_ACTIVE_P0.iter().enumerate() {
            assert_eq!(
                r593_sub_466c40(b, &zero, 0, &axes, &buttons, &pov),
                0,
                "pairfinal active[{i}] = {b:#x}"
            );
        }
        for (i, &b) in R593_466C40_MENU.iter().enumerate() {
            assert_eq!(
                r593_sub_466c40(b, &zero, 0, &axes, &buttons, &pov),
                0,
                "pairfinal menu[{i}] = {b:#x}"
            );
        }

        // inputlive: scan[0]=1 (WM_KEYDOWN with scancode 0 in that capture);
        // no active/menu binding uses scan index 0 -> byte3 stays 0.
        let mut scan = [0u8; 128];
        scan[0] = 1;
        let got = r593_sub_4df090_player0_dword(
            &R593_466C40_ACTIVE_P0,
            &scan,
            R593_466C40_STICK_BITS,
            &axes,
            &buttons,
            &pov,
        );
        assert_eq!(got, 0);
        assert_eq!(got, R593_466C40_RESULT_BYTE_INPUTLIVE as u32);

        // inputlive2: scan[0x11]=1 (W). Active slot 12 = 0x57001104 is the W
        // binding -> evaluator returns 255 -> v21=7 -> dword 0x07000000 at
        // 0x81AC38, exactly the dump's 0x81AC3B=7.
        let mut scan_w = [0u8; 128];
        scan_w[0x11] = 1;
        let got = r593_sub_4df090_player0_dword(
            &R593_466C40_ACTIVE_P0,
            &scan_w,
            R593_466C40_STICK_BITS,
            &axes,
            &buttons,
            &pov,
        );
        assert_eq!(got, 0x0700_0000);
        assert_eq!(got.to_le_bytes()[3], R593_466C40_RESULT_BYTE_INPUTLIVE2);
        assert_eq!(R593_466C40_ACTIVE_P0[12], 0x5700_1104);
        assert_eq!(
            r593_sub_466c40(0x5700_1104, &scan_w, 0, &axes, &buttons, &pov),
            255
        );
        assert_eq!(
            r593_sub_4df090_player0_byte3(
                &R593_466C40_ACTIVE_P0,
                &scan_w,
                0,
                &axes,
                &buttons,
                &pov
            ),
            7
        );
        // No other active binding fires.
        let others: Vec<_> = R593_466C40_ACTIVE_P0
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != 12)
            .filter(|(_, &b)| r593_sub_466c40(b, &scan_w, 0, &axes, &buttons, &pov) != 0)
            .map(|(i, _)| i)
            .collect();
        assert!(
            others.is_empty(),
            "unexpected inputlive2 bindings {others:?}"
        );
        // No menu binding fires on W either.
        assert!(R593_466C40_MENU
            .iter()
            .all(|&b| r593_sub_466c40(b, &scan_w, 0, &axes, &buttons, &pov) == 0));
    }

    #[test]
    fn r593w3b_466c40_kind4_stick_fallback_and_kind1_axes_match_dump_tables() {
        let (mut axes, buttons, pov) = dump_input_tables();
        let zero = [0u8; 128];
        // 0x104 is kind 4, scan index 1 (DIK_ESCAPE-ish menu entry). With
        // scan[1]=1 it evaluates 255; with the dumped all-zero scan -> 0.
        assert_eq!(
            r593_sub_466c40(0x0000_0104, &zero, 0, &axes, &buttons, &pov),
            0
        );
        let mut scan = [0u8; 128];
        scan[1] = 1;
        assert_eq!(
            r593_sub_466c40(0x0000_0104, &scan, 0, &axes, &buttons, &pov),
            255
        );

        // Stick-bit fallback (dword_682B80, 0 in dumps): scan 0x48=Up maps to
        // bit 1, 0x4B=Left to 4, 0x4D=Right to 8, 0x50=Down to 2, 0x1C Enter
        // to 0x10. Synthetic bindings exercise the branch; dump bits are 0.
        let up = 0x0000_4804u32;
        assert_eq!(r593_sub_466c40(up, &zero, 0, &axes, &buttons, &pov), 0);
        assert_eq!(r593_sub_466c40(up, &zero, 1, &axes, &buttons, &pov), 255);
        assert_eq!(
            r593_sub_466c40(0x0000_4B04, &zero, 4, &axes, &buttons, &pov),
            255
        );
        assert_eq!(
            r593_sub_466c40(0x0000_4D04, &zero, 8, &axes, &buttons, &pov),
            255
        );
        assert_eq!(
            r593_sub_466c40(0x0000_5004, &zero, 2, &axes, &buttons, &pov),
            255
        );
        assert_eq!(
            r593_sub_466c40(0x0000_1C04, &zero, 0x10, &axes, &buttons, &pov),
            255
        );

        // Axis evaluator with the dump's neutral 0x7FFF (=127 after >>8):
        // 0x7F0001 (v2=127,v3=0) -> 0; 0x80FF01 (v2=128,v3=255) -> 0.
        assert_eq!(r593_sub_466b00(0x007F_0001, &axes), 0);
        assert_eq!(r593_sub_466b00(0x0080_FF01, &axes), 0);
        assert_eq!(
            r593_sub_466c40(0x007F_0001, &zero, 0, &axes, &buttons, &pov),
            0
        );
        assert_eq!(
            r593_sub_466c40(0x0080_FF01, &zero, 0, &axes, &buttons, &pov),
            0
        );
        // Moving the axis to 0 makes the inverted range 0x7F0001 produce
        // 2*(127-0)=254 -> >128 -> the binding evaluator returns 255.
        axes[0] = 0;
        assert_eq!(r593_sub_466b00(0x007F_0001, &axes), 254);
        assert_eq!(
            r593_sub_466c40(0x007F_0001, &zero, 0, &axes, &buttons, &pov),
            255
        );
        // Normal range at full scale: 2*(255-128)=254.
        axes[0] = 0xFFFF;
        assert_eq!(r593_sub_466b00(0x0080_FF01, &axes), 254);
        assert_eq!(r593_sub_466b00(0x007F_0001, &axes), 0);

        // kind 2 button uses byte_682BB4[132*dev + bits8..11]; the only
        // dump button binding 0x00000002 is device 0, button 0.
        let mut btns = buttons.clone();
        assert_eq!(
            r593_sub_466c40(0x0000_0002, &zero, 0, &axes, &buttons, &pov),
            0
        );
        btns[0] = 1;
        assert_eq!(
            r593_sub_466c40(0x0000_0002, &zero, 0, &axes, &btns, &pov),
            255
        );
        // kind 3 POV: expected value in bits 8..19 equals dword_682BF8[...].
        let mut p = vec![0u32; 16 * 33];
        assert_eq!(
            r593_sub_466c40(0x0000_0003, &zero, 0, &axes, &btns, &p),
            255
        );
        p[0] = 1;
        assert_eq!(r593_sub_466c40(0x0000_0003, &zero, 0, &axes, &btns, &p), 0);
        assert_eq!(
            r593_sub_466c40(0x0000_0103, &zero, 0, &axes, &btns, &p),
            255
        );
    }

    // ---- sub_4ACA70 -------------------------------------------------------

    #[test]
    fn r593w3b_4aca70_dump_list_indices_advance_like_retail() {
        // Each tuple: list name, node VA, index-global VA, dump index,
        // word array VA, words (without the zero terminator).
        // pairfinal.full.bin; identical list indices across all five dumps.
        type ListCase = (&'static str, u32, u32, i32, u32, &'static [u16]);
        let cases: [ListCase; 5] = [
            ("musictype", 0x68F22C, 0x7C3CE4, 0, 0x5B4650, &[672, 673]),
            ("widescreen", 0x6906F4, 0x7C3D5C, 1, 0x5B4490, &[793, 792]),
            ("foglist", 0x6912FC, 0x7C3D30, 1, 0x5B447C, &[793, 792, 444]),
            (
                "hudDamageList",
                0x691F04,
                0x728B38,
                0,
                0x5B45C0,
                &[793, 267, 268, 266],
            ),
            ("dzjoylist", 0x693A5C, 0x72672C, 0, 0x68C450, &[]),
        ];
        let expected_after = [1, 0, 2, 1, 0];
        for (i, (name, node, curp, cur, arr, words)) in cases.iter().enumerate() {
            let _ = (name, node, curp, arr); // VA citations in the test name.
            let mut current = *cur;
            let res = r593_sub_4aca70_list_key(13, &mut current, words, None, 0, false, false);
            assert_eq!(res.ret, Some(2), "{name}");
            assert_eq!(current, expected_after[i], "{name}");
            assert!(!res.called_88 && !res.called_132 && !res.called_word104_hook);
        }
        // The empty word array + used mask [1,0,...] leaves index 0 and still
        // returns 2 (v6=2 is set before the do-while).
        let used = [1u16, 0, 0, 0];
        let mut cur = 0;
        let res = r593_sub_4aca70_list_key(13, &mut cur, &[], Some(&used), 0, false, false);
        assert_eq!(cur, 0);
        assert_eq!(res.ret, Some(2));

        // used-mask skip: 0 -> 1 (used 0) -> 2 (used != 0).
        let mut cur = 0;
        r593_sub_4aca70_advance(&mut cur, &[10, 20, 30], Some(&[1, 0, 1]));
        assert_eq!(cur, 2);
        // Wrap-around: index 2 -> 0 on a 3-word list.
        let mut cur = 2;
        r593_sub_4aca70_advance(&mut cur, &[10, 20, 30], None);
        assert_eq!(cur, 0);
        // key != 13 never touches the index and returns 0.
        let mut cur = 1;
        let res = r593_sub_4aca70_list_key(27, &mut cur, &[10, 20, 30], None, 0, false, false);
        assert_eq!(cur, 1);
        assert_eq!(res.ret, Some(0));
        // word_104=16 triggers the sub_4ACC60 hook; +132 would replace v6.
        let mut cur = 0;
        let res = r593_sub_4aca70_list_key(13, &mut cur, &[10, 20], None, 16, false, true);
        assert!(res.called_word104_hook);
        assert!(res.called_88);
        assert_eq!(res.ret, Some(2));
        let mut cur = 0;
        let res = r593_sub_4aca70_list_key(13, &mut cur, &[10, 20], None, 16, true, false);
        assert!(res.called_132);
        assert_eq!(res.ret, None);
    }

    #[test]
    fn r593w3b_4aca70_dump_node_names_and_callbacks_match_plain_branch() {
        // Node fields at 0x68DB34 + 280*i, pairfinal.full.bin:
        //  i  VA         name(+24)              +96        +132       +88
        //  0 68DB34 "pstitle"                   2          0          0x729D78
        //  1 68DC4C "PSE_CONTINUE escape"       0          0          0
        //  2 68DD64 "PSE_RESTARTBUTTON"         0          0x495810   0
        //  3 68DE7C "PSE_QUITBUTTON"            0          0x495210   0
        //  5 68E0AC "PS_CONTROLS"               0x716758   0          0
        // 11 68E73C "SAVE_REPLAY"               0          0          0
        assert_eq!(
            r593_sub_4aca70_plain_key(13, Some("pstitle"), true, false, 0).ret,
            Some(5)
        );
        assert_eq!(
            r593_sub_4aca70_plain_key(13, Some("PSE_CONTINUE escape"), false, false, 0).ret,
            Some(3)
        );
        assert_eq!(
            r593_sub_4aca70_plain_key(13, Some("PS_CONTROLS"), true, false, 0).ret,
            Some(5)
        );
        assert_eq!(
            r593_sub_4aca70_plain_key(13, Some("SAVE_REPLAY"), false, false, 0).ret,
            Some(3)
        );
        let c = r593_sub_4aca70_plain_key(13, Some("PSE_RESTARTBUTTON"), false, true, 0);
        assert!(c.called_132 && c.ret.is_none());
        let c = r593_sub_4aca70_plain_key(13, Some("PSE_QUITBUTTON"), false, true, 0);
        assert!(c.called_132 && c.ret.is_none());
        // Non-Enter: always 0.
        assert_eq!(
            r593_sub_4aca70_plain_key(27, Some("pstitle"), true, false, 0).ret,
            Some(0)
        );
        // Literal tokens compared by sub_47ED80 (space-delimited); with the
        // dump dword_7C4BEC=0 the "racenow" arm returns 6, "exitprogram" 10.
        assert_eq!(
            r593_sub_4aca70_plain_key(13, Some("MENU racenow item"), false, false, 0).ret,
            Some(6)
        );
        assert_eq!(
            r593_sub_4aca70_plain_key(13, Some("exitprogram"), false, false, 0).ret,
            Some(10)
        );
        assert_eq!(
            r593_sub_4aca70_plain_key(13, Some("racenowish"), false, false, 0).ret,
            Some(3)
        );
        assert_eq!(
            r593_sub_4aca70_plain_key(13, None, true, false, 0).ret,
            Some(5)
        );
    }

    #[test]
    fn r642_t2_4aca70_live_dialog_list_and_plain_callbacks_oracle() {
        // Dialog snapshot: 576 populated widgets at 0x68DB34 (stride 280);
        // 124 have a +28 list name, 51 of those have +72 == 0x4ACA70 and
        // six carry the +88 callback 0x4EBFD0 (plus +132 == 0x4EBF10).
        assert_eq!(R642_T2_4ACA70_DIALOG_NODES, 576);
        assert_eq!(R642_T2_4ACA70_DIALOG_LIST_NODES, 51);
        assert_eq!(R642_T2_4ACA70_DIALOG_CB88, 0x004E_BFD0);
        assert_eq!(R642_T2_4ACA70_DIALOG_CB132, 0x004E_BF10);
        // Unicorn oracle on the dumped body + dump memory, EAX=node,
        // ECX=*(node+28) (list-name string held by the widget), EBX=13:
        // every call returned 2, invoked 0x4EBFD0 exactly once and advanced
        // the named index global as listed below.
        for i in 0..6 {
            assert_eq!(
                R642_T2_4ACA70_DIALOG_LIST_NAME[i],
                [
                    "laps",
                    "direction",
                    "mirrored",
                    "night",
                    "weather",
                    "carlight"
                ][i]
            );
            assert_eq!(
                R642_T2_4ACA70_DIALOG_INDEX_PTR[i],
                [0x7C4C_E8, 0x7C4C_F0, 0x7C4C_F4, 0x7C4C_F8, 0x7C4C_FC, 0x7C3D34][i]
            );
            let mut cur = R642_T2_4ACA70_DIALOG_BEFORE[i];
            let res = r593_sub_4aca70_list_key(
                13,
                &mut cur,
                R642_T2_4ACA70_DIALOG_WORDS[i],
                R642_T2_4ACA70_DIALOG_USED[i],
                0,
                true,
                true,
            );
            assert_eq!(
                cur, R642_T2_4ACA70_DIALOG_AFTER[i],
                "dialog node {}",
                R642_T2_4ACA70_DIALOG_LIST_IDX[i]
            );
            assert_eq!(res.ret, Some(2));
            assert!(res.called_88);
            assert!(!res.called_132);
            assert!(!res.called_word104_hook);
        }
        // The used mask is u16[]: "direction" bytes `01 00 01 00` are [1, 1],
        // so index 0 -> 1. Treating them as bytes would misread [1, 0, 1]
        // and wrap the index back to 0.
        let mut cur = 0;
        r593_sub_4aca70_advance(&mut cur, &[745, 746], Some(&[1, 1]));
        assert_eq!(cur, 1);
        assert_eq!(R642_T2_4ACA70_DIALOG_USED[1], Some(&[1u16, 1][..]));

        // Pairfinal plain widgets (*(node+28) == 0) with a real +132
        // callback: the callbacks themselves returned 2,2,3,1 in the oracle.
        assert_eq!(R642_T2_4ACA70_PLAIN_NODES, [2, 3, 15, 98]);
        assert_eq!(
            R642_T2_4ACA70_PLAIN_CB,
            [0x0049_5810, 0x0049_5210, 0x004E_BF10, 0x004E_BF10]
        );
        assert_eq!(R642_T2_4ACA70_PLAIN_RET, [2, 2, 3, 1]);
        for i in 0..4 {
            let res = r593_sub_4aca70_plain_key(13, None, false, true, 0);
            assert!(res.called_132 && res.ret.is_none());
            assert_eq!(R642_T2_4ACA70_PLAIN_RET[i], [2, 2, 3, 1][i]);
        }
    }

    // ---- sub_56AD10 -------------------------------------------------------

    #[test]
    fn r593w3b_56ad10_dump_format_word_and_two_dniw_structs_use_16_to_120() {
        // All five full dumps:
        //   0x5C3930 = 16, 0x5C448C = 16, 0x5C448D = 120,
        //   0x5C44A8 + 28/29 = 16/120, 0x5C44E0 + 28/29 = 16/120.
        assert_eq!(R593_56AD10_BITS, 16);
        assert_eq!(R593_56AD10_MAPPED, 120);
        assert_eq!(R593_56AD10_5C448C, 16);
        assert_eq!(R593_56AD10_5C448D, 120);
        assert_eq!(R593_56AD10_DNIW_A + 28, 0x005C_44C4);
        assert_eq!(R593_56AD10_DNIW_B + 28, 0x005C_44FC);
        assert_eq!(r593_sub_56ad10(R593_56AD10_BITS), R593_56AD10_MAPPED as i32);
        assert_eq!(r593_sub_56ad10(16), 120);
    }

    #[test]
    fn r593w3b_56ad10_full_branch_table_matches_decompile() {
        let cases: [(u32, i32); 32] = [
            (0, 0),
            (1, 121),
            (2, 0),
            (3, 0),
            (4, 122),
            (5, 0),
            (6, 0),
            (7, 0),
            (8, 123),
            (9, 0),
            (10, 0),
            (11, 0),
            (12, 0),
            (13, 0),
            (14, 0),
            (15, 126),
            (16, 120),
            (17, 0),
            (18, 0),
            (19, 0),
            (20, 0),
            (21, 0),
            (22, 0),
            (23, 0),
            (24, 127),
            (25, 0),
            (26, 0),
            (27, 0),
            (28, 0),
            (29, 0),
            (30, 0),
            (31, 0),
        ];
        for (input, want) in cases {
            assert_eq!(r593_sub_56ad10(input), want, "input {input}");
        }
        assert_eq!(r593_sub_56ad10(32), 125);
        assert_eq!(r593_sub_56ad10(33), 0);
        assert_eq!(r593_sub_56ad10(u32::MAX), 0);
        // The three live observation pairs all use the same mapping.
        assert_eq!(r593_sub_56ad10(16), 120);
    }
}
