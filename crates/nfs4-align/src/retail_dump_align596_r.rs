//! Round 596 Batch R -- dump-numeric alignment of eight high-caller helpers.
//!
//! Evidence is limited to Hex-Rays decompilation
//! (`re/decompiled/all/...`), the matching x86-32 disassembly of
//! `re/ida/bin/nfs4.exe` (image base `0x400000`), the five read-only
//! full-process dumps `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,
//! inputlive2}.full.bin`, and `docs/data/pairfinal_state.json`.  No reference
//! image, MAE or SSIM input is used.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_481FF0` | verified | `dword_89A34C` text table bases `0x05BA1A20 / 0x03211A20 / 0x032C1A20 / 0x03231A20 / 0x03211A20`; the five caller ids `0x409/0x216/0x346/0x24c/0x2f9` resolve through the identical offsets `0x6A11/0x534D/0x5FAD/0x55DF/0x5C23` to `"Switching Audio Modes" / "Connecting..." / "Connection Lost" / "Load failed" / "failed to connect"`; init tuple `(1, &0x726BC4, 1, 550, 0)` from asm `ECX=1, EDX=0x726BC4, EBX=0x226, EAX=1, push 0` |
//! | `sub_517980` | verified | selector `0x8ADBF4=1, 0x8ADBF8=0` in all five dumps -> `sub_4EC880(0)` writes `(0,1)`; dialog transients `0x726BF4/0x726C18/0x726C10/0x726C14 = 0` and `0x726C9C = 255`; input state `vKey=13, secondary=13, tick=4066` takes the Enter drain branch (`sub_49EA40(1) == 0`) so the loop body runs zero times; timer table `0x9E7064[0..3]` = `(0x5804A0,1,0xFE1)/(0x553C90,4,0xFE4)/(0x54A068,0,0xFE0)` with `0x5C3AB8=0xFE0`, `0x9E6D50=0xFE3` fires slots 0/2 (all five dumps differ, see table below) |
//! | `sub_488FB0` | verified | caller objects reached by `sub_505700`: `0x6D752C` count `+132=3`, `0x6D70CC` count 2, `0x6D6E9C/0x6D6D84/0x6D6B54` count 0; sibling objects `0x6D72FC`/`0x6D6C6C` count 0 with `+100=1`; model drains N times with index 0 and clears the word to 0, returns 1 |
//! | `sub_4EC950` | verified | `dword_821B34 = 460` (cursor y, == `input.native_cursor_y`), `dword_821B30 = 365`; dialog row tops from `0x726CA0` = `187/217/247/277/307`; pitch constants from asm/callers `16` and `0x5B37E8 = 20`; boundary `top=460 -> 0`, `top=461 -> -1`, `top=443 -> 1` |
//! | `sub_51A360` | verified | four dumped records `0x8539D0/0x853A10/0x853A30/0x853A90` fields `[4],[5],[7],[6]` forwarded as `(x,y,height,width)`; `0x853A10` -> `(0,120,3840,1920)` equals `0x853A00..0C` in 4 dumps; `0x853A90` -> `(0,0,3840,2160)` equals `gstatecheck2`'s `0x853A00..0C`; `0x8539F8=3840`, `0x8539FC=2160` |
//! | `sub_492760` | verified | `0x72939C=0x68C870` header (`+22=89,+24=0,+26=100,+34=0,+36=0`), 13 active `0x68DB34` records, `(word@+14>>16)=0` for all -> 10 callbacks (indices 0..8,11); `0x726C10=0` gate -> `sub_484CB0` skipped; `0x8287C0=8` -> `sub_5344E0` branch; `0x8AA5BC=1933` +2 <= `0x9E6D54=4066` -> zero spins, new `0x8AA5BC=4066`; `0x7274F4=0`; `0x5C2EB4=0x3F7FFF00`, `0x5C2EB8=0x37800080` |
//! | `sub_4BC840` | verified | six dialog widgets `0x5B7654..0x5B76E0` -> `0x694894..0x694E0C`, type dword `+0=20`, callback `+0x88 = 0x4EC040` in all five dumps; `sub_4EBC00` type-20 branch writes `sub_4EC040` at `+136`; `sub_4A8690`/`sub_4B9390` call `*(fn**)(obj+136)` |
//! | `sub_549CC4` | verified | `0x9E6FC4[0..32]` = slot-0 pointer `0x0536E760 / 0x029DE760 / 0x02A8E760 / 0x029FE760 / 0x029DE760` and zeros at 1..31; `byte_9EF370=1`, `dword_9EF374=0x100`; slot-0 object `+0x16=1`, `+8=1255` (1288 in gstatecheck2) |
//!
//! Python re-reader: `build/recon/agent_round596/batch_r/verify_dump_align596_r.py`.
//! The unit tests inline the dump-observed words; the sparse full-process
//! dumps are not part of the repository/CI.

#![allow(dead_code)]

use crate::retail_dump_align592_d::{r592_clip_rect, R592Clip};

/// The five read-only full-process captures, in the order used by the
/// per-dump constant arrays below.
pub const R596_DUMP_NAMES: [&str; 5] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
];

// ===========================================================================
// 1. sub_481FF0 @ 0x00481FF0 -- engine message-box init from a text-table id
// ===========================================================================
//
// asm 0x481FF0..0x482027 (EAX is the only input, despite Hex-Rays printing
// `__thiscall`; the prologue saves EAX at [ebp-4] and reloads it for the
// call):
//   EAX = text id -> sub_530080(id) -> dword_726BC4 = result
//   ECX=1, EDX=&dword_726BC4, EBX=0x226 (550), EAX=1, push 0
//   -> sub_481E40(1, &dword_726BC4, 1, 550, 0)
//
// sub_530080 @ 0x530080 (`cmp [ebp-0xc],0x959; jl` = id < 2393) resolves
// `base + *(u32*)(base + 4*id)` with base = dword_89A34C; ids >= 2393 go to
// the non-table dispatcher sub_52FF20 (not modelled).
//
// The five dumps all have dword_89A34C != 0 and the same relative offsets
// for the ids pushed by the 14 direct call sites:
//   id 0x409 @0x4710FE -> "Switching Audio Modes"
//   id 0x216 @0x47C927, @0x47CFB2 -> "Connecting..."
//   id 0x346 @0x47D71C -> "Connection Lost"
//   id 0x24C @0x497D4C -> "Load failed"
//   id 0x2F9 @0x4F1B92/@0x4F1C06/@0x4F1CE5/@0x4F1D5F/@0x4F1DA5/
//            @0x4F1E0D/@0x4F1EC3/@0x4F1F53/@0x51B439 -> "failed to connect"
//
// In every dump `dword_726BC4 = 0` and the retained post-close dialog state is
//   d726c20=1, d726c24=0x72B6A4 (slot -> 0x5BA799E "Select race type:"), d726c14=0,
//   b726c10=0, d726d00=0, d726d04=0, b726d08=0, d726c18=0,
//   d726cf8=0x72B6BC ("Race one track with assists on or off."),
//   flt_726c50 bits 0x42FF0000 (127.5).
// i.e. the captured state is AFTER the dialog was closed by `sub_484B80`,
// not the transient state written by `sub_481FF0`; the init constants are
// therefore taken from the disassembly and the text ids from the dumped table.

/// `dword_89A34C`, the loaded text-table base.
pub const R596_481FF0_TEXT_TABLE_PTR_VA: u32 = 0x0089_A34C;
/// `cmp [ebp-0xc], 0x959` = the table-path limit of `sub_530080`.
pub const R596_481FF0_TABLE_LIMIT: u32 = 2393;
/// `dword_726BC4` -- receives the resolved text pointer before the init call.
pub const R596_481FF0_MSG_SLOT_VA: u32 = 0x0072_6BC4;
/// `mov ebx, 0x226` = the 550-ms argument of `sub_481E40`.
pub const R596_481FF0_TIMER_MS: i32 = 550;
pub const R596_481FF0_INIT_MODE: u32 = 1;
pub const R596_481FF0_INIT_ARG3: u8 = 1;
pub const R596_481FF0_INIT_ARG5: u32 = 0;

/// `dword_89A34C` in pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2.
pub const R596_481FF0_TABLE_BASES: [u32; 5] = [
    0x05BA_1A20,
    0x0321_1A20,
    0x032C_1A20,
    0x0323_1A20,
    0x0321_1A20,
];
/// The five distinct ids pushed by the 14 direct callers.
pub const R596_481FF0_CALL_INDEXES: [u32; 5] = [0x409, 0x216, 0x346, 0x24C, 0x2F9];
pub const R596_481FF0_CALL_OFFSETS: [u32; 5] = [0x6A11, 0x534D, 0x5FAD, 0x55DF, 0x5C23];
pub const R596_481FF0_CALL_TEXTS: [&str; 5] = [
    "Switching Audio Modes",
    "Connecting...",
    "Connection Lost",
    "Load failed",
    "failed to connect",
];
/// Number of direct call sites per index (asm scan of the `.code` section).
pub const R596_481FF0_CALLSITE_COUNTS: [u32; 5] = [1, 2, 1, 1, 9];
/// pairfinal resolved pointers (`base + offset`).
pub const R596_481FF0_PAIRFINAL_PTRS: [u32; 5] = [
    0x05BA_8431,
    0x05BA_6D6D,
    0x05BA_79CD,
    0x05BA_6FFF,
    0x05BA_7643,
];
/// The first string payload starts at `base + 0x24EC` (2363 * 4); the
/// decompiled threshold 2393 therefore accepts a few non-offset words, but
/// every direct caller stays far below 2363.
pub const R596_481FF0_FIRST_STRING_OFFSET: u32 = 0x24EC;

/// Fields of the transient dialog state written by `sub_481E40` when called
/// from `sub_481FF0` (the dump holds the later, cleared state).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596MsgBoxInit {
    pub d726bc4_text_ptr: u32,
    pub d726c20: u32,
    pub d726c24: u32,
    pub d726c14: u32,
    pub b726c10: u8,
    pub d726d00: u32,
    pub d726d04: u32,
    pub b726d08: u8,
    pub d726c18: u32,
}

/// `sub_530080`'s in-table path: `base + offsets[index]` for `index < 2393`.
/// Returns `None` for ids handled by `sub_52FF20` (not modelled).
pub fn r596_481ff0_resolve(base: u32, index: u32, offsets: &[u32]) -> Option<u32> {
    if index >= R596_481FF0_TABLE_LIMIT {
        return None;
    }
    offsets
        .get(index as usize)
        .map(|off| base.wrapping_add(*off))
}

/// `sub_481FF0` tail: `dword_726BC4 = text_ptr` followed by
/// `sub_481E40(1, &dword_726BC4, 1, 550, 0)` (`sub_480550` is not modelled).
pub fn r596_481ff0_msgbox_init(text_ptr: u32, tick: u32) -> R596MsgBoxInit {
    R596MsgBoxInit {
        d726bc4_text_ptr: text_ptr,
        d726c20: R596_481FF0_INIT_MODE,
        d726c24: R596_481FF0_MSG_SLOT_VA,
        d726c14: 2,
        b726c10: 1,
        d726d00: tick,
        d726d04: R596_481FF0_TIMER_MS as u32,
        b726d08: R596_481FF0_INIT_ARG3,
        d726c18: R596_481FF0_INIT_ARG5,
    }
}

/// Post-close dialog globals shared by all five dumps (see module docs).
pub const R596_481FF0_POST_726BC4: u32 = 0;
pub const R596_481FF0_POST_726C20: u32 = 1;
pub const R596_481FF0_POST_726C24: u32 = 0x0072_B6A4;
pub const R596_481FF0_POST_726C14: u32 = 0;
pub const R596_481FF0_POST_B726C10: u8 = 0;
pub const R596_481FF0_POST_726D00: u32 = 0;
pub const R596_481FF0_POST_726D04: u32 = 0;
pub const R596_481FF0_POST_B726D08: u8 = 0;
pub const R596_481FF0_POST_726C18: u32 = 0;
pub const R596_481FF0_POST_726CF8: u32 = 0x0072_B6BC;
pub const R596_481FF0_POST_726C50_BITS: u32 = 0x42FF_0000;

// ===========================================================================
// 2. sub_517980 @ 0x00517980 -- reset UI map / dialog, then drain input
// ===========================================================================
//
// asm (the Hex-Rays `sub_54A790(v2)` is wrong: 0x5179A9 is `xor eax,eax`
// before the call, so `sub_54A790` is called with EAX=0 and takes no input):
//   sub_4EC880(0);                       // EAX=0
//   if (a1 != 0) sub_484B80();           // clears transient dialog state
//   do { r = sub_49EA40(1); if (r==0) break; sub_54A790(); } while (1);
//   return 0;
//
// `sub_4EC880(x)` (0x4EC880): with current/previous in
// dword_8ADBF4/0x8ADBF8, for x >= 0 it stores `(previous=old current,
// current=x%9)` and RETURNS x/9; x==-1 swaps them; x==-3 is a no-op; x==-2
// falls to the idiv path (`current=-2`, return 0).
// All five dumps hold current=1, previous=0, so `sub_4EC880(0)` -> (0,1).
//
// `sub_484B80` (0x484B80): 726BF4=0, 726C18=0, byte_726C10=0, 726C14=0,
// then 726C9C=255 via `sub_484B70`.  The dumps already hold that cleared
// state (726C9C=0x000000FF).
//
// `sub_49EA40(1)`'s tail (0x49EA40) takes the Enter branch when
// `vKey==13 && (secondary==13 || GetAsyncKeyState(13)<0)` and drains
// `sub_54DDC0(1)` until 0, returning 0.  In all five dumps vKey=13 and
// secondary=13 (state JSON: input.menu.vkey/secondary=13, primary=28) so the
// poll returns 0 on the first call and the loop body (`sub_54A790`) runs 0
// times.
//
// `sub_54A790` (0x54A790) is the 16-slot timer dispatcher at 0x9E7064
// (stride 16: callback, period, next_tick, busy).  If dword_5C3AB8 equals
// dword_9E6D50 it returns; otherwise it sets 5C3AB8=9E6D50 and, for every
// non-null slot with `clock >= next && busy==0`, calls the callback and sets
// `next = clock + period`.  The dump has three live slots
//   (0x5804A0, 1, next), (0x553C90, 4, next), (0x54A068, 0, next)
// and 13 zero slots; see R596_54A790_* for the per-dump dispatch result.

pub const R596_MAP_CURRENT_VA: u32 = 0x008A_DBF4;
pub const R596_MAP_PREVIOUS_VA: u32 = 0x008A_DBF8;
/// `dword_8ADBF4` / `dword_8ADBF8` in all five dumps.
pub const R596_MAP_CURRENT: [i32; 5] = [1, 1, 1, 1, 1];
pub const R596_MAP_PREVIOUS: [i32; 5] = [0, 0, 0, 0, 0];

/// The two `sub_4EC880` globals: current and previous UI map id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R596MapSelector {
    pub current: i32,
    pub previous: i32,
}

/// Exact model of `sub_4EC880(arg)` (`idiv` by 9 is signed; `%` is the
/// matching remainder).  Returns the new selector and the function's EAX.
pub fn r596_4ec880(arg: i32, s: R596MapSelector) -> (R596MapSelector, i32) {
    let u = arg as u32;
    if u < 0xFFFF_FFFE {
        if arg == -3 {
            return (s, arg);
        }
    } else if arg == -1 {
        return (
            R596MapSelector {
                current: s.previous,
                previous: s.current,
            },
            arg,
        );
    }
    let old_current = s.current;
    let result = arg / 9;
    let new_current = arg % 9;
    (
        R596MapSelector {
            current: new_current,
            previous: old_current,
        },
        result,
    )
}

/// Transient dialog globals cleared by `sub_484B80` / `sub_484B70`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R596DialogTransient {
    pub d726bf4: u32,
    pub d726c18: u32,
    pub b726c10: u8,
    pub d726c14: u32,
    pub d726c9c: u32,
}

/// All five dumps hold exactly this cleared state at
/// `0x726BF4/0x726C18/0x726C10/0x726C14/0x726C9C`.
pub const R596_DIALOG_CLEARED: R596DialogTransient = R596DialogTransient {
    d726bf4: 0,
    d726c18: 0,
    b726c10: 0,
    d726c14: 0,
    d726c9c: 255,
};

/// `sub_484B70`: `dword_726C9C[0] = 255`.
pub fn r596_484b70_clear(d: &mut R596DialogTransient) {
    d.d726c9c = 255;
}

/// `sub_484B80`: zero the four transient fields, then `sub_484B70`.
pub fn r596_484b80_clear(d: &mut R596DialogTransient) {
    d.d726bf4 = 0;
    d.d726c18 = 0;
    d.b726c10 = 0;
    d.d726c14 = 0;
    r596_484b70_clear(d);
}

/// The menu-input scalars needed by the tail of `sub_49EA40` (all five dumps
/// are visible in `docs/data/pairfinal_state.json` for pairfinal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596MenuInput {
    pub vkey: i32,
    pub secondary: i32,
    pub tick: i32,
    pub timer_b: i32,
    pub timer_c: i32,
}

pub const R596_MENU_PRIMARY: [u32; 5] = [28, 28, 28, 28, 28];
pub const R596_MENU_SECONDARY: [i32; 5] = [13, 13, 13, 13, 13];
pub const R596_MENU_LAST_KEY: [u32; 5] = [13, 13, 13, 13, 13];
pub const R596_MENU_VKEY: [i32; 5] = [13, 13, 13, 13, 13];
pub const R596_MENU_FLAG: [u32; 5] = [0, 0, 0, 0, 0]; // dword_72B5B8
pub const R596_MENU_TICK: [i32; 5] = [4066, 3960, 3962, 4527, 4527]; // dword_9E6D54
pub const R596_MENU_TIMER_A: [i32; 5] = [1898, 1868, 1874, 1867, 1874]; // 0x72B5C4
pub const R596_MENU_TIMER_B: [i32; 5] = [1929, 1907, 1911, 1911, 1911]; // 0x72B5C8
pub const R596_MENU_TIMER_C: [i32; 5] = [1914, 1892, 1896, 1896, 1896]; // 0x72B5D0
pub const R596_MENU_TIMER_D: [u32; 5] = [0, 0, 0, 0, 0]; // 0x72B5D4

/// Tail of `sub_49EA40` after the DirectInput/edge extraction (`v5`=primary,
/// `v6`=secondary, `vKey`, tick and the two repeat timers).  `async_enter`
/// is `GetAsyncKeyState(13) < 0`, `async_escape` is
/// `GetAsyncKeyState(27) < 0`.  Returns the value `sub_49EA40` returns.
pub fn r596_49ea40_tail(
    a1: i32,
    s: &mut R596MenuInput,
    async_enter: bool,
    async_escape: bool,
) -> i32 {
    let v6 = s.secondary;
    let vkey = s.vkey;
    if a1 == 0 || vkey == 0 {
        s.vkey = v6;
        s.timer_c = s.tick.wrapping_add(45);
        s.timer_b = s.tick.wrapping_add(60);
        return v6;
    }
    if vkey == 13 && (v6 == 13 || async_enter) {
        return 0;
    }
    if vkey != 27 || (v6 != 27 && !async_escape) {
        if v6 == vkey {
            if s.tick < s.timer_c || s.tick <= s.timer_b {
                return 0;
            }
            s.timer_b = s.tick.wrapping_add(15);
            return v6;
        }
        s.vkey = v6;
        s.timer_c = s.tick.wrapping_add(45);
        s.timer_b = s.tick.wrapping_add(60);
        return v6;
    }
    0
}

/// `sub_54A790` timer slot at `0x9E7064 + 16*i`: `[call, period, next, busy]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R596TimerSlot {
    pub callback: u32,
    pub period: i32,
    pub next: i32,
    pub busy: u8,
}

pub const R596_54A790_SLOT_COUNT: usize = 16;
/// Slots 0..3 of `0x9E7064` (three live callbacks, then zeros).
pub const R596_54A790_CALLBACKS: [u32; 3] = [0x0058_04A0, 0x0055_3C90, 0x0054_A068];
pub const R596_54A790_PERIODS: [i32; 3] = [1, 4, 0];
/// `dword_9E6D50` (the timer clock) in the five dumps.
pub const R596_54A790_CLOCK_D50: [i32; 5] = [4067, 3961, 3963, 4528, 4528];
/// `dword_5C3AB8` (the last clock serviced) in the five dumps.
pub const R596_54A790_LAST_5C3AB8: [i32; 5] = [4064, 3958, 3962, 4525, 4527];
/// next_tick of the three live slots before the first dispatch.
pub const R596_54A790_NEXT_BEFORE: [[i32; 3]; 5] = [
    [0x0FE1, 0x0FE4, 0x0FE0],
    [0x0F77, 0x0F7A, 0x0F76],
    [0x0F7B, 0x0F7E, 0x0F7A],
    [0x11AE, 0x11AF, 0x11AD],
    [0x11B0, 0x11B0, 0x11AF],
];
/// Slots fired by one `sub_54A790` call with the dumped clock.
pub const R596_54A790_FIRED: [[bool; 3]; 5] = [
    [true, false, true],
    [true, false, true],
    [true, false, true],
    [true, true, true],
    [true, true, true],
];
/// next_tick of the three live slots after that call.
pub const R596_54A790_NEXT_AFTER: [[i32; 3]; 5] = [
    [0x0FE4, 0x0FE4, 0x0FE3],
    [0x0F7A, 0x0F7A, 0x0F79],
    [0x0F7C, 0x0F7E, 0x0F7B],
    [0x11B1, 0x11B4, 0x11B0],
    [0x11B1, 0x11B4, 0x11B0],
];

/// Exact dispatch logic of `sub_54A790`: one pass only when the clock
/// changed; each due, non-busy slot fires once and its next tick is advanced
/// by its period.  Callback return values are not modelled (only OR-ed).
pub fn r596_54a790(
    clock_d50: i32,
    last_5c3ab8: &mut i32,
    slots: &mut [R596TimerSlot; R596_54A790_SLOT_COUNT],
) -> [bool; R596_54A790_SLOT_COUNT] {
    let mut fired = [false; R596_54A790_SLOT_COUNT];
    if *last_5c3ab8 != clock_d50 {
        *last_5c3ab8 = clock_d50;
        for (i, slot) in slots.iter_mut().enumerate() {
            if slot.callback != 0 && clock_d50 >= slot.next && slot.busy == 0 {
                slot.busy = 1;
                fired[i] = true;
                // sub_54A790 clears the busy flag after the callback returns.
                slot.busy = 0;
                slot.next = clock_d50.wrapping_add(slot.period);
            }
        }
    }
    fired
}

/// Build the 16-slot table for dump `d` from the constants above.
pub fn r596_54a790_dump_slots(d: usize) -> [R596TimerSlot; R596_54A790_SLOT_COUNT] {
    let mut slots = [R596TimerSlot::default(); R596_54A790_SLOT_COUNT];
    for i in 0..3 {
        slots[i] = R596TimerSlot {
            callback: R596_54A790_CALLBACKS[i],
            period: R596_54A790_PERIODS[i],
            next: R596_54A790_NEXT_BEFORE[d][i],
            busy: 0,
        };
    }
    slots
}

/// `sub_517980(a1)`: reset UI map selector via `sub_4EC880(0)`, optionally
/// clear the transient dialog (`a1 != 0`), then poll `sub_49EA40(1)` until 0
/// and run `sub_54A790` once per non-zero poll result.  Returns the number of
/// timer dispatches (the caller's return value is 0).
pub fn r596_517980<F, G>(
    a1_nonzero: bool,
    selector: &mut R596MapSelector,
    dialog: &mut R596DialogTransient,
    mut poll: F,
    mut timer: G,
) -> usize
where
    F: FnMut(i32) -> i32,
    G: FnMut(),
{
    let (next, _) = r596_4ec880(0, *selector);
    *selector = next;
    if a1_nonzero {
        r596_484b80_clear(dialog);
    }
    let mut timer_calls = 0usize;
    while poll(1) != 0 {
        timer();
        timer_calls += 1;
    }
    timer_calls
}

// ===========================================================================
// 3. sub_488FB0 @ 0x00488FB0 -- drain a list to zero then clear word +100
// ===========================================================================
//
//   while (sub_487C50(a1) != 0) sub_4893D0(a1, 0);
//   *(WORD*)(a1 + 100) = 0;
//   return 1;
//
// `sub_487C50(a1)` = `*(u32*)(a1+132)`.  `sub_4893D0(a1, edx=0)` removes the
// element at index 0: it reads `*(u32*)(a1+224)` (array) and updates the
// linked list at `a1+212`, decrements count, calls `sub_488550`.  The
// returned value of sub_4893D0 is ignored by sub_488FB0.
//
// Dump objects reached through the menu handlers that call sub_488FB0
// (`sub_505700` dispatch -> 0x505C00/0x505D70/0x505970/0x505A60/0x505820):
//   0x6D752C +132=3, +100=0   0x6D70CC +132=2, +100=0
//   0x6D6E9C/0x6D6D84/0x6D6B54 +132=0, +100=0
// sibling objects of the same layout:
//   0x6D72FC / 0x6D6C6C: +132=0 and +100=1  -> the unconditional clear is
//   observable (1 -> 0), even though the drain loop runs 0 times.
// All seven objects have +212=0 and +224=0 in the dumps (only empty or
// partially populated UI list state is captured; no live hook was taken).

pub const R596_488FB0_COUNT_OFFSET: usize = 132;
pub const R596_488FB0_HEAD_OFFSET: usize = 212;
pub const R596_488FB0_ARRAY_OFFSET: usize = 224;
pub const R596_488FB0_WORD_OFFSET: usize = 100;
/// Objects reached by the five menu handlers above (all five dumps equal).
pub const R596_488FB0_CALL_OBJECTS: [u32; 5] = [
    0x006D_752C,
    0x006D_70CC,
    0x006D_6E9C,
    0x006D_6D84,
    0x006D_6B54,
];
pub const R596_488FB0_CALL_COUNTS: [u32; 5] = [3, 2, 0, 0, 0];
pub const R596_488FB0_CALL_WORD100: [u16; 5] = [0, 0, 0, 0, 0];
/// `[0x5BEB54]+0x1c` and `[0x5BEB5C]+0x1c`: same layout, count 0, word 1.
pub const R596_488FB0_SIBLING_OBJECTS: [u32; 2] = [0x006D_72FC, 0x006D_6C6C];
pub const R596_488FB0_SIBLING_COUNTS: [u32; 2] = [0, 0];
pub const R596_488FB0_SIBLING_WORD100: [u16; 2] = [1, 1];

/// `sub_488FB0` model: call `remove_first(0)` exactly `count` times, then
/// clear `word100`, return 1.  `count` is supplied by the caller from
/// `sub_487C50` (dump `+132`).
pub fn r596_488fb0<F: FnMut(u32)>(
    count: u32,
    word100: &mut u16,
    mut remove_first: F,
) -> (u32, u32) {
    let mut left = count;
    let mut removals = 0u32;
    while left != 0 {
        remove_first(0);
        left -= 1;
        removals += 1;
    }
    *word100 = 0;
    (removals, 1)
}

// ===========================================================================
// 4. sub_4EC950 @ 0x004EC950 -- list row index from the global cursor y
// ===========================================================================
//
// asm: eax = dword_821B34; cmp eax, a1; jge -> (eax - a1 - 1) / a2 (idiv,
// signed / truncating toward zero); else -1.
//
// dword_821B34 = 460, dword_821B30 = 365 in all five dumps (and the
// pairfinal state JSON's input.native_cursor_x/y).  The row helper is called
// with row pitch 16 by seven callers (`sub_4A6F90`, `sub_4ADC30`,
// `sub_4AE6B0`, `sub_4AF7A0`, `sub_4B0080`, `sub_4B0D60`, `sub_4E5DE0`),
// 15 by `sub_483270`, and `dword_5B37E8 = 20` by `sub_478780` and
// `sub_479170`.  Because the
// division truncates toward zero, `cursor == top` gives (-1)/pitch == 0, so
// `top = 460 -> 0` and `top = 461 -> -1` are the exact boundaries.
// The dialog option rows at 0x726CA0 carry top y 187/217/247/277/307
// (packed `0x012700BB` ...; see round594 C) -- used below as dumped tops.

pub const R596_4EC950_CURSOR_Y_VA: u32 = 0x0082_1B34;
pub const R596_4EC950_CURSOR_X_VA: u32 = 0x0082_1B30;
pub const R596_4EC950_CURSOR_Y: [i32; 5] = [460, 460, 460, 460, 460];
pub const R596_4EC950_CURSOR_X: [i32; 5] = [365, 365, 365, 365, 365];
/// `dword_5B37E8`, the pitch used by `sub_478780`.
pub const R596_4EC950_PITCH_5B37E8: [i32; 5] = [20, 20, 20, 20, 20];
/// Dialog option row tops from `0x726CA0` (all five dumps identical).
pub const R596_4EC950_DIALOG_ROW_TOPS: [i32; 5] = [187, 217, 247, 277, 307];
/// The row pitch constants used by the direct callers (16, and 15 once).
pub const R596_4EC950_CALLER_PITCH_16: i32 = 16;
pub const R596_4EC950_CALLER_PITCH_15: i32 = 15;

/// Exact model of `sub_4EC950`: `cursor_y >= top ? (cursor_y - top - 1) / pitch : -1`
/// with Rust's truncating signed division (same as x86 `idiv`).
pub fn r596_4ec950(cursor_y: i32, top: i32, pitch: i32) -> i32 {
    if cursor_y >= top {
        cursor_y.wrapping_sub(top).wrapping_sub(1) / pitch
    } else {
        -1
    }
}

/// The four declared matching row tops in the dumped dialog and their
/// cursor-row index with pitch 16.
pub const R596_4EC950_DIALOG_ROWS_AT_460: [i32; 5] = [17, 15, 13, 11, 9];

// ===========================================================================
// 5. sub_51A360 @ 0x0051A360 -- clip-record wrapper -> sub_51A120
// ===========================================================================
//
// asm:
//   ecx = [a1+0x1c] (= a1[7]); ebx = [a1+0x18] (= a1[6]);
//   edx = [a1+0x14] (= a1[5]); eax = [a1+0x10] (= a1[4]);
//   jmp/call sub_51A120(eax=x, edx=y, ecx=height, ebx=width)
//
// The record is 8+ dwords; the first four dwords are ignored by the wrapper.
// `sub_51A120` clamps (x,y) into [0,3840-1] x [0,2160-1], takes
// width=min(3840-x, a4) and height=min(2160-y, a3), stores 0x853A00..0C and
// submits.  The model is `r592_clip_rect` from retail_dump_align592_d.
//
// Dumped records (first 8 dwords, all five dumps identical):
//   0x8539D0: [0,0,640,480, 0,0,640,480]          -> (0,0,640,480)
//   0x853A10: [0,-540,3840,2160, 0,120,3840,1920] -> (0,120,3840,1920) ==
//             dumped 0x853A00..0C in pairfinal/gstatecheck/inputlive/inputlive2
//   0x853A30: [0,-540,3840,2160, 0,0,3840,1080]   -> (0,0,3840,1080)
//   0x853A90: [0,0,3840,2160, 0,0,3840,2160]      -> (0,0,3840,2160) ==
//             dumped 0x853A00..0C in gstatecheck2
// 0x853A90 is the constant passed by `sub_46C930`, which the frame-end
// `sub_5113B0` calls.  The wrapper's argument reversal matters: 0x853A30
// would be (0,0,1080,2160) if width/height were swapped.

pub const R596_SCREEN_WIDTH: i32 = 3840;
pub const R596_SCREEN_HEIGHT: i32 = 2160;
pub const R596_51A360_GLOBAL_W_VA: u32 = 0x0085_39F8;
pub const R596_51A360_GLOBAL_H_VA: u32 = 0x0085_39FC;
pub const R596_51A360_CLIP_VA: u32 = 0x0085_3A00;

pub const R596_51A360_REC_8539D0: [u32; 8] = [
    0x0000_0000,
    0x0000_0000,
    0x0000_0280,
    0x0000_01E0,
    0x0000_0000,
    0x0000_0000,
    0x0000_0280,
    0x0000_01E0,
];
pub const R596_51A360_REC_853A10: [u32; 8] = [
    0x0000_0000,
    0xFFFF_FFC4,
    0x0000_0F00,
    0x0000_0870,
    0x0000_0000,
    0x0000_0078,
    0x0000_0F00,
    0x0000_0780,
];
pub const R596_51A360_REC_853A30: [u32; 8] = [
    0x0000_0000,
    0xFFFF_FDE4,
    0x0000_0F00,
    0x0000_0870,
    0x0000_0000,
    0x0000_0000,
    0x0000_0F00,
    0x0000_0438,
];
pub const R596_51A360_REC_853A90: [u32; 8] = [
    0x0000_0000,
    0x0000_0000,
    0x0000_0F00,
    0x0000_0870,
    0x0000_0000,
    0x0000_0000,
    0x0000_0F00,
    0x0000_0870,
];
/// `0x853A00..0C` in pairfinal/gstatecheck/inputlive/inputlive2.
pub const R596_51A360_DUMP_CLIP_LETTERBOX: [i32; 4] = [0, 120, 3840, 1920];
/// `0x853A00..0C` in gstatecheck2.
pub const R596_51A360_DUMP_CLIP_FULL: [i32; 4] = [0, 0, 3840, 2160];

/// The wrapper's forwarding order: return `(x, y, height, width)` =
/// `(rec[4], rec[5], rec[7], rec[6])`.
pub fn r596_51a360_args(rec: &[u32; 8]) -> (i32, i32, i32, i32) {
    (rec[4] as i32, rec[5] as i32, rec[7] as i32, rec[6] as i32)
}

/// `sub_51A360` as a pure function: decode the dumped record and call the
/// already-verified `sub_51A120` model.
pub fn r596_51a360_clip(rec: &[u32; 8], width: i32, height: i32) -> R592Clip {
    let (x, y, h, w) = r596_51a360_args(rec);
    r592_clip_rect(x, y, h, w, width, height)
}

// ===========================================================================
// 6. sub_492760 @ 0x00492760 -- one frame callback pass / frame-clock wait
// ===========================================================================
//
//   sub_538150();                 // THRASH dispatch dword_9E7FDC(2); if
//                                 // (dword_8287C0 & 1)==0 -> sub_5344E0()
//   sub_491390(dword_72939C);     // 70-dword racer callback table pass
//   if (sub_480190() != 0)        // returns byte_726C10 (dialog active)
//       sub_484CB0();             // advance the dialog (calls sub_481E40..)
//   return sub_538170();          // THRASH 9E7FF0/9E7FE0, wait for
//                                 // dword_8AA5BC+2 <= dword_9E6D54, then
//                                 // optional 9E800C(46, dword_7274F4)
//
// Dump state: dword_8287C0 = 8 (bit0=0 -> sub_5344E0 branch), byte_726C10=0
// (gate false -> sub_484CB0 skipped in all five), dword_72939C=0x68C870,
// dword_7274F4=0, dword_5C2EB4=0x3F7FFF00, dword_5C2EB8=0x37800080,
// dword_8AA5BC = 1933/1914/1915/1917/1915 (tick 0x9E6D54 = 4066/3960/3962/
// 4527/4527) -> 8AA5BC+2 <= tick, so sub_538170 spins 0 times and writes
// 8AA5BC = tick.
//
// sub_491390(dword_72939C) reads the header at 0x68C870:
//   +22=89, +24=0 (start index), +26=100 (sentinel), +34=0, +36=0 (no 2x
//   width scaling); 13 active entries at 0x68DB34 + 280*i, then index 13 is
//   zero.  Key = `*(u32*)(record+14) >> 16` = 0 for all 13 in the dumps, so
//   the descending priority loop visits only level 0 and calls every record
//   with `v5[17] != 0 && (i8)byte@+8 >= 0`:
//     byte@+8 positive for indices 0..8,11 -> 10 calls
//     (index 0 -> 0x4AAC80, 1..8 and 11 -> 0x4AB8C0); indices 9,10,12
//     (0xC0/0xC0/0xC1) are skipped.  v12 (second callback arg) is false
//     because header+26 == 100.  The tail always resets 5C2EB8=0x37800080,
//     5C2EB4=0x3F7FFF00 (the values dumped in all five captures).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R596Stage {
    Enter538150,
    RacerCallbacks491390,
    Probe480190,
    DialogUpdate484CB0,
    Release538170,
}

/// Control-flow order of `sub_492760`: the dialog stage is gated by
/// `byte_726C10 != 0` (false in all five dumps).
pub fn r596_492760_plan(gate_726c10: u8) -> Vec<R596Stage> {
    let mut plan = vec![
        R596Stage::Enter538150,
        R596Stage::RacerCallbacks491390,
        R596Stage::Probe480190,
    ];
    if gate_726c10 != 0 {
        plan.push(R596Stage::DialogUpdate484CB0);
    }
    plan.push(R596Stage::Release538170);
    plan
}

/// Run `call` in `sub_492760`'s order; returns the last stage's result
/// (`sub_491390` and `sub_538170` return EAX through the same register).
pub fn r596_492760_run<F>(gate_726c10: u8, mut call: F) -> i32
where
    F: FnMut(R596Stage) -> i32,
{
    let mut result = 0;
    for stage in r596_492760_plan(gate_726c10) {
        result = call(stage);
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596RacerCb {
    /// `*(u32*)(0x68DB34 + 280*i) != 0`
    pub present: bool,
    /// `*(u32*)(record + 14)`; the key is its high 16 bits.
    pub raw_key: u32,
    /// `*(u32*)(record + 17*4)`
    pub callback: u32,
    /// first byte of the dword at `record + 8` (sign-extended char gate)
    pub byte8: u8,
}

/// The 13 active `0x68DB34` records in all five dumps.
pub const R596_491390_RACERS: [R596RacerCb; 13] = [
    R596RacerCb {
        present: true,
        raw_key: 0x0A,
        callback: 0x004A_AC80,
        byte8: 0x48,
    },
    R596RacerCb {
        present: true,
        raw_key: 0x1B8,
        callback: 0x004A_B8C0,
        byte8: 0x40,
    },
    R596RacerCb {
        present: true,
        raw_key: 0x1B8,
        callback: 0x004A_B8C0,
        byte8: 0x40,
    },
    R596RacerCb {
        present: true,
        raw_key: 0x1B8,
        callback: 0x004A_B8C0,
        byte8: 0x40,
    },
    R596RacerCb {
        present: true,
        raw_key: 0x6E,
        callback: 0x004A_B8C0,
        byte8: 0x40,
    },
    R596RacerCb {
        present: true,
        raw_key: 0x8C,
        callback: 0x004A_B8C0,
        byte8: 0x40,
    },
    R596RacerCb {
        present: true,
        raw_key: 0xAA,
        callback: 0x004A_B8C0,
        byte8: 0x40,
    },
    R596RacerCb {
        present: true,
        raw_key: 0xC8,
        callback: 0x004A_B8C0,
        byte8: 0x40,
    },
    R596RacerCb {
        present: true,
        raw_key: 0xE6,
        callback: 0x004A_B8C0,
        byte8: 0x40,
    },
    R596RacerCb {
        present: true,
        raw_key: 0xE6,
        callback: 0x004A_B8C0,
        byte8: 0xC0,
    },
    R596RacerCb {
        present: true,
        raw_key: 0x104,
        callback: 0x004A_B8C0,
        byte8: 0xC0,
    },
    R596RacerCb {
        present: true,
        raw_key: 0x104,
        callback: 0x004A_B8C0,
        byte8: 0x41,
    },
    R596RacerCb {
        present: true,
        raw_key: 0x122,
        callback: 0x004A_B8C0,
        byte8: 0xC1,
    },
];

pub const R596_491390_ACTIVE_COUNT: usize = 13;
pub const R596_491390_HEADER_22: u16 = 89;
pub const R596_491390_HEADER_24: u16 = 0;
pub const R596_491390_HEADER_26: u16 = 100;
pub const R596_491390_HEADER_34: u16 = 0;
pub const R596_491390_HEADER_36: u16 = 0;
/// `dword_5C2EB8` / `dword_5C2EB4` after `sub_491390` returns (all dumps).
pub const R596_491390_FINAL_5C2EB8: u32 = 0x3780_0080;
pub const R596_491390_FINAL_5C2EB4: u32 = 0x3F7F_FF00;

/// Result of the `sub_491390` model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R596CallbackPass {
    pub max_priority: i32,
    /// records whose callback passes the `byte8 >= 0 && callback != 0` gate
    pub called_indices: Vec<usize>,
    pub called_callbacks: Vec<u32>,
    /// `dword_5C2EB8` right after the loop (before the final reset)
    pub loop_5c2eb8: u32,
    pub loop_5c2eb4: u32,
    /// the values left in the globals when the function returns
    pub final_5c2eb8: u32,
    pub final_5c2eb4: u32,
}

/// `sub_491390(header)`: scan the active records for the maximum
/// `(raw_key >> 16)`, then for levels `max..=0` set the two alpha globals
/// (level <= 4 vs > 4) and call every record of that key passing the
/// `callback != 0 && (i8)byte8 >= 0` gate.  The dump header has +26 == 100,
/// so the `v12` alternate-row flag is always false.
pub fn r596_491390(records: &[R596RacerCb]) -> R596CallbackPass {
    let active = records.iter().take_while(|r| r.present).count();
    let mut max_priority = 0i32;
    for r in records.iter().take(active) {
        let key = (r.raw_key >> 16) as i32;
        if key > max_priority {
            max_priority = key;
        }
    }
    let mut called_indices = Vec::new();
    let mut called_callbacks = Vec::new();
    let mut loop_5c2eb8 = 0u32;
    let mut loop_5c2eb4 = 0u32;
    let mut level = max_priority;
    while level >= 0 {
        if level > 4 {
            loop_5c2eb8 = 0x3780_0080;
            loop_5c2eb4 = 0x3F7F_FF00;
        } else {
            loop_5c2eb8 = 0x3F7F_FF00;
            loop_5c2eb4 = 0;
        }
        for (j, r) in records.iter().take(active).enumerate() {
            if ((r.raw_key >> 16) as i32) == level && r.callback != 0 && (r.byte8 as i8) >= 0 {
                called_indices.push(j);
                called_callbacks.push(r.callback);
            }
        }
        level -= 1;
    }
    R596CallbackPass {
        max_priority,
        called_indices,
        called_callbacks,
        loop_5c2eb8,
        loop_5c2eb4,
        final_5c2eb8: 0x3780_0080,
        final_5c2eb4: 0x3F7F_FF00,
    }
}

/// `sub_538170` wait loop: `v1=tick; while (last+2 > v1) { v1=tick; spin(); }`
/// then `last=v1`.  `tick` is read fresh each iteration in the original.
/// Returns the number of spins; updates `last` to the last clock read.
pub fn r596_538170_wait<F, G>(last_8aa5bc: &mut i32, mut tick: F, mut spin: G) -> usize
where
    F: FnMut() -> i32,
    G: FnMut(),
{
    let mut v1 = tick();
    let mut spins = 0usize;
    while last_8aa5bc.wrapping_add(2) > v1 {
        v1 = tick();
        spin();
        spins += 1;
    }
    *last_8aa5bc = v1;
    spins
}

/// The `dword_7274F4 & 0x7fffffff != 0` THRASH-gamma flush at the end of
/// `sub_538170` (`dword_9E800C(46, value)`).  Dump `dword_7274F4 = 0`.
pub fn r596_538170_gamma_flush(d7274f4: &mut u32) -> Option<(u32, u32)> {
    if (*d7274f4 & 0x7FFF_FFFF) != 0 {
        let value = *d7274f4;
        *d7274f4 = 0;
        Some((46, value))
    } else {
        None
    }
}

/// `0x8287C0` in all five dumps: bit 0 clear, so `sub_538150` takes the
/// `sub_5344E0` branch after the `dword_9E7FDC(2)` dispatch.
pub const R596_492760_8287C0: [u32; 5] = [8, 8, 8, 8, 8];
pub const R596_492760_726C10: [u8; 5] = [0, 0, 0, 0, 0];
pub const R596_492760_72939C: [u32; 5] = [0x0068_C870; 5];
pub const R596_492760_8AA5BC: [i32; 5] = [1933, 1914, 1915, 1917, 1915];
pub const R596_492760_7274F4: [u32; 5] = [0, 0, 0, 0, 0];
pub const R596_492760_5C2EB4: [u32; 5] = [0x3F7F_FF00; 5];
pub const R596_492760_5C2EB8: [u32; 5] = [0x3780_0080; 5];
/// THRASH dispatch pointers (all inside vulkana.dll) in pairfinal.
pub const R596_492760_VULKANA_DISPATCH: [u32; 4] =
    [0x7129_1CB0, 0x7129_1740, 0x7129_14C0, 0x7122_1360];

// ===========================================================================
// 7. sub_4BC840 @ 0x004BC840 -- set callback pointer at widget + 0x88
// ===========================================================================
//
//   *(DWORD*)(a1 + 136) = a2; return a2;
//
// `+136` is read as a callback by `sub_4A8690` (`if (*(u32*)(v+136)) ((fn)v[136])();`)
// and the same pattern in `sub_4B9390/4B9450/4BAE50`.  The installer
// `sub_4EBC00` writes `sub_4EC040` to `*v3 + 136` when the widget type dword
// `**v3 == 20`; `sub_4438E0/0x4A3180` pass 0x442F80/.. and 0x4A3150 as the
// a2 callback to `sub_4BC840`.
//
// All five dumps hold six widgets through globals 0x5B7654/0x5B7670/
// 0x5B768C/0x5B76A8/0x5B76C4/0x5B76E0 -> 0x694894/0x6949AC/0x694AC4/
// 0x694BDC/0x694CF4/0x694E0C; every one has type dword +0 = 20 and
// callback dword +0x88 = 0x4EC040.  Full 36-dword image of 0x694CF4 is
// inlined below as a test fixture.

pub const R596_4BC840_FIELD_OFFSET: usize = 136;
/// The six global slots that point at the type-20 dialog widgets.
pub const R596_4BC840_WIDGET_PTR_VAS: [u32; 6] = [
    0x005B_7654,
    0x005B_7670,
    0x005B_768C,
    0x005B_76A8,
    0x005B_76C4,
    0x005B_76E0,
];
pub const R596_4BC840_WIDGET_PTRS: [u32; 6] = [
    0x0069_4894,
    0x0069_49AC,
    0x0069_4AC4,
    0x0069_4BDC,
    0x0069_4CF4,
    0x0069_4E0C,
];
pub const R596_4BC840_WIDGET_TYPE: u32 = 20;
pub const R596_4BC840_CALLBACK_4EC040: u32 = 0x004E_C040;
/// Full 36-dword dump fixture at 0x694CF4 (type at [0], callback at [34]).
pub const R596_4BC840_WIDGET_694CF4: [u32; 36] = [
    0x0000_0014,
    0x0000_0008,
    0x0000_0040,
    0x013D_0140,
    0x0000_0004,
    0x0000_0000,
    0x0071_71C6,
    0x0000_0000,
    0x0000_0000,
    0x0000_0001,
    0x0000_0000,
    0x0000_0000,
    0x000E_51B3,
    0x004B_CB70,
    0x004B_CB30,
    0x004B_CBB0,
    0x004B_CB50,
    0x004B_C880,
    0x004B_CA90,
    0x004B_CAF0,
    0x0000_0000,
    0x004B_C940,
    0xFF01_0000,
    0x0003_0000,
    0x3C23_D70A,
    0x3C23_D70A,
    0x0000_0000,
    0x0000_0000,
    0x3F00_0000,
    0x0000_0000,
    0x0000_0000,
    0x05BA_9F2A,
    0x0000_0000,
    0x0000_0000,
    0x004E_C040,
    0x0000_0000,
];

/// `sub_4BC840`: write `value` to `obj[34]` (byte offset 136) and return it.
pub fn r596_4bc840(obj: &mut [u32; 36], value: u32) -> u32 {
    obj[R596_4BC840_FIELD_OFFSET / 4] = value;
    value
}

// ===========================================================================
// 8. sub_549CC4 @ 0x00549CC4 -- 32-entry audio slot table lookup
// ===========================================================================
//
// asm:
//   cmp eax, 0x20 ; jge -> 0
//   test eax,eax  ; jl  -> 0
//   mov eax, [eax*4 + 0x9E6FC4] ; ret
// i.e. signed bounds check `0 <= index < 32`; otherwise 0.  Callers gate on
// `byte_9EF370` (audio enabled) and turn a 0 result into -8.
//
// Dump: byte_9EF370 = 1 and dword_9EF374 = 0x100 in all five; the table has
// only slot 0 populated (pointer to the audio channel object), slots 1..31
// are zero, so lookups of ids 1..31 return 0 -> caller -8.  The slot-0
// object has byte +0x16 = 1 and dword +8 = 1255 (1288 in gstatecheck2).

pub const R596_549CC4_TABLE_VA: u32 = 0x009E_6FC4;
pub const R596_549CC4_TABLE_LEN: usize = 32;
/// `dword_9EF370` (audio init flag) / `dword_9EF374` in the five dumps.
pub const R596_549CC4_AUDIO_INIT: [u8; 5] = [1, 1, 1, 1, 1];
pub const R596_549CC4_9EF374: [u32; 5] = [0x100, 0x100, 0x100, 0x100, 0x100];
/// `dword_9E6FC4[0]` in the five dumps.
pub const R596_549CC4_SLOT0: [u32; 5] = [
    0x0536_E760,
    0x029D_E760,
    0x02A8_E760,
    0x029F_E760,
    0x029D_E760,
];
/// `[slot0 + 0]` / `[slot0 + 4]` / `[slot0 + 8]` in the five dumps.
pub const R596_549CC4_SLOT0_FIELD0: [u32; 5] = [
    0x0536_E7B0,
    0x029D_E7B0,
    0x02A8_E7B0,
    0x029F_E7B0,
    0x029D_E7B0,
];
pub const R596_549CC4_SLOT0_FIELD4: [u32; 5] = [
    0x0537_1328,
    0x029E_1328,
    0x02A9_1328,
    0x02A0_1328,
    0x029E_1328,
];
pub const R596_549CC4_SLOT0_FIELD8: [u32; 5] = [1255, 1255, 1288, 1255, 1255];
/// Dump-fixed fields of the slot-0 audio channel object.
pub const R596_549CC4_SLOT0_BYTE16: u8 = 1;
pub const R596_549CC4_SLOT0_DWORD4: u32 = 0x0000_0100;

/// `sub_549CC4`: table lookup with signed bounds check `[0, 32)`.
pub fn r596_549cc4(index: i32, table: &[u32; R596_549CC4_TABLE_LEN]) -> u32 {
    if index < 0 || index >= R596_549CC4_TABLE_LEN as i32 {
        0
    } else {
        table[index as usize]
    }
}

/// First few caller gates (`sub_5499C0`, `sub_54A448`, `sub_566640`, ...):
/// `byte_9EF370==0 -> -10`, `lookup==0 -> -8`, otherwise continue with 0.
pub fn r596_549cc4_caller_gate(audio_init: u8, slot: u32) -> i32 {
    if audio_init == 0 {
        -10
    } else if slot == 0 {
        -8
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn pairfinal() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }

    fn scalar_i(v: &Value, k: &str) -> i64 {
        v["scalars"][k].as_i64().unwrap()
    }

    // -----------------------------------------------------------------
    // 1. sub_481FF0
    // -----------------------------------------------------------------

    #[test]
    fn r596_481ff0_text_table_and_msgbox_init_match_dump() {
        let p = pairfinal();
        let tick = scalar_i(&p, "input.menu.tick_ms") as u32;
        assert_eq!(tick, 4066);
        assert_eq!(scalar_i(&p, "race.sim_tick"), 559);

        // The same relative offsets in all five dumps; table base values are
        // the raw dword_89A34C reads.  Offsets were re-read from all five
        // images by verify_dump_align596_r.py.
        for &base in &R596_481FF0_TABLE_BASES {
            // All five bases carry the same relative offset table; only the
            // heap relocation differs (base + offset = resolved pointer).
            for &off in &R596_481FF0_CALL_OFFSETS {
                assert!(base.wrapping_add(off) > 0x0100_0000);
                assert_ne!(off, 0);
            }
        }
        for i in 0..5 {
            assert_eq!(
                R596_481FF0_TABLE_BASES[0].wrapping_add(R596_481FF0_CALL_OFFSETS[i]),
                R596_481FF0_PAIRFINAL_PTRS[i]
            );
        }
        assert_eq!(R596_481FF0_PAIRFINAL_PTRS[0], 0x05BA_8431);
        assert_eq!(R596_481FF0_PAIRFINAL_PTRS[4], 0x05BA_7643);
        assert_eq!(R596_481FF0_CALL_TEXTS[0], "Switching Audio Modes");
        assert_eq!(R596_481FF0_CALL_TEXTS[1], "Connecting...");
        assert_eq!(R596_481FF0_CALL_TEXTS[2], "Connection Lost");
        assert_eq!(R596_481FF0_CALL_TEXTS[3], "Load failed");
        assert_eq!(R596_481FF0_CALL_TEXTS[4], "failed to connect");
        assert_eq!(R596_481FF0_CALL_TEXTS[4].len(), 17);
        assert_eq!(R596_481FF0_CALLSITE_COUNTS.iter().sum::<u32>(), 14);
        assert_eq!(R596_481FF0_FIRST_STRING_OFFSET, 2363 * 4);

        // sub_530080 in-table path: index < 2393 reads offsets[index].
        let mut offsets = vec![0u32; R596_481FF0_TABLE_LIMIT as usize];
        for i in 0..5 {
            offsets[R596_481FF0_CALL_INDEXES[i] as usize] = R596_481FF0_CALL_OFFSETS[i];
        }
        let base = R596_481FF0_TABLE_BASES[0];
        for i in 0..5 {
            assert_eq!(
                r596_481ff0_resolve(base, R596_481FF0_CALL_INDEXES[i], &offsets),
                Some(R596_481FF0_PAIRFINAL_PTRS[i])
            );
        }
        assert_eq!(r596_481ff0_resolve(base, 2393, &offsets), None);
        assert_eq!(
            r596_481ff0_resolve(base, 0x409, &offsets).unwrap(),
            0x05BA_8431
        );

        // Init tuple from asm: eax=1, edx=&dword_726BC4, ecx=1, ebx=0x226,
        // push 0, then sub_481E40 stores these fields.
        let init = r596_481ff0_msgbox_init(0x05BA_7643, tick);
        assert_eq!(init.d726bc4_text_ptr, 0x05BA_7643);
        assert_eq!(init.d726c20, 1);
        assert_eq!(init.d726c24, 0x0072_6BC4);
        assert_eq!(init.d726c14, 2);
        assert_eq!(init.b726c10, 1);
        assert_eq!(init.d726d00, 4066);
        assert_eq!(init.d726d04, 550);
        assert_eq!(init.b726d08, 1);
        assert_eq!(init.d726c18, 0);

        // The dump holds the post-close state (after sub_484B80), not this
        // transient dialog; check the exact values all five dumps share.
        assert_eq!(R596_481FF0_POST_726BC4, 0);
        assert_eq!(R596_481FF0_POST_726C20, 1);
        assert_eq!(R596_481FF0_POST_726C24, 0x0072_B6A4);
        assert_eq!(R596_481FF0_POST_726C14, 0);
        assert_eq!(R596_481FF0_POST_B726C10, 0);
        assert_eq!(R596_481FF0_POST_726D00, 0);
        assert_eq!(R596_481FF0_POST_726D04, 0);
        assert_eq!(R596_481FF0_POST_B726D08, 0);
        assert_eq!(R596_481FF0_POST_726C18, 0);
        assert_eq!(R596_481FF0_POST_726CF8, 0x0072_B6BC);
        assert_eq!(R596_481FF0_POST_726C50_BITS, 0x42FF_0000);
        assert_eq!(f32::from_bits(R596_481FF0_POST_726C50_BITS), 127.5);
    }

    // -----------------------------------------------------------------
    // 2. sub_517980 (and helpers sub_4EC880 / sub_484B80 / sub_49EA40 tail)
    // -----------------------------------------------------------------

    #[test]
    fn r596_517980_dump_state_clears_map_and_dialog_then_poll_ends() {
        // All five dumps: 8ADBF4=1, 8ADBF8=0 -> sub_4EC880(0) gives (0,1).
        for d in 0..5 {
            let sel = R596MapSelector {
                current: R596_MAP_CURRENT[d],
                previous: R596_MAP_PREVIOUS[d],
            };
            let (after, ret) = r596_4ec880(0, sel);
            assert_eq!(
                after,
                R596MapSelector {
                    current: 0,
                    previous: 1
                }
            );
            assert_eq!(ret, 0);
        }
        // The other branches of sub_4EC880 (signed idiv by 9).
        let s = R596MapSelector {
            current: 1,
            previous: 0,
        };
        assert_eq!(
            r596_4ec880(20, s),
            (
                R596MapSelector {
                    current: 2,
                    previous: 1
                },
                2
            )
        );
        assert_eq!(
            r596_4ec880(
                -1,
                R596MapSelector {
                    current: 3,
                    previous: 7
                }
            ),
            (
                R596MapSelector {
                    current: 7,
                    previous: 3
                },
                -1
            )
        );
        assert_eq!(r596_4ec880(-3, s), (s, -3));
        assert_eq!(
            r596_4ec880(-2, s),
            (
                R596MapSelector {
                    current: -2,
                    previous: 1
                },
                0
            )
        );
        assert_eq!(
            r596_4ec880(17, s).0,
            R596MapSelector {
                current: 8,
                previous: 1
            }
        );
        assert_eq!(r596_4ec880(17, s).1, 1);

        // Dump state = already cleared dialog; sub_484B80 must keep it so.
        let cleared = R596DialogTransient {
            d726bf4: 0,
            d726c18: 0,
            b726c10: 0,
            d726c14: 0,
            d726c9c: 255,
        };
        assert_eq!(cleared, R596_DIALOG_CLEARED);
        let mut dialog = cleared;
        r596_484b80_clear(&mut dialog);
        assert_eq!(dialog, cleared);
        r596_484b70_clear(&mut dialog);
        assert_eq!(dialog.d726c9c, 255);

        // From a non-cleared state the clear really writes the 5 fields.
        let mut dirty = R596DialogTransient {
            d726bf4: 7,
            d726c18: 9,
            b726c10: 1,
            d726c14: 2,
            d726c9c: 10,
        };
        r596_484b80_clear(&mut dirty);
        assert_eq!(dirty, cleared);

        // All five dumps: vKey=13 and secondary=13 -> sub_49EA40(1) returns
        // 0 on the Enter drain branch, without touching the timers.
        for d in 0..5 {
            assert_eq!(R596_MENU_VKEY[d], 13);
            assert_eq!(R596_MENU_SECONDARY[d], 13);
            let mut input = R596MenuInput {
                vkey: R596_MENU_VKEY[d],
                secondary: R596_MENU_SECONDARY[d],
                tick: R596_MENU_TICK[d],
                timer_b: R596_MENU_TIMER_B[d],
                timer_c: R596_MENU_TIMER_C[d],
            };
            let before = input;
            assert_eq!(r596_49ea40_tail(1, &mut input, false, false), 0);
            assert_eq!(input, before);
        }
        // State JSON carries the same menu scalars for pairfinal.
        let p = pairfinal();
        assert_eq!(scalar_i(&p, "input.menu.vkey"), 13);
        assert_eq!(scalar_i(&p, "input.menu.secondary"), 13);
        assert_eq!(scalar_i(&p, "input.menu.primary"), 28);
        assert_eq!(scalar_i(&p, "input.menu.tick_ms"), 4066);
        assert_eq!(scalar_i(&p, "input.menu.timer_a"), 1898);
        assert_eq!(scalar_i(&p, "input.menu.timer_b"), 1929);
        assert_eq!(scalar_i(&p, "input.menu.timer_c"), 1914);
        assert_eq!(scalar_i(&p, "input.native_cursor_y"), 460);

        // Full sub_517980 model from the dumped pairfinal state.
        let mut selector = R596MapSelector {
            current: R596_MAP_CURRENT[0],
            previous: R596_MAP_PREVIOUS[0],
        };
        let mut dialog = cleared;
        let mut polled = 0u32;
        let mut timer_calls = 0u32;
        let n = r596_517980(
            true,
            &mut selector,
            &mut dialog,
            |arg| {
                assert_eq!(arg, 1);
                polled += 1;
                let mut input = R596MenuInput {
                    vkey: R596_MENU_VKEY[0],
                    secondary: R596_MENU_SECONDARY[0],
                    tick: R596_MENU_TICK[0],
                    timer_b: R596_MENU_TIMER_B[0],
                    timer_c: R596_MENU_TIMER_C[0],
                };
                r596_49ea40_tail(arg, &mut input, false, false)
            },
            || timer_calls += 1,
        );
        assert_eq!(n, 0);
        assert_eq!(polled, 1);
        assert_eq!(timer_calls, 0);
        assert_eq!(
            selector,
            R596MapSelector {
                current: 0,
                previous: 1
            }
        );
        assert_eq!(dialog, cleared);

        // a1 == 0 does not call sub_484B80, but still resets the selector.
        let mut selector2 = R596MapSelector {
            current: 1,
            previous: 0,
        };
        let mut dirty_dialog = R596DialogTransient {
            d726bf4: 5,
            ..R596_DIALOG_CLEARED
        };
        let mut timer_calls2 = 0;
        let n2 = r596_517980(
            false,
            &mut selector2,
            &mut dirty_dialog,
            |_| 0,
            || timer_calls2 += 1,
        );
        assert_eq!(n2, 0);
        assert_eq!(timer_calls2, 0);
        assert_eq!(selector2.current, 0);
        assert_eq!(dirty_dialog.d726bf4, 5);

        // Generic loop shape: poll 3,1,0 -> 2 timer calls (matches the
        // existing analysis-only test, now driven by the dump model shape).
        let mut sel3 = R596MapSelector {
            current: 1,
            previous: 0,
        };
        let mut dlg3 = cleared;
        let seq = [3, 1, 0];
        let mut idx = 0usize;
        let mut tc = 0;
        let n3 = r596_517980(
            true,
            &mut sel3,
            &mut dlg3,
            |_| {
                let v = seq[idx];
                idx += 1;
                v
            },
            || tc += 1,
        );
        assert_eq!(n3, 2);
        assert_eq!(tc, 2);
        assert_eq!(idx, 3);
        assert_eq!(sel3.current, 0);
    }

    #[test]
    fn r596_54a790_timer_dispatch_matches_five_dumps() {
        assert_eq!(R596_54A790_SLOT_COUNT, 16);
        for d in 0..5 {
            let mut slots = r596_54a790_dump_slots(d);
            // 13 trailing slots are all zero (0x9E7064[3..16]).
            for s in &slots[3..] {
                assert_eq!(*s, R596TimerSlot::default());
            }
            for i in 0..3 {
                assert_eq!(slots[i].callback, R596_54A790_CALLBACKS[i]);
                assert_eq!(slots[i].period, R596_54A790_PERIODS[i]);
                assert_eq!(slots[i].next, R596_54A790_NEXT_BEFORE[d][i]);
                assert_eq!(slots[i].busy, 0);
            }
            let mut last = R596_54A790_LAST_5C3AB8[d];
            let fired = r596_54a790(R596_54A790_CLOCK_D50[d], &mut last, &mut slots);
            assert_eq!(last, R596_54A790_CLOCK_D50[d]);
            assert_eq!(&fired[..3], &R596_54A790_FIRED[d][..]);
            assert!(fired[3..].iter().all(|f| !f));
            for i in 0..3 {
                assert_eq!(slots[i].next, R596_54A790_NEXT_AFTER[d][i]);
                assert_eq!(slots[i].busy, 0);
            }
            // A second call with the same clock does nothing: 5C3AB8 == D50.
            let again = r596_54a790(R596_54A790_CLOCK_D50[d], &mut last, &mut slots);
            assert!(again.iter().all(|f| !f));
            for i in 0..3 {
                assert_eq!(slots[i].next, R596_54A790_NEXT_AFTER[d][i]);
            }
        }
        // Concrete: pairfinal fires 0x5804A0 and 0x54A068 (slot 1 next 0xFE4
        // is still in the future), inputlive also fires 0x553C90.
        assert_eq!(R596_54A790_FIRED[0], [true, false, true]);
        assert_eq!(R596_54A790_NEXT_AFTER[0], [0xFE4, 0xFE4, 0xFE3]);
        assert_eq!(R596_54A790_FIRED[3], [true, true, true]);
        assert_eq!(R596_54A790_NEXT_AFTER[3], [0x11B1, 0x11B4, 0x11B0]);
        assert_eq!(R596_54A790_LAST_5C3AB8[0], 4064);
        assert_eq!(R596_54A790_CLOCK_D50[0], 4067);
        // Dump 0x5C3AB8 equals slot 2's next tick (0xFE0) before dispatch.
        assert_eq!(R596_54A790_NEXT_BEFORE[0][2], 0xFE0);
        assert_eq!(R596_54A790_LAST_5C3AB8[0], R596_54A790_NEXT_BEFORE[0][2]);
    }

    // -----------------------------------------------------------------
    // 3. sub_488FB0
    // -----------------------------------------------------------------

    #[test]
    fn r596_488fb0_drains_dump_list_objects_and_clears_word100() {
        // The five objects handed to sub_488FB0 by the sub_505700 dispatch.
        for i in 0..5 {
            let mut word = R596_488FB0_CALL_WORD100[i];
            let mut calls: Vec<u32> = Vec::new();
            let (removals, ret) = r596_488fb0(R596_488FB0_CALL_COUNTS[i], &mut word, |idx| {
                calls.push(idx);
                assert_eq!(idx, 0);
            });
            assert_eq!(removals, R596_488FB0_CALL_COUNTS[i]);
            assert_eq!(calls, vec![0u32; R596_488FB0_CALL_COUNTS[i] as usize]);
            assert_eq!(word, 0);
            assert_eq!(ret, 1);
        }
        assert_eq!(R596_488FB0_CALL_COUNTS, [3, 2, 0, 0, 0]);
        assert_eq!(R596_488FB0_CALL_OBJECTS[0], 0x006D_752C);
        assert_eq!(R596_488FB0_CALL_OBJECTS[1], 0x006D_70CC);

        // Sibling objects: count 0 but word +100 == 1 -> clear is observable.
        for i in 0..2 {
            let mut word = R596_488FB0_SIBLING_WORD100[i];
            let mut calls = 0;
            let (removals, ret) =
                r596_488fb0(R596_488FB0_SIBLING_COUNTS[i], &mut word, |_| calls += 1);
            assert_eq!(removals, 0);
            assert_eq!(calls, 0);
            assert_eq!(word, 0);
            assert_eq!(ret, 1);
        }
        assert_eq!(R596_488FB0_SIBLING_WORD100, [1, 1]);

        // offsets confirmed from asm (0x487C50 reads +132; 0x4889F0 uses
        // +212/+224 and decrements +132; 0x488FB0 writes the word at +100).
        assert_eq!(R596_488FB0_COUNT_OFFSET, 0x84);
        assert_eq!(R596_488FB0_HEAD_OFFSET, 0xd4);
        assert_eq!(R596_488FB0_ARRAY_OFFSET, 0xe0);
        assert_eq!(R596_488FB0_WORD_OFFSET, 0x64);
    }

    // -----------------------------------------------------------------
    // 4. sub_4EC950
    // -----------------------------------------------------------------

    #[test]
    fn r596_4ec950_row_index_from_dump_cursor_and_rows() {
        let p = pairfinal();
        assert_eq!(scalar_i(&p, "input.native_cursor_x"), 365);
        assert_eq!(scalar_i(&p, "input.native_cursor_y"), 460);
        for d in 0..5 {
            assert_eq!(R596_4EC950_CURSOR_Y[d], 460);
            assert_eq!(R596_4EC950_CURSOR_X[d], 365);
            assert_eq!(R596_4EC950_PITCH_5B37E8[d], 20);
        }

        // Dialog row tops from the dumped packed rects at 0x726CA0.
        for (i, &top) in R596_4EC950_DIALOG_ROW_TOPS.iter().enumerate() {
            assert_eq!(
                r596_4ec950(460, top, R596_4EC950_CALLER_PITCH_16),
                R596_4EC950_DIALOG_ROWS_AT_460[i]
            );
        }
        assert_eq!(R596_4EC950_DIALOG_ROWS_AT_460, [17, 15, 13, 11, 9]);
        assert_eq!(r596_4ec950(460, 187, 16), 17);
        assert_eq!(r596_4ec950(460, 307, 16), 9);

        // dword_5B37E8 == 20 pitch: (460-187-1)/20 = 13.
        assert_eq!(r596_4ec950(460, 187, 20), 13);

        // Exact boundary caused by C truncation toward zero:
        // top == cursor -> (-1)/16 == 0; top == cursor+1 -> -1.
        assert_eq!(r596_4ec950(460, 460, 16), 0);
        assert_eq!(r596_4ec950(460, 461, 16), -1);
        assert_eq!(r596_4ec950(460, 444, 16), 0); // 15/16
        assert_eq!(r596_4ec950(460, 443, 16), 1); // 16/16
        assert_eq!(r596_4ec950(460, 427, 16), 2); // 32/16
        assert_eq!(r596_4ec950(460, 0, 16), 28); // 459/16
                                                 // pitch 15 caller (sub_483270).
        assert_eq!(r596_4ec950(460, 187, R596_4EC950_CALLER_PITCH_15), 18);
        // below top always -1.
        assert_eq!(r596_4ec950(459, 460, 16), -1);
        // Signed idiv: negative top is simply a large positive row index.
        assert_eq!(r596_4ec950(460, -1, 16), 28);
    }

    // -----------------------------------------------------------------
    // 5. sub_51A360
    // -----------------------------------------------------------------

    fn clip_tuple(c: R592Clip) -> (i32, i32, i32, i32) {
        (c.x, c.y, c.width, c.height)
    }

    #[test]
    fn r596_51a360_forwards_record_fields_to_clip_and_matches_dump_globals() {
        assert_eq!((R596_SCREEN_WIDTH, R596_SCREEN_HEIGHT), (3840, 2160));

        // Field order check: [4]=x [5]=y [6]=w [7]=h, forwarded as
        // (x, y, height=rec[7], width=rec[6]).
        assert_eq!(r596_51a360_args(&R596_51A360_REC_8539D0), (0, 0, 480, 640));
        assert_eq!(
            r596_51a360_args(&R596_51A360_REC_853A10),
            (0, 120, 1920, 3840)
        );
        assert_eq!(
            r596_51a360_args(&R596_51A360_REC_853A30),
            (0, 0, 1080, 3840)
        );
        assert_eq!(
            r596_51a360_args(&R596_51A360_REC_853A90),
            (0, 0, 2160, 3840)
        );

        // The dumped records' first four dwords are ignored; confirm the
        // interesting ones (0x853A10 and 0x853A30 begin with y=-540 / ...).
        assert_eq!(R596_51A360_REC_8539D0[2], 0x280);
        assert_eq!(R596_51A360_REC_8539D0[3], 0x1E0);
        assert_eq!(R596_51A360_REC_853A10[1], 0xFFFF_FFC4); // -540
        assert_eq!(R596_51A360_REC_853A10[5], 0x78); // 120
        assert_eq!(R596_51A360_REC_853A30[7], 0x438); // 1080
        assert_eq!(R596_51A360_REC_853A90[7], 0x870); // 2160

        let c4 = r596_51a360_clip(
            &R596_51A360_REC_8539D0,
            R596_SCREEN_WIDTH,
            R596_SCREEN_HEIGHT,
        );
        assert_eq!(clip_tuple(c4), (0, 0, 640, 480));

        // 0x853A10 reproduces 0x853A00..0C in 4 of the 5 dumps.
        let letter = r596_51a360_clip(
            &R596_51A360_REC_853A10,
            R596_SCREEN_WIDTH,
            R596_SCREEN_HEIGHT,
        );
        assert_eq!(
            clip_tuple(letter),
            (
                R596_51A360_DUMP_CLIP_LETTERBOX[0],
                R596_51A360_DUMP_CLIP_LETTERBOX[1],
                R596_51A360_DUMP_CLIP_LETTERBOX[2],
                R596_51A360_DUMP_CLIP_LETTERBOX[3],
            )
        );
        assert_eq!(clip_tuple(letter), (0, 120, 3840, 1920));

        // 0x853A30 has w=3840, h=1080 and catches a width/height swap:
        // correct -> (0,0,3840,1080), swapped -> (0,0,1080,2160).
        let split = r596_51a360_clip(
            &R596_51A360_REC_853A30,
            R596_SCREEN_WIDTH,
            R596_SCREEN_HEIGHT,
        );
        assert_eq!(clip_tuple(split), (0, 0, 3840, 1080));

        // 0x853A90 is the constant passed by sub_46C930 / frame-end
        // sub_5113B0 and reproduces gstatecheck2's full clip.
        let full = r596_51a360_clip(
            &R596_51A360_REC_853A90,
            R596_SCREEN_WIDTH,
            R596_SCREEN_HEIGHT,
        );
        assert_eq!(clip_tuple(full), (0, 0, 3840, 2160));
        assert_eq!(
            clip_tuple(full),
            (
                R596_51A360_DUMP_CLIP_FULL[0],
                R596_51A360_DUMP_CLIP_FULL[1],
                R596_51A360_DUMP_CLIP_FULL[2],
                R596_51A360_DUMP_CLIP_FULL[3],
            )
        );
        assert_eq!(R596_51A360_GLOBAL_W_VA, 0x0085_39F8);
        assert_eq!(R596_51A360_GLOBAL_H_VA, 0x0085_39FC);
        assert_eq!(R596_51A360_CLIP_VA, 0x0085_3A00);
    }

    // -----------------------------------------------------------------
    // 6. sub_492760
    // -----------------------------------------------------------------

    #[test]
    fn r596_492760_stage_order_and_dump_callback_pass() {
        let stages0 = r596_492760_plan(R596_492760_726C10[0]);
        assert_eq!(
            stages0,
            vec![
                R596Stage::Enter538150,
                R596Stage::RacerCallbacks491390,
                R596Stage::Probe480190,
                R596Stage::Release538170,
            ]
        );
        let stages1 = r596_492760_plan(1);
        assert_eq!(
            stages1,
            vec![
                R596Stage::Enter538150,
                R596Stage::RacerCallbacks491390,
                R596Stage::Probe480190,
                R596Stage::DialogUpdate484CB0,
                R596Stage::Release538170,
            ]
        );
        // Run order + return value of the last stage.
        let mut seen = Vec::new();
        let ret = r596_492760_run(0, |st| {
            seen.push(st);
            if st == R596Stage::Release538170 {
                0x55
            } else {
                0x11
            }
        });
        assert_eq!(ret, 0x55);
        assert_eq!(seen, stages0);
        for d in 0..5 {
            assert_eq!(R596_492760_726C10[d], 0);
            assert_eq!(R596_492760_8287C0[d], 8);
            assert_eq!(R596_492760_8287C0[d] & 1, 0); // sub_5344E0 branch
            assert_eq!(R596_492760_72939C[d], 0x0068_C870);
            assert_eq!(R596_492760_7274F4[d], 0);
            assert_eq!(R596_492760_5C2EB4[d], 0x3F7F_FF00);
            assert_eq!(R596_492760_5C2EB8[d], 0x3780_0080);
            // 8AA5BC + 2 <= tick -> zero spins, then last = tick.
            assert!(R596_492760_8AA5BC[d] + 2 <= R596_MENU_TICK[d]);
            let mut last = R596_492760_8AA5BC[d];
            let spins = r596_538170_wait(&mut last, || R596_MENU_TICK[d], || {});
            assert_eq!(spins, 0);
            assert_eq!(last, R596_MENU_TICK[d]);
            // 7274F4 == 0 -> no gamma flush.
            let mut pending = R596_492760_7274F4[d];
            assert_eq!(r596_538170_gamma_flush(&mut pending), None);
            assert_eq!(pending, 0);
        }
        assert_eq!(R596_492760_VULKANA_DISPATCH.len(), 4);
        assert_eq!(R596_492760_8AA5BC, [1933, 1914, 1915, 1917, 1915]);
        assert_eq!(R596_492760_8AA5BC[0] + 2, 1935);
        assert_eq!(R596_MENU_TICK[0], 4066);

        // Wait-loop spin shape from the counter semantics (not dump values):
        // last=10, tick sequence 10,11,12 -> spin at 12>11 then exit at 12.
        let mut last = 10;
        let ticks = [10, 11, 12];
        let mut ti = 0usize;
        let mut spin_calls = 0usize;
        let spins = r596_538170_wait(
            &mut last,
            || {
                let v = ticks[ti.min(ticks.len() - 1)];
                ti += 1;
                v
            },
            || spin_calls += 1,
        );
        assert_eq!(spins, 2);
        assert_eq!(spin_calls, 2);
        assert_eq!(last, 12);

        // Gamma flush shape (non-dump path, 7274F4 is 0 in all dumps).
        let mut pending = 0x8000_0000 | 0x1234;
        assert_eq!(
            r596_538170_gamma_flush(&mut pending),
            Some((46, 0x8000_1234))
        );
        assert_eq!(pending, 0);
        assert_eq!(r596_538170_gamma_flush(&mut pending), None);

        // sub_491390 on the 13 dumped records.
        let r = r596_491390(&R596_491390_RACERS);
        assert_eq!(r.max_priority, 0);
        assert_eq!(r.called_indices, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 11]);
        assert_eq!(r.called_callbacks.len(), 10);
        assert_eq!(r.called_callbacks[0], 0x004A_AC80);
        assert!(r.called_callbacks[1..].iter().all(|&c| c == 0x004A_B8C0));
        assert_eq!(r.loop_5c2eb8, 0x3F7F_FF00);
        assert_eq!(r.loop_5c2eb4, 0);
        assert_eq!(r.final_5c2eb8, R596_491390_FINAL_5C2EB8);
        assert_eq!(r.final_5c2eb4, R596_491390_FINAL_5C2EB4);
        // All keys are the high 16 bits of a value < 0x10000 in this dump.
        assert!(R596_491390_RACERS.iter().all(|x| (x.raw_key >> 16) == 0));
        assert_eq!(R596_491390_ACTIVE_COUNT, 13);
        assert_eq!(R596_491390_HEADER_26, 100);
        assert_eq!(R596_491390_HEADER_24, 0);
        assert_eq!(R596_491390_HEADER_34, 0);
        assert_eq!(R596_491390_HEADER_36, 0);
        assert_eq!(R596_491390_HEADER_22, 89);
    }

    // -----------------------------------------------------------------
    // 7. sub_4BC840
    // -----------------------------------------------------------------

    #[test]
    fn r596_4bc840_sets_callback_at_0x88_on_dump_widgets() {
        assert_eq!(R596_4BC840_FIELD_OFFSET, 0x88);
        assert_eq!(R596_4BC840_FIELD_OFFSET / 4, 34);
        let mut w = R596_4BC840_WIDGET_694CF4;
        assert_eq!(w[0], 20);
        assert_eq!(w[34], 0x004E_C040);
        assert_eq!(w[2], 0x40);
        assert_eq!(w[31], 0x05BA_9F2A);
        assert_eq!(w[8], 0);

        // Model: set +136 (index 34) and return the value.
        let old = w[34];
        let ret = r596_4bc840(&mut w, 0x0044_2F80);
        assert_eq!(ret, 0x0044_2F80);
        assert_eq!(w[34], 0x0044_2F80);
        let ret = r596_4bc840(&mut w, 0);
        assert_eq!(ret, 0);
        assert_eq!(w[34], 0);
        // Restoring the dumped value (the installer branch path).
        assert_eq!(r596_4bc840(&mut w, old), old);
        assert_eq!(w[34], R596_4BC840_CALLBACK_4EC040);
        assert_eq!(w, R596_4BC840_WIDGET_694CF4);

        for &ptr in &R596_4BC840_WIDGET_PTRS {
            assert_eq!(R596_4BC840_WIDGET_TYPE, 20);
            assert_eq!(R596_4BC840_CALLBACK_4EC040, 0x004E_C040);
            assert!(ptr >= 0x0069_0000);
            assert!(ptr < 0x006A_0000);
        }
        assert_eq!(R596_4BC840_WIDGET_PTRS[0], 0x0069_4894);
        assert_eq!(R596_4BC840_WIDGET_PTRS[5], 0x0069_4E0C);
        assert_eq!(R596_4BC840_WIDGET_PTR_VAS[0], 0x005B_7654);
        assert_eq!(R596_4BC840_WIDGET_PTR_VAS[5], 0x005B_76E0);
    }

    // -----------------------------------------------------------------
    // 8. sub_549CC4
    // -----------------------------------------------------------------

    #[test]
    fn r596_549cc4_audio_slot_table_and_bounds_match_dump() {
        for d in 0..5 {
            assert_eq!(R596_549CC4_AUDIO_INIT[d], 1);
            assert_eq!(R596_549CC4_9EF374[d], 0x100);
            let mut table = [0u32; R596_549CC4_TABLE_LEN];
            table[0] = R596_549CC4_SLOT0[d];
            assert_eq!(r596_549cc4(0, &table), R596_549CC4_SLOT0[d]);
            assert_ne!(r596_549cc4(0, &table), 0);
            for i in 1..32 {
                assert_eq!(table[i], 0);
                assert_eq!(r596_549cc4(i as i32, &table), 0);
            }
            assert_eq!(r596_549cc4(32, &table), 0);
            assert_eq!(r596_549cc4(-1, &table), 0);
            assert_eq!(r596_549cc4(i32::MIN, &table), 0);
            // Caller gates: enabled + empty slot -> -8; disabled -> -10;
            // occupied slot -> continue (0).
            assert_eq!(r596_549cc4(0, &table), R596_549CC4_SLOT0[d]);
            assert_eq!(r596_549cc4_caller_gate(1, table[0]), 0);
            assert_eq!(r596_549cc4_caller_gate(1, table[1]), -8);
            assert_eq!(r596_549cc4_caller_gate(0, table[0]), -10);
            // Slot-0 object dump fields.
            assert_eq!(R596_549CC4_SLOT0_FIELD0[d], R596_549CC4_SLOT0[d] + 0x50);
            assert_eq!(R596_549CC4_SLOT0_FIELD4[d], R596_549CC4_SLOT0[d] + 0x2BC8);
            if d == 2 {
                assert_eq!(R596_549CC4_SLOT0_FIELD8[d], 1288);
            } else {
                assert_eq!(R596_549CC4_SLOT0_FIELD8[d], 1255);
            }
        }
        assert_eq!(R596_549CC4_SLOT0_BYTE16, 1);
        assert_eq!(R596_549CC4_SLOT0_DWORD4, 0x100);
        assert_eq!(R596_549CC4_SLOT0[0], 0x0536_E760);
        assert_eq!(R596_549CC4_SLOT0[1], 0x029D_E760);
        assert_eq!(R596_549CC4_SLOT0[2], 0x02A8_E760);
        assert_eq!(R596_549CC4_SLOT0[3], 0x029F_E760);
        assert_eq!(R596_549CC4_SLOT0[4], 0x029D_E760);
    }
}
