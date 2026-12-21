//! Round 595 Batch I -- dump-numeric alignment of eight small high-caller helpers.
//!
//! Evidence is limited to Hex-Rays decompilation (`re/decompiled/all/...`) and
//! the read-only process captures:
//!
//! * `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`
//!   (sparse full-process memory dumps; guest VA == image base 0x400000),
//! * the R593-A dialog capture
//!   `build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin`
//!   plus its live hook events `attempt6/events.jsonl`,
//! * `docs/data/pairfinal_state.json` / `gstate_frame1435_state.json`.
//!
//! No image / reference / MAE / SSIM input is used.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_49F4F0` | verified | 0x005979A5 `"...."`, 0x005979AA `"..."`; dialog snapshot title `"Select race type:"` at 0x0321799E, live width 85 < 90 (caller 0x44FB80 push 0x5A) passes through unchanged |
//! | `sub_519FA0` | verified | 0x00853A90..9C = `[0,0,3840,2160]` in five dumps (0x00853A98 = state.json `display.screen_width`); dialog snapshot `[0,0,640,480]` |
//! | `sub_4CEED0` | verified | 0x007CB0CC 16x5 table of 4 dwords; all five dumps share SHA-256 `eae9d4e0...`; e.g. (0,0) -> `[0,0x43BF0000,0x43AB0000,0x443BC000]` |
//! | `sub_54CFA0` | verified | dialog snapshot `dword_729290 = 0x0321D740`, count 324, first/last lookup targets 0x0321E170 / 0x0389CB68; duplicate key 0x74696C72 returns the last entry (offset 0x436F60) |
//! | `sub_451090` | verified | wrapper category 4; `dword_5B0718[4] = 2` (two-key filter active), `dword_7C4B80 = 1`, `dword_7C4CE0 = 1` in all five dumps |
//! | `sub_555510` | verified | `dword_5C4750` heads 0x00B40CE0 / 0x001F0CE0 / 0x028F0CE0; 104-node chain, node+0x1C = 0x46524545, node+0x18 = next (head-0x20) |
//! | `sub_484B80` | verified | 0x00726BF4 / 0x00726C18 / byte 0x00726C10 / 0x00726C14 all 0 and 0x00726C9C = 255 in all five dumps + dialog snapshot |
//! | `sub_472EA0` | verified | 23 cached `dword_68A094[i]` records (i=0..22), +888 fields `[0x3802,0x3902,0xC103,0xC003,0x3902,0x3902,0x38A2,0x3AA2,0x3902,0x4001,0x3802,0x7802,0x7822,0x3922,0x3902,0x2802,0x4012,0x4013,0x4012,0x4013,0x4011,0x4012,0x4020]` -> mask 0x10 only for i=16..21 |
//!
//! Python re-reader: `build/recon/agent_round595/batch_i/verify_dump_align595_i.py`.
//! The unit tests inline the same dump-observed words (sparse images are not
//! available to CI).

#![allow(dead_code)]

/// The five sparse gameplay dumps in `build/rdc/`, in the order used by the
/// per-dump constant arrays below.
pub const R595_DUMP_NAMES: [&str; 5] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
];

// ===========================================================================
// 1. sub_49F4F0 @ 0x0049F4F0 -- string copy + width truncation + text draw
// ===========================================================================
//
// Asm 0x49F4F0..0x49F562 (uses the non-standard frame with 3 saved regs
// before EBP, so stack args live at [ebp+0x10], [ebp+0x14], [ebp+0x18]):
//   EAX = source C string, EDX = x, ECX = font selector, EBX = y,
//   [ebp+0x10] = align, [ebp+0x14] = color, [ebp+0x18] = width limit.
// 1) if EAX == null return EAX (0);
// 2) copy bytes in 2-byte chunks into the local 256-byte buffer at ebp-0x110
//    until a NUL byte (inclusive) is seen; then
// 3) EBX = selector, EDX = width limit, EAX = local buffer;
//    call sub_49F400(buffer, limit, selector, selector) -- sub_49F400 sets
//    sub_49F4B0(selector), measures width with sub_49F240(text, selector)
//    (low 16 bits sign-extended) and, when width >= limit, measures
//    asc_5979A5 ("....") and pops characters while `ellipsis_w + width > limit`,
//    then appends asc_5979AA ("...");
// 4) restores ECX=selector, EBX=y, EDX=x, EAX=buffer and calls sub_49F990 with
//    stack args (align, color); returns sub_49F990's EAX.

pub const R595_49F4F0_TEXT_BUF_LEN: usize = 256;
pub const R595_49F4F0_LITERAL_FOUR_DOTS_VA: u32 = 0x0059_79A5;
pub const R595_49F4F0_LITERAL_THREE_DOTS_VA: u32 = 0x0059_79AA;
/// asc_5979A5 in `pairfinal.full.bin` and the dialog snapshot: `"....\0"`.
pub const R595_49F4F0_LITERAL_FOUR_DOTS: &[u8] = b"....";
/// asc_5979AA in `pairfinal.full.bin` and the dialog snapshot: `"...\0"`.
pub const R595_49F4F0_LITERAL_THREE_DOTS: &[u8] = b"...";
/// Immediate pushed at 0x44FC0E (caller sub_44FB80 -> sub_49F4F0 width limit).
pub const R595_49F4F0_CALLER_LIMIT_44FB80: i32 = 0x5A;

/// `"Select race type:\0"` at 0x0321799E in the R593-A dialog snapshot.
pub const R595_49F4F0_DIALOG_TITLE_VA: u32 = 0x0321_799E;
pub const R595_49F4F0_DIALOG_TITLE: &[u8] = b"Select race type:";
/// Width returned by sub_49F240 for the dialog title, capture_A events #562.
pub const R595_49F4F0_DIALOG_WIDTH: i32 = 85;
/// Capture_A event #560 (sub_49F990 entry for the same title pointer).
pub const R595_49F4F0_DIALOG_X: i32 = 330;
pub const R595_49F4F0_DIALOG_Y: i32 = 146;
pub const R595_49F4F0_DIALOG_SELECTOR: i32 = 0;
pub const R595_49F4F0_DIALOG_ALIGN: i32 = 2;
pub const R595_49F4F0_DIALOG_COLOR: u32 = 0x2834_F9D5;
/// Capture_A event #563 (sub_49E6D0 entry): 330 - 85/2 = 288.
pub const R595_49F4F0_DIALOG_FINAL_X: i32 = 288;

/// The five register/stack arguments forwarded to sub_49F990 after truncation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595TextDraw {
    pub x: i32,
    pub y: i32,
    pub selector: i32,
    pub align: i32,
    pub color: u32,
}

/// `text` never contains the trailing NUL (the function works on a C buffer).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R595TextOutcome {
    pub text: Vec<u8>,
    pub draw: R595TextDraw,
    /// True when sub_49F400 took the `width >= limit` branch (even if no
    /// character had to be removed before appending `"..."`).
    pub truncated: bool,
}

/// `(int)sub_49F240(...)` is consumed through a `__int16` cast in sub_49F400.
#[inline]
fn r595_i16(v: i32) -> i32 {
    v as i16 as i32
}

/// Faithful model of sub_49F400 @ 0x0049F400 (font selector calls modelled by
/// passing `selector` to `measure`).
///
/// * width = i16(measure(text, selector)); if width < limit no-op, return false;
/// * ellipsis_w = i16(measure("....", selector));
/// * while text is non-empty and ellipsis_w + i16(measure(text)) > limit:
///   drop the last character;
/// * append the three-byte literal `"..."` (asc_5979AA) unconditionally.
pub fn r595_49f400_truncate(
    text: &mut Vec<u8>,
    limit_px: i32,
    selector: i32,
    measure: &dyn Fn(&[u8], i32) -> i32,
) -> bool {
    let width = r595_i16(measure(text, selector));
    if width < limit_px {
        return false;
    }
    let ellipsis_width = r595_i16(measure(R595_49F4F0_LITERAL_FOUR_DOTS, selector));
    while !text.is_empty() && ellipsis_width + r595_i16(measure(text, selector)) > limit_px {
        text.pop();
    }
    text.extend_from_slice(R595_49F4F0_LITERAL_THREE_DOTS);
    true
}

/// Faithful model of sub_49F4F0's copy loop, truncation call and final
/// sub_49F990 argument forwarding.
///
/// `src == None` models EAX == 0: the original returns immediately with EAX=0.
/// The original copy loop has no upper bound; the model only caps a missing
/// terminator at 255 bytes (all documented inputs are short C strings).
#[allow(clippy::too_many_arguments)]
pub fn r595_49f4f0_run(
    src: Option<&[u8]>,
    x: i32,
    y: i32,
    selector: i32,
    align: i32,
    color: u32,
    limit_px: i32,
    measure: &dyn Fn(&[u8], i32) -> i32,
) -> Option<R595TextOutcome> {
    let src = src?;
    let mut text: Vec<u8> = src
        .iter()
        .copied()
        .take_while(|&b| b != 0)
        .take(R595_49F4F0_TEXT_BUF_LEN - 1)
        .collect();
    let truncated = r595_49f400_truncate(&mut text, limit_px, selector, measure);
    Some(R595TextOutcome {
        text,
        draw: R595TextDraw {
            x,
            y,
            selector,
            align,
            color,
        },
        truncated,
    })
}

// ===========================================================================
// 2. sub_519FA0 @ 0x00519FA0 -- 4-dword screen-rect copy through registers
// ===========================================================================
//
// Asm 0x519FA0..0x519FE0 (ret 4):
//   *EDX = EAX[0]; *EBX = EAX[1]; *ECX = EAX[2]; *(stack out) = EAX[3];
//   EAX = stack-out pointer.
// Most callers pass EAX = 0x00853A90 (address of the global screen rect, not
// its contents): e.g. 0x51DCB3 `mov eax,0x853a90`, ECX=&v27 (width),
// EBX=&v26 (height), the stack slot = &v28.  In the dialog path
// 0x51DC70 uses v27 (the third dword, width) as the scale numerator.

/// 0x00853A90..9C in all five gameplay dumps: x0, y0, width, height.
pub const R595_519FA0_RECT_4K: [u32; 4] = [0, 0, 3840, 2160];
/// 0x00853A90..9C in the R593-A dialog snapshot.
pub const R595_519FA0_RECT_DIALOG: [u32; 4] = [0, 0, 640, 480];
/// Destination of the 4th dword is the stack argument; it is also returned.
pub const R595_519FA0_RETURN_SLOT: usize = 3;

/// Destination-register view of the copy: which source word lands where.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595Copied4 {
    /// `*a2` (EDX destination) = src[0]
    pub to_edx: u32,
    /// `*a4` (EBX destination) = src[1]
    pub to_ebx: u32,
    /// `*a3` (ECX destination) = src[2]
    pub to_ecx: u32,
    /// `*a5` (stack destination, also the returned pointer) = src[3]
    pub to_stack: u32,
}

pub const fn r595_519fa0_copy(src: [u32; 4]) -> R595Copied4 {
    R595Copied4 {
        to_edx: src[0],
        to_ebx: src[1],
        to_ecx: src[2],
        to_stack: src[3],
    }
}

// ===========================================================================
// 3. sub_4CEED0 @ 0x004CEED0 -- fixed 16x5 table copy
// ===========================================================================
//
// Asm 0x4CEED0..0x4CEF09:
//   edx = a1*5; edx <<= 5 (a1*160); eax = a2<<5 (a2*32);
//   esi = 0x7CB0CC + a1*160 + a2*32; edi = a3;
//   movsd x4 -> a3[0..4] = src[0..4];
//   EAX remains a2*32 and is returned.
// The function performs no range check; all call sites use a1 in 0..=15 and
// the record selector a2 from sub_4CEE80()+4 (dump cache: at most 1 at tick 559).

/// Raw 0x007CB0CC table copied from `pairfinal.full.bin`.  Layout:
/// `table[a1][a2]` = 4 dwords at byte offset `a1*160 + a2*32` (a1 in 0..16,
/// a2 in 0..5).  All five dumps have this exact table (sha256
/// eae9d4e0d329bf61a85d45ec91aed1ee0520efe2d0ec284434009954c1b54021).
pub const R595_4CEED0_TABLE: [[[u32; 4]; 5]; 16] = [
    [
        [0x00000000, 0x43BF0000, 0x43AB0000, 0x443BC000],
        [0x00000000, 0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x43BF0000, 0x43AB0000, 0x443BC000],
        [0x00000000, 0x43B88000, 0x43C18000, 0x44388000],
        [0x00000000, 0x43B88000, 0x43C18000, 0x44388000],
    ],
    [
        [0x00000000, 0x4535C000, 0x43AB0000, 0x454CD000],
        [0x00000000, 0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x4535C000, 0x43AB0000, 0x454CD000],
        [0x00000000, 0x45361000, 0x43C18000, 0x454D2000],
        [0x00000000, 0x45361000, 0x43C18000, 0x454D2000],
    ],
    [
        [0x00000000, 0x00000000, 0x00000000, 0x00000000],
        [0x44DB6000, 0x45535000, 0x45067000, 0x456F3000],
        [0x00000000, 0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    ],
    [
        [0x00000000, 0x00000000, 0x00000000, 0x00000000],
        [0x44B36000, 0x45598000, 0x44DB6000, 0x456FF000],
        [0x00000000, 0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    ],
    [
        [0x41600000, 0x44AC8000, 0x439B0000, 0x450C4000],
        [0x41600000, 0x44AC8000, 0x439B0000, 0x450C4000],
        [0x41600000, 0x44AC8000, 0x439B0000, 0x450C4000],
        [0x41600000, 0x44AC8000, 0x439B0000, 0x450C4000],
        [0x42C60000, 0x44AC8000, 0x43C60000, 0x450C4000],
    ],
    [
        [0x00000000, 0x454D2000, 0x43AB0000, 0x456F7000],
        [0x00000000, 0x454D2000, 0x43AB0000, 0x456F7000],
        [0x00000000, 0x454D2000, 0x43AB0000, 0x456F7000],
        [0x00000000, 0x454D2000, 0x43C18000, 0x456F7000],
        [0x00000000, 0x454D2000, 0x43C18000, 0x456F7000],
    ],
    [
        [0x44C7A000, 0x4556B000, 0x4506B000, 0x456F7000],
        [0x00000000, 0x00000000, 0x440B8000, 0x43C60000],
        [0x44220000, 0x45574000, 0x44870000, 0x456FF000],
        [0x44C7A000, 0x45574000, 0x4506B000, 0x456FF000],
        [0x441FC000, 0x45574000, 0x4485E000, 0x456FF000],
    ],
    [
        [0x44C46000, 0x00000000, 0x4506C000, 0x43FA0000],
        [0x44C46000, 0x00000000, 0x4506C000, 0x43FA0000],
        [0x43F58000, 0x00000000, 0x44868000, 0x43FA0000],
        [0x44C3C000, 0x00000000, 0x45067000, 0x43FA0000],
        [0x00000000, 0x00000000, 0x00000000, 0x43FA0000],
    ],
    [
        [0x44C46000, 0x00000000, 0x4506C000, 0x44314000],
        [0x44C46000, 0x00000000, 0x4506C000, 0x44314000],
        [0x43F58000, 0x00000000, 0x44868000, 0x44314000],
        [0x44C3C000, 0x00000000, 0x45067000, 0x44314000],
        [0x00000000, 0x00000000, 0x00000000, 0x44314000],
    ],
    [
        [0x45008000, 0x4556F000, 0x4506B000, 0x456FB000],
        [0x00000000, 0x00000000, 0x42C60000, 0x43C60000],
        [0x44740000, 0x4556F000, 0x44866000, 0x456FB000],
        [0x44FDC000, 0x45574000, 0x45051000, 0x456FF000],
        [0x44730000, 0x45574000, 0x4485E000, 0x456FF000],
    ],
    [
        [0x00000000, 0x40A00000, 0x43AB0000, 0x43BB0000],
        [0x00000000, 0x43CA8000, 0x43AB0000, 0x44418000],
        [0x00000000, 0x40A00000, 0x43AB0000, 0x43BB0000],
        [0x00000000, 0x00000000, 0x43C18000, 0x43B88000],
        [0x00000000, 0x00000000, 0x43C18000, 0x43B88000],
    ],
    [
        [0x45008000, 0x00000000, 0x4506B000, 0x00000000],
        [0x44FDC000, 0x00000000, 0x45051000, 0x00000000],
        [0x44740000, 0x00000000, 0x44866000, 0x00000000],
        [0x44FDC000, 0x00000000, 0x45051000, 0x00000000],
        [0x44730000, 0x00000000, 0x4485E000, 0x00000000],
    ],
    [
        [0x43AF8000, 0x454D2000, 0x43E58000, 0x456F7000],
        [0x43AF8000, 0x454D2000, 0x43E58000, 0x456F7000],
        [0x43AF8000, 0x454D2000, 0x43E58000, 0x456F7000],
        [0x43C18000, 0x454D2000, 0x43F78000, 0x456F7000],
        [0x43C18000, 0x454D2000, 0x43F78000, 0x456F7000],
    ],
    [
        [0x43AF8000, 0x454D2000, 0x43E58000, 0x456F7000],
        [0x43AF8000, 0x454D2000, 0x43E58000, 0x456F7000],
        [0x43AF8000, 0x454D2000, 0x43E58000, 0x456F7000],
        [0x43C18000, 0x454D2000, 0x43F78000, 0x456F7000],
        [0x43C18000, 0x454D2000, 0x43F78000, 0x456F7000],
    ],
    [
        [0x44124000, 0x41600000, 0x44A34000, 0x44378000],
        [0x44124000, 0x41600000, 0x44A34000, 0x44378000],
        [0x43B88000, 0x41100000, 0x445EC000, 0x44094000],
        [0x43D38000, 0x00000000, 0x4470C000, 0x44388000],
        [0x43D38000, 0x00000000, 0x4470C000, 0x44388000],
    ],
    [
        [0x43EA0000, 0x455C0000, 0x44100000, 0x456FB000],
        [0x43EA0000, 0x455C0000, 0x44100000, 0x456FB000],
        [0x43EA0000, 0x455C0000, 0x44100000, 0x456FB000],
        [0x43F78000, 0x455C5000, 0x4416C000, 0x456FF000],
        [0x43F78000, 0x455C5000, 0x4416C000, 0x456FF000],
    ],
];

/// What the original leaves in EAX (the return value) and in `*a3`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595Record4 {
    pub copied: [u32; 4],
    /// `a2 << 5` (the return register after the four `movsd`s).
    pub eax: u32,
}

/// Safe model of the copy: returns None where the original would read out of
/// bounds (the asm has no bounds check).
pub fn r595_4ceed0_copy(table: &[[[u32; 4]; 5]; 16], a1: usize, a2: usize) -> Option<R595Record4> {
    let row = table.get(a1)?;
    let copied = *row.get(a2)?;
    Some(R595Record4 {
        copied,
        eax: (a2 as u32).wrapping_mul(32),
    })
}

// ===========================================================================
// 4. sub_54CFA0 @ 0x0054CFA0 -- backward linear lookup in a 4CC directory
// ===========================================================================
//
// Asm 0x54CFA0..0x54CFD7:
//   count = *(u32*)(a1+8); key = *(u32*)a2;
//   if count == 0 return 0;
//   for (i = count; ; ) { i--; if (i == 0) break; if (key == entry[i].key) break; }
//   if (key == entry[i].key) return a1 + entry[i].offset; else return 0;
// Entry i is 8 bytes at a1+16+8*i: (u32 fourcc, u32 byte offset).
// Because the scan starts at the last entry, duplicate keys resolve to the
// HIGHEST index.  The dialog snapshot's dword_729290 points at a SHPI-like
// directory (magic 0x49504853, count 324 at +8) and exercises this shape.

pub const R595_54CFA0_TABLE_BASE: u32 = 0x0321_D740;
pub const R595_54CFA0_TABLE_MAGIC: u32 = 0x4950_4853; // "SHPI" at +0
pub const R595_54CFA0_TABLE_COUNT: usize = 324;
pub const R595_54CFA0_FIRST_KEY: u32 = 0x3267_6267; // bytes "gbg2"
pub const R595_54CFA0_FIRST_RESULT: u32 = 0x0321_E170; // base + 0xA30
pub const R595_54CFA0_LAST_KEY: u32 = 0x6E6F_6472; // bytes "rdon"
pub const R595_54CFA0_LAST_RESULT: u32 = 0x0389_CB68; // base + 0x67F428
pub const R595_54CFA0_DUP_KEY: u32 = 0x7469_6C72; // bytes "rlit" at entries 15 and 27
pub const R595_54CFA0_DUP_LAST_INDEX: usize = 27;
pub const R595_54CFA0_DUP_LAST_OFFSET: u32 = 0x0043_6F60;

/// `(key, offset)` entries in on-disk/file order, copied from the dialog
/// snapshot table at 0x0321D740+16.  The Python verifier re-reads all 324.
pub const R595_54CFA0_ENTRIES: [(u32, u32); 324] = [
    (0x32676267, 0x00000A30),
    (0x67626E67, 0x00096A40),
    (0x67626D6D, 0x0012CA50),
    (0x62676963, 0x001C2A60),
    (0x67627263, 0x00258A70),
    (0x316E6762, 0x002EEA80),
    (0x67626974, 0x00384A90),
    (0x67616C70, 0x0041AAA0),
    (0x73736C70, 0x0041EAB0),
    (0x73616C70, 0x00420AC0),
    (0x30616C70, 0x00424AD0),
    (0x31616C70, 0x00425AE0),
    (0x33616C70, 0x00426AF0),
    (0x61626363, 0x00427B00),
    (0x61796363, 0x00427FB0),
    (0x74696C72, 0x00428460),
    (0x74696C64, 0x00428838),
    (0x31726179, 0x00428BE8),
    (0x31707579, 0x00429098),
    (0x31707562, 0x004291C8),
    (0x33306B62, 0x004292F8),
    (0x316E6479, 0x0042BAE0),
    (0x316E6462, 0x0042BC10),
    (0x72617974, 0x0042BD40),
    (0x72616272, 0x0042BED8),
    (0x72616262, 0x0042F9B0),
    (0x72616267, 0x00433488),
    (0x74696C72, 0x00436F60),
    (0x74696C61, 0x004370E0),
    (0x6F6C6772, 0x00437248),
    (0x6F6C6761, 0x00437B58),
    (0x74696C67, 0x00438468),
    (0x6F6C6767, 0x004385C8),
    (0x67616C66, 0x00438ED8),
    (0x39746E69, 0x004392E8),
    (0x38746E69, 0x004395F0),
    (0x37746E69, 0x00439800),
    (0x36746E69, 0x004399F0),
    (0x35746E69, 0x00439C00),
    (0x34746E69, 0x00439E30),
    (0x33746E69, 0x0043A060),
    (0x32746E69, 0x0043A250),
    (0x31746E69, 0x0043A460),
    (0x69746E69, 0x0043A670),
    (0x68746E69, 0x0043B910),
    (0x67746E69, 0x0043C7A8),
    (0x66746E69, 0x0043D5C8),
    (0x65746E69, 0x0043E3E8),
    (0x64746E69, 0x0043F208),
    (0x63746E69, 0x004400A0),
    (0x62746E69, 0x00440EC0),
    (0x61746E69, 0x00441DD8),
    (0x69727479, 0x00442C70),
    (0x67646162, 0x00442EF0),
    (0x316C6579, 0x00443288),
    (0x6C656577, 0x00448488),
    (0x31747562, 0x00448858),
    (0x32747562, 0x00449648),
    (0x33747562, 0x0044A328),
    (0x34747562, 0x0044A858),
    (0x35747562, 0x0044AD88),
    (0x36747562, 0x0044B2B8),
    (0x316C6763, 0x0044BF98),
    (0x326C6763, 0x0044CBE8),
    (0x31616475, 0x00450180),
    (0x32616475, 0x004506A0),
    (0x33616475, 0x00450BC0),
    (0x34616475, 0x00450DD0),
    (0x31616464, 0x00450FE0),
    (0x31306B62, 0x004511F0),
    (0x32306B62, 0x00451D80),
    (0x33306B62, 0x00452910),
    (0x31306272, 0x004550F8),
    (0x32306272, 0x00457B68),
    (0x33306272, 0x00458F30),
    (0x34306272, 0x00459B70),
    (0x35306272, 0x0045AF68),
    (0x6C676272, 0x0045BC88),
    (0x316E646E, 0x00460DF0),
    (0x3168646E, 0x00461BE0),
    (0x3130626D, 0x004629D0),
    (0x3230626D, 0x00463D30),
    (0x32616464, 0x00465090),
    (0x33616464, 0x004652A0),
    (0x69623233, 0x004654B0),
    (0x76616873, 0x00466100),
    (0x63616873, 0x00467110),
    (0x31306772, 0x00468120),
    (0x32306772, 0x004683C0),
    (0x33306772, 0x00468638),
    (0x34306772, 0x004689A0),
    (0x35306772, 0x00468F90),
    (0x36306772, 0x00469550),
    (0x37306772, 0x004699B0),
    (0x38306772, 0x00469D38),
    (0x39306772, 0x0046A008),
    (0x30316772, 0x0046A290),
    (0x31316772, 0x0046A510),
    (0x32316772, 0x0046A838),
    (0x33316772, 0x0046ACC0),
    (0x34316772, 0x0046B1B8),
    (0x6C746270, 0x0046B748),
    (0x6E746270, 0x0046E088),
    (0x64746270, 0x004709C8),
    (0x34316C67, 0x00472B58),
    (0x33316C67, 0x00476B68),
    (0x32316C67, 0x0047AB78),
    (0x31316C67, 0x0047EB88),
    (0x30316C67, 0x00482B98),
    (0x37306C67, 0x00486BA8),
    (0x36306C67, 0x0048ABB8),
    (0x35306C67, 0x0048EBC8),
    (0x34306C67, 0x00492BD8),
    (0x33306C67, 0x00496BE8),
    (0x32306C67, 0x0049ABF8),
    (0x31306C67, 0x0049EC08),
    (0x30306270, 0x004A2C18),
    (0x32306270, 0x004A2D70),
    (0x33306270, 0x004A2EF0),
    (0x31306270, 0x004A3070),
    (0x34306270, 0x004AC300),
    (0x32316968, 0x004AC458),
    (0x32306968, 0x004AC898),
    (0x33306968, 0x004ACCD8),
    (0x34306968, 0x004AD118),
    (0x35306968, 0x004AD558),
    (0x36306968, 0x004AD998),
    (0x37306968, 0x004ADDD8),
    (0x38306968, 0x004AE218),
    (0x39306968, 0x004AE658),
    (0x30316968, 0x004AEA98),
    (0x31316968, 0x004AEED8),
    (0x31306968, 0x004AF318),
    (0x33316968, 0x004AF758),
    (0x34316968, 0x004AFB98),
    (0x35316968, 0x004AFFD8),
    (0x36316968, 0x004B0418),
    (0x3376656C, 0x004B0858),
    (0x3276656C, 0x004BA320),
    (0x3176656C, 0x004C2A30),
    (0x31626472, 0x004CA848),
    (0x3162726F, 0x004CA888),
    (0x31726262, 0x004CA8C8),
    (0x31626C6D, 0x004CAEA0),
    (0x31626C64, 0x004CB0B0),
    (0x6F4E6B42, 0x004CB2C0),
    (0x69486B42, 0x004D5098),
    (0x6F4E6C53, 0x004DEE70),
    (0x69486C53, 0x004DF768),
    (0x6C476C53, 0x004DFCC0),
    (0x6C476F42, 0x004E0CD8),
    (0x526C4742, 0x004E55E0),
    (0x4C6C4742, 0x004E6230),
    (0x52694842, 0x004E6E80),
    (0x4C694842, 0x004E7290),
    (0x35746269, 0x004E76A0),
    (0x326C6769, 0x004E79D0),
    (0x31306269, 0x004EC2D8),
    (0x32306269, 0x004ED438),
    (0x32616C70, 0x004EE598),
    (0x326C6769, 0x004EF5A8),
    (0x31306269, 0x004F2B40),
    (0x32306269, 0x004F3EA0),
    (0x35746269, 0x004F5200),
    (0x486B4246, 0x004F5730),
    (0x20646552, 0x004FF508),
    (0x63726963, 0x00500840),
    (0x6F6E5F42, 0x00500C50),
    (0x69685F42, 0x00500E58),
    (0x6C675F42, 0x00501060),
    (0x6579614C, 0x00501A10),
    (0x77656E46, 0x0050B7E8),
    (0x77656E44, 0x005155C0),
    (0x62206C42, 0x0051F398),
    (0x20726142, 0x00529170),
    (0x72614246, 0x0052BBB0),
    (0x69687274, 0x0052E5F0),
    (0x6D6E696B, 0x0053B620),
    (0x6968696B, 0x0053D470),
    (0x6D6E7368, 0x0053F2C0),
    (0x69687368, 0x00541278),
    (0x6D6E6974, 0x005432E0),
    (0x69686974, 0x00545298),
    (0x30303067, 0x00547250),
    (0x31303067, 0x00549660),
    (0x32303067, 0x0054BA70),
    (0x33303067, 0x0054DE80),
    (0x34303067, 0x00550290),
    (0x35303067, 0x005526A0),
    (0x36303067, 0x00554AB0),
    (0x37303067, 0x00556EC0),
    (0x38303067, 0x005592D0),
    (0x39303067, 0x0055B6E0),
    (0x30313067, 0x0055DAF0),
    (0x31313067, 0x0055FF00),
    (0x32313067, 0x00562310),
    (0x33313067, 0x00564720),
    (0x34313067, 0x00566B30),
    (0x35313067, 0x00568F40),
    (0x3030307A, 0x0056B350),
    (0x3130307A, 0x0056D760),
    (0x3230307A, 0x0056FB70),
    (0x3330307A, 0x00571F80),
    (0x3430307A, 0x00574390),
    (0x3530307A, 0x005767A0),
    (0x3630307A, 0x00578BB0),
    (0x3730307A, 0x0057AFC0),
    (0x3830307A, 0x0057D3D0),
    (0x3930307A, 0x0057F7E0),
    (0x3031307A, 0x00581BF0),
    (0x3131307A, 0x00584000),
    (0x3231307A, 0x00586410),
    (0x3331307A, 0x00588820),
    (0x3431307A, 0x0058AC30),
    (0x3531307A, 0x0058D040),
    (0x30303062, 0x0058F450),
    (0x31303062, 0x00591860),
    (0x32303062, 0x00593C70),
    (0x33303062, 0x00596080),
    (0x34303062, 0x00598490),
    (0x35303062, 0x0059A8A0),
    (0x36303062, 0x0059CCB0),
    (0x37303062, 0x0059F0C0),
    (0x38303062, 0x005A14D0),
    (0x39303062, 0x005A38E0),
    (0x30313062, 0x005A5CF0),
    (0x31313062, 0x005A8100),
    (0x32313062, 0x005AA510),
    (0x33313062, 0x005AC920),
    (0x34313062, 0x005AED30),
    (0x35313062, 0x005B1140),
    (0x30303073, 0x005B3550),
    (0x31303073, 0x005B5960),
    (0x32303073, 0x005B7D70),
    (0x33303073, 0x005BA180),
    (0x34303073, 0x005BC590),
    (0x35303073, 0x005BE9A0),
    (0x36303073, 0x005C0DB0),
    (0x37303073, 0x005C31C0),
    (0x38303073, 0x005C55D0),
    (0x39303073, 0x005C79E0),
    (0x30313073, 0x005C9DF0),
    (0x31313073, 0x005CC200),
    (0x32313073, 0x005CE610),
    (0x33313073, 0x005D0A20),
    (0x34313073, 0x005D2E30),
    (0x35313073, 0x005D5240),
    (0x75705F42, 0x005D7650),
    (0x6F726353, 0x005DB3E0),
    (0x69726F48, 0x005DB870),
    (0x74726556, 0x005DDB60),
    (0x6E697073, 0x005DE620),
    (0x72617053, 0x005DF358),
    (0x6C675F73, 0x005DFBB0),
    (0x69685F73, 0x005E3BC0),
    (0x5F5F5F42, 0x005E48F8),
    (0x685F5F42, 0x005E7428),
    (0x675F5F42, 0x005EA198),
    (0x666F5F4C, 0x005ED880),
    (0x6C675F4C, 0x005EDF78),
    (0x33626C67, 0x005EE670),
    (0x31626C67, 0x005F2E80),
    (0x32626C67, 0x005F7690),
    (0x30626C67, 0x005FBEA0),
    (0x74696877, 0x006006B0),
    (0x6C616574, 0x00600A38),
    (0x48696C53, 0x00600DC0),
    (0x64696C53, 0x00603380),
    (0x47736C50, 0x00605490),
    (0x476E694D, 0x006060E0),
    (0x486E694D, 0x00606D30),
    (0x48617453, 0x00607140),
    (0x72617453, 0x0060C6E0),
    (0x38686D63, 0x006117F0),
    (0x38676D63, 0x00611CA0),
    (0x30676D63, 0x00612740),
    (0x31676D63, 0x00613390),
    (0x32676D63, 0x00613FE0),
    (0x33676D63, 0x00614C30),
    (0x34676D63, 0x00615880),
    (0x35676D63, 0x006164D0),
    (0x36676D63, 0x00617120),
    (0x37676D63, 0x00617D70),
    (0x32686D63, 0x006189C0),
    (0x33686D63, 0x00618DD0),
    (0x34686D63, 0x006191E0),
    (0x35686D63, 0x006195F0),
    (0x36686D63, 0x00619A00),
    (0x37686D63, 0x00619E10),
    (0x30686D63, 0x0061A220),
    (0x31686D63, 0x0061A630),
    (0x696C7274, 0x0061AA40),
    (0x69727274, 0x00628448),
    (0x68757062, 0x00635E50),
    (0x48736C50, 0x00639BE0),
    (0x426E6150, 0x00639FF0),
    (0x4C6E6150, 0x0063C2F8),
    (0x536E6150, 0x0063E410),
    (0x546E6150, 0x0063F368),
    (0x35616475, 0x00645690),
    (0x35616464, 0x006458A0),
    (0x68706F74, 0x00645AB0),
    (0x6B627378, 0x006518D8),
    (0x30307378, 0x00654D80),
    (0x31307378, 0x00658448),
    (0x32307378, 0x0065B6D0),
    (0x33307378, 0x0065DEB8),
    (0x34307378, 0x0065F5A0),
    (0x35307378, 0x0065FA78),
    (0x36307378, 0x00661160),
    (0x37307378, 0x00663948),
    (0x38307378, 0x00666BD0),
    (0x39307378, 0x0066A298),
    (0x30317378, 0x0066D520),
    (0x31317378, 0x0066FD08),
    (0x32317378, 0x006713F0),
    (0x33317378, 0x006718C8),
    (0x34317378, 0x00672FB0),
    (0x35317378, 0x00675798),
    (0x64646162, 0x00678A20),
    (0x646C6877, 0x00678DB8),
    (0x6B73666E, 0x00679188),
    (0x666F6472, 0x0067F1A8),
    (0x6E6F6472, 0x0067F428),
];

/// Backward linear scan identical to the original loop.  Returns the absolute
/// target VA (`base + offset`) or `None` for a miss / empty directory.
pub fn r595_54cfa0_lookup(base: u32, entries: &[(u32, u32)], key: u32) -> Option<u32> {
    for &(entry_key, offset) in entries.iter().rev() {
        if entry_key == key {
            return Some(base.wrapping_add(offset));
        }
    }
    None
}

// ===========================================================================
// 5. sub_451090 @ 0x00451090 -- category-4 wrapper of sub_450EC0
// ===========================================================================
//
// Asm 0x451090..0x4510BC saves the four register arguments and calls
//   0x450EC0(EAX=4, EDX=a1, ECX=a4, EBX=a2, stack=a3)
// then returns its EAX.  Decompiled as `sub_450EC0(4, a1, a4, a2, a3)`.
//
// sub_450EC0 uses twice the per-class key arity `dword_5B0718[class]`:
//   `v11 = dword_5B0718[a1]`; first key check uses *a5==*a2 when a2 != null;
//   second key check is enabled iff v11 > 1 and a4 != null: a5[1]==*a4.
// For class 4 the dump says arity 2 and key globals dword_7C4B80=1,
// dword_7C4CE0=1 are what every gameplay caller passes.

pub const R595_451090_CATEGORY: u32 = 4;
/// dword_5B0718[0..8] in all five dumps:
/// [1,2,2,2,2,1,1,0x28]; index 4 = 2.
pub const R595_451090_CLASS_ARITY: [u32; 8] = [1, 2, 2, 2, 2, 1, 1, 0x28];
pub const R595_451090_ARITY_FROM_DUMP: u32 = 2;
pub const R595_451090_DUMP_KEY1: u32 = 1; // dword_7C4B80
pub const R595_451090_DUMP_KEY2: u32 = 1; // dword_7C4CE0

/// Arguments as seen by sub_450EC0 after sub_451090's register shuffle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595Call450EC0 {
    pub category: u32,
    /// EDX -> sub_450EC0 a2: pointer to first key dword.
    pub key1_ptr: u32,
    /// EBX -> sub_450EC0 a4: pointer to second key dword (or 0).
    pub key2_ptr: u32,
    /// ECX -> sub_450EC0 a3: ordinal of the matching record (0 = first).
    pub match_ordinal: u32,
    /// stack -> sub_450EC0 a5: output record / key pair pointer.
    pub out_ptr: u32,
}

/// Exact register mapping observed in the asm at 0x451090..0x4510B4.
pub const fn r595_451090_dispatch(eax: u32, edx: u32, ecx: u32, ebx: u32) -> R595Call450EC0 {
    R595Call450EC0 {
        category: R595_451090_CATEGORY,
        key1_ptr: eax,
        key2_ptr: edx,
        match_ordinal: ebx,
        out_ptr: ecx,
    }
}

/// The key-filter predicate of sub_450EC0 (lines `if (*a5 != 0) { ... }`):
/// the record head must be non-zero; the first key is compared when key1 is
/// non-null; the second only when `arity > 1` and key2 is non-null.
pub fn r595_450ec0_record_passes(
    arity: u32,
    record: [u32; 2],
    key1: Option<u32>,
    key2: Option<u32>,
) -> bool {
    if record[0] == 0 {
        return false;
    }
    let first_ok = match key1 {
        Some(k) => k == record[0],
        None => true,
    };
    let second_ok = arity <= 1
        || match key2 {
            Some(k) => k == record[1],
            None => true,
        };
    first_ok && second_ok
}

// ===========================================================================
// 6. sub_555510 @ 0x00555510 -- push a critical-section node onto the freelist
// ===========================================================================
//
// Asm 0x555510..0x55553B:
//   if (node == 0) return node (EAX=0, nothing touched);
//   push node; call [0x58F4E4] (DeleteCriticalSection);
//   old_head = dword_5C4750;
//   *(u32*)(node+0x1C) = 0x46524545;
//   dword_5C4750 = node;
//   *(u32*)(node+0x18) = old_head;
//   return old_head.
// All five gameplay dumps contain the resulting 104-node freelist:
// node+0x1C == 0x46524545, node+0x18 == node-0x20, head-> ... -> tail.

pub const R595_555510_MAGIC: u32 = 0x4652_4545;
pub const R595_555510_CHAIN_LEN: usize = 104;
/// dword_5C4750 in pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2.
pub const R595_555510_HEADS: [u32; 5] = [
    0x00B4_0CE0,
    0x001F_0CE0,
    0x001F_0CE0,
    0x028F_0CE0,
    0x001F_0CE0,
];
/// Every head's +0x18 link in the dump is head-0x20 (next node).
pub const R595_555510_NEXT_STRIDE: u32 = 0x20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595FreeResult {
    /// EAX on return: old head (or 0 when node is null).
    pub returned_old_head: u32,
    /// Post-call dword_5C4750 value.
    pub new_head: u32,
    pub node_next: u32,
    pub node_magic: Option<u32>,
    pub delete_called: bool,
}

pub fn r595_555510_release(old_head: u32, node: u32) -> R595FreeResult {
    if node == 0 {
        return R595FreeResult {
            returned_old_head: 0,
            new_head: old_head,
            node_next: 0,
            node_magic: None,
            delete_called: false,
        };
    }
    R595FreeResult {
        returned_old_head: old_head,
        new_head: node,
        node_next: old_head,
        node_magic: Some(R595_555510_MAGIC),
        delete_called: true,
    }
}

// ===========================================================================
// 7. sub_484B80 @ 0x00484B80 -- HUD/dialog state reset + sub_484B70
// ===========================================================================
//
// Asm 0x484B80..0x484BA7:
//   dword_726BF4 = 0; dword_726C18 = 0; byte_726C10 = 0; dword_726C14 = 0;
//   call 0x484B70.  sub_484B70 @0x484B70 is `dword_726C9C[0] = 255` (0xFF).
// All five dumps and the dialog snapshot hold the post-state
// 0,0,0,0, 255 at 0x726BF4,0x726C18,0x726C10,0x726C14,0x726C9C.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595UiResetState {
    pub dword_726bf4: u32,
    pub dword_726c18: u32,
    pub byte_726c10: u8,
    pub dword_726c14: u32,
    pub dword_726c9c: u32,
}

/// Post-state read from all five gameplay dumps and the R593-A dialog snapshot.
pub const R595_484B80_DUMP_POST: R595UiResetState = R595UiResetState {
    dword_726bf4: 0,
    dword_726c18: 0,
    byte_726c10: 0,
    dword_726c14: 0,
    dword_726c9c: 255,
};

/// sub_484B70's only effect.
pub fn r595_484b70_alpha(slot: &mut u32) {
    *slot = 255;
}

/// The four zero stores followed by sub_484B70.
pub fn r595_484b80_reset(state: &mut R595UiResetState) {
    state.dword_726bf4 = 0;
    state.dword_726c18 = 0;
    state.byte_726c10 = 0;
    state.dword_726c14 = 0;
    r595_484b70_alpha(&mut state.dword_726c9c);
}

// ===========================================================================
// 8. sub_472EA0 @ 0x00472EA0 -- category flag from cached record at +888
// ===========================================================================
//
// Asm 0x472EA0..0x472EC3:
//   eax = sub_4734F0(eax); return *(u32*)(eax + 0x378) & 0x10;
// sub_4734F0: a1 <0 or >49 -> 0; else if dword_68A094[a1] != 0 return it;
// otherwise enumerate with sub_471EE0/sub_471F20, cache and return.
// All five dumps have 23 cached pointers (indices 0..22), 23..49 zero.
// The 23 cached records' +0x378 dwords and the resulting masks are below.

pub const R595_472EA0_FIELD_OFFSET: u32 = 0x378; // 888 decimal
pub const R595_472EA0_FLAG_MASK: u32 = 0x10;
pub const R595_472EA0_CACHE_SLOTS: usize = 50;
pub const R595_472EA0_CACHE_NONZERO: usize = 23;

/// dword_68A094[0..23] in `pairfinal.full.bin` (the heap base differs in the
/// other four captures; their 23 cached pointers have the same shape/offsets).
pub const R595_472EA0_CACHE_PTRS: [u32; 23] = [
    0x052E_F880,
    0x052F_02B8,
    0x052E_F000,
    0x052E_E790,
    0x052F_0D28,
    0x052F_1778,
    0x052F_3458,
    0x052F_2A60,
    0x052F_3E90,
    0x052F_21D8,
    0x052F_5120,
    0x052F_5B20,
    0x052F_64F8,
    0x052F_6F30,
    0x052F_ADF8,
    0x052F_7980,
    0x052F_83C0,
    0x052F_8C28,
    0x052F_9490,
    0x052F_9D08,
    0x052F_A580,
    0x052F_B840,
    0x052F_48B0,
];

/// *(u32*)(R595_472EA0_CACHE_PTRS[i] + 0x378) in all five dumps.
pub const R595_472EA0_FIELDS_888: [u32; 23] = [
    0x3802, 0x3902, 0xC103, 0xC003, 0x3902, 0x3902, 0x38A2, 0x3AA2, 0x3902, 0x4001, 0x3802, 0x7802,
    0x7822, 0x3922, 0x3902, 0x2802, 0x4012, 0x4013, 0x4012, 0x4013, 0x4011, 0x4012, 0x4020,
];

/// field & 0x10 for every cached index: only indices 16..=21 are non-zero.
pub const R595_472EA0_EXPECTED_MASKS: [u32; 23] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0,
];

/// Live caller sub_48B720 reads dword_7C4B40 / dword_7C4B94 and stores the
/// results to dword_728CC8 / dword_728CCC.  All five dumps: 10, 0 -> 0, 0.
pub const R595_472EA0_RUNTIME_INDEX_A: u32 = 10;
pub const R595_472EA0_RUNTIME_INDEX_B: u32 = 0;
pub const R595_472EA0_RUNTIME_RESULT_A: u32 = 0;
pub const R595_472EA0_RUNTIME_RESULT_B: u32 = 0;

/// `*(u32*)(record + 888) & 0x10` (asm `mov eax,[eax+0x378]; and eax,0x10`).
pub const fn r595_472ea0_from_field(field_at_888: u32) -> u32 {
    field_at_888 & R595_472EA0_FLAG_MASK
}

/// Bounds part of sub_4734F0: a1 must be in 0..=49; otherwise it returns 0.
pub const fn r595_4734f0_index_in_range(index: i32) -> bool {
    index >= 0 && index <= 49
}

#[cfg(test)]
mod tests {
    use super::*;

    // ------------------------------------------------------------------ 49F4F0
    #[test]
    fn r595_49f4f0_literals_and_title_match_dump() {
        assert_eq!(R595_49F4F0_LITERAL_FOUR_DOTS, b"....");
        assert_eq!(R595_49F4F0_LITERAL_THREE_DOTS, b"...");
        assert_eq!(R595_49F4F0_LITERAL_FOUR_DOTS.len(), 4);
        assert_eq!(R595_49F4F0_LITERAL_THREE_DOTS.len(), 3);
        assert_eq!(R595_49F4F0_DIALOG_TITLE, b"Select race type:");
        assert_eq!(R595_49F4F0_DIALOG_TITLE.len(), 17);
        assert_eq!(R595_49F4F0_DIALOG_WIDTH, 85);
        assert_eq!(R595_49F4F0_CALLER_LIMIT_44FB80, 90);
        assert!(R595_49F4F0_DIALOG_WIDTH < R595_49F4F0_CALLER_LIMIT_44FB80);
        assert_eq!(
            R595_49F4F0_DIALOG_X - R595_49F4F0_DIALOG_WIDTH / 2,
            R595_49F4F0_DIALOG_FINAL_X
        );
    }

    #[test]
    fn r595_49f4f0_dialog_title_no_truncation_forwards_unchanged() {
        let measure = |s: &[u8], selector: i32| -> i32 {
            assert_eq!(selector, R595_49F4F0_DIALOG_SELECTOR);
            assert_eq!(s, R595_49F4F0_DIALOG_TITLE);
            R595_49F4F0_DIALOG_WIDTH
        };
        let out = r595_49f4f0_run(
            Some(R595_49F4F0_DIALOG_TITLE),
            R595_49F4F0_DIALOG_X,
            R595_49F4F0_DIALOG_Y,
            R595_49F4F0_DIALOG_SELECTOR,
            R595_49F4F0_DIALOG_ALIGN,
            R595_49F4F0_DIALOG_COLOR,
            R595_49F4F0_CALLER_LIMIT_44FB80,
            &measure,
        )
        .expect("non-null text pointer");
        assert!(!out.truncated);
        assert_eq!(out.text, R595_49F4F0_DIALOG_TITLE);
        assert_eq!(
            out.draw,
            R595TextDraw {
                x: 330,
                y: 146,
                selector: 0,
                align: 2,
                color: 0x2834_F9D5,
            }
        );
    }

    #[test]
    fn r595_49f4f0_truncation_loop_and_suffix_literals() {
        // Synthetic measure to isolate the shrink loop: 10 px/char, "...."=40.
        let measure = |s: &[u8], selector: i32| -> i32 {
            assert_eq!(selector, 3);
            (s.len() as i32) * 10
        };
        let mut text = b"ABCDEFGH".to_vec();
        assert!(r595_49f400_truncate(&mut text, 80, 3, &measure));
        assert_eq!(text, b"ABCD...");

        // The dumped dialog title + dumped suffix literal; a zero limit forces
        // the loop to empty the text regardless of the glyph widths because
        // every measured width is non-negative.
        let measure = |s: &[u8], selector: i32| -> i32 {
            assert_eq!(selector, R595_49F4F0_DIALOG_SELECTOR);
            (s.len() as i32) * 10
        };
        let out = r595_49f4f0_run(
            Some(R595_49F4F0_DIALOG_TITLE),
            330,
            146,
            0,
            2,
            0x2834_F9D5,
            0,
            &measure,
        )
        .unwrap();
        assert!(out.truncated);
        assert_eq!(out.text, R595_49F4F0_LITERAL_THREE_DOTS);
    }

    #[test]
    fn r595_49f4f0_null_and_nul_terminated_copy() {
        let measure = |s: &[u8], _selector: i32| -> i32 { (s.len() as i32) * 10 };
        assert_eq!(
            r595_49f4f0_run(None, 1, 2, 0, 0, 0xFFFFFFFF, 100, &measure),
            None
        );
        let out =
            r595_49f4f0_run(Some(b"ABC\0tail"), 11, 22, 0, 0, 0x11223344, 100, &measure).unwrap();
        assert_eq!(out.text, b"ABC");
        assert!(!out.truncated);
        assert_eq!(out.draw.y, 22);
    }

    // ------------------------------------------------------------------ 519FA0
    #[test]
    fn r595_519fa0_dump_screen_rect_register_copy() {
        let c = r595_519fa0_copy(R595_519FA0_RECT_4K);
        assert_eq!(
            (c.to_edx, c.to_ebx, c.to_ecx, c.to_stack),
            (0, 0, 3840, 2160)
        );
        assert_eq!(c.to_ecx, 3840); // pairfinal_state.json display.screen_width
        assert_eq!(c.to_stack, 2160); // display.screen_height
        assert_eq!(R595_519FA0_RETURN_SLOT, 3);
        let d = r595_519fa0_copy(R595_519FA0_RECT_DIALOG);
        assert_eq!((d.to_edx, d.to_ebx, d.to_ecx, d.to_stack), (0, 0, 640, 480));
    }

    // ------------------------------------------------------------------ 4CEED0
    #[test]
    fn r595_4ceed0_all_dump_table_slots_match() {
        for a1 in 0..16 {
            for a2 in 0..5 {
                let r = r595_4ceed0_copy(&R595_4CEED0_TABLE, a1, a2).unwrap();
                assert_eq!(r.eax, (a2 as u32) * 32, "return EAX = 32*a2");
                assert_eq!(r.copied, R595_4CEED0_TABLE[a1][a2]);
            }
        }
        let r = r595_4ceed0_copy(&R595_4CEED0_TABLE, 0, 0).unwrap();
        assert_eq!(r.eax, 0);
        assert_eq!(r.copied, [0, 0x43BF_0000, 0x43AB_0000, 0x443B_C000]);
        let r = r595_4ceed0_copy(&R595_4CEED0_TABLE, 0, 3).unwrap();
        assert_eq!(r.eax, 96);
        assert_eq!(r.copied, [0, 0x43B8_8000, 0x43C1_8000, 0x4438_8000]);
        let r = r595_4ceed0_copy(&R595_4CEED0_TABLE, 4, 4).unwrap();
        assert_eq!(r.eax, 128);
        assert_eq!(
            r.copied,
            [0x42C6_0000, 0x44AC_8000, 0x43C6_0000, 0x450C_4000]
        );
        let r = r595_4ceed0_copy(&R595_4CEED0_TABLE, 15, 4).unwrap();
        assert_eq!(r.eax, 128);
        assert_eq!(
            r.copied,
            [0x43F7_8000, 0x455C_5000, 0x4416_C000, 0x456F_F000]
        );
        // Safe model refuses what the original reads out of bounds.
        assert_eq!(r595_4ceed0_copy(&R595_4CEED0_TABLE, 16, 0), None);
        assert_eq!(r595_4ceed0_copy(&R595_4CEED0_TABLE, 0, 5), None);
    }

    #[test]
    fn r595_4ceed0_rows_decode_as_f32_bits_from_dump() {
        let r = r595_4ceed0_copy(&R595_4CEED0_TABLE, 0, 0).unwrap();
        assert_eq!(r.copied[1].to_le_bytes(), 382.0_f32.to_bits().to_le_bytes());
        assert_eq!(f32::from_bits(r.copied[2]), 342.0);
        assert_eq!(f32::from_bits(r.copied[3]), 751.0);
        let r = r595_4ceed0_copy(&R595_4CEED0_TABLE, 4, 4).unwrap();
        assert_eq!(
            r.copied.map(f32::from_bits),
            [99.0_f32, 1380.0, 396.0, 2244.0]
        );
    }

    // ------------------------------------------------------------------ 54CFA0
    #[test]
    fn r595_54cfa0_dialog_snapshot_table_lookup() {
        assert_eq!(R595_54CFA0_TABLE_COUNT, R595_54CFA0_ENTRIES.len());
        assert_eq!(R595_54CFA0_TABLE_COUNT, 324);
        assert_eq!(R595_54CFA0_ENTRIES[0], (0x3267_6267, 0xA30));
        assert_eq!(
            R595_54CFA0_ENTRIES[R595_54CFA0_TABLE_COUNT - 1],
            (0x6E6F_6472, 0x67F4_28)
        );
        assert_eq!(
            r595_54cfa0_lookup(
                R595_54CFA0_TABLE_BASE,
                &R595_54CFA0_ENTRIES,
                R595_54CFA0_FIRST_KEY
            ),
            Some(R595_54CFA0_FIRST_RESULT)
        );
        assert_eq!(
            r595_54cfa0_lookup(
                R595_54CFA0_TABLE_BASE,
                &R595_54CFA0_ENTRIES,
                R595_54CFA0_LAST_KEY
            ),
            Some(R595_54CFA0_LAST_RESULT)
        );
        assert_eq!(
            r595_54cfa0_lookup(R595_54CFA0_TABLE_BASE, &R595_54CFA0_ENTRIES, 0xDEAD_BEEF),
            None
        );
        assert_eq!(
            r595_54cfa0_lookup(R595_54CFA0_TABLE_BASE, &[], R595_54CFA0_FIRST_KEY),
            None
        );
        // Every actual entry: the return equals the LAST occurrence of its key.
        for &(key, _) in R595_54CFA0_ENTRIES.iter() {
            let (_, last_off) = *R595_54CFA0_ENTRIES
                .iter()
                .rev()
                .find(|(k, _)| *k == key)
                .unwrap();
            assert_eq!(
                r595_54cfa0_lookup(R595_54CFA0_TABLE_BASE, &R595_54CFA0_ENTRIES, key),
                Some(R595_54CFA0_TABLE_BASE + last_off)
            );
        }
    }

    #[test]
    fn r595_54cfa0_duplicate_key_returns_last_entry() {
        assert_eq!(
            R595_54CFA0_ENTRIES[R595_54CFA0_DUP_LAST_INDEX],
            (R595_54CFA0_DUP_KEY, R595_54CFA0_DUP_LAST_OFFSET)
        );
        assert_ne!(R595_54CFA0_ENTRIES[15].1, R595_54CFA0_ENTRIES[27].1);
        assert_eq!(
            r595_54cfa0_lookup(
                R595_54CFA0_TABLE_BASE,
                &R595_54CFA0_ENTRIES,
                R595_54CFA0_DUP_KEY
            ),
            Some(R595_54CFA0_TABLE_BASE + R595_54CFA0_DUP_LAST_OFFSET)
        );
    }

    // ------------------------------------------------------------------ 451090
    #[test]
    fn r595_451090_wrapper_category4_register_shuffle() {
        let call = r595_451090_dispatch(0x007C_4B80, 0x007C_4CE0, 0x0019_F9A0, 0);
        assert_eq!(call.category, R595_451090_CATEGORY);
        assert_eq!(call.category, 4);
        assert_eq!(call.key1_ptr, 0x007C_4B80);
        assert_eq!(call.key2_ptr, 0x007C_4CE0);
        assert_eq!(call.match_ordinal, 0);
        assert_eq!(call.out_ptr, 0x0019_F9A0);
        assert_eq!(R595_451090_CLASS_ARITY[4], 2);
        assert_eq!(R595_451090_ARITY_FROM_DUMP, 2);
        assert_eq!(R595_451090_DUMP_KEY1, 1);
        assert_eq!(R595_451090_DUMP_KEY2, 1);
        assert_eq!(R595_451090_CLASS_ARITY, [1, 2, 2, 2, 2, 1, 1, 0x28]);
    }

    #[test]
    fn r595_450ec0_key_filter_uses_dump_arity_two() {
        let a = R595_451090_ARITY_FROM_DUMP;
        let k1 = Some(R595_451090_DUMP_KEY1);
        let k2 = Some(R595_451090_DUMP_KEY2);
        assert!(r595_450ec0_record_passes(a, [1, 1], k1, k2));
        assert!(!r595_450ec0_record_passes(a, [1, 0], k1, k2));
        assert!(!r595_450ec0_record_passes(a, [1, 2], k1, k2));
        assert!(!r595_450ec0_record_passes(a, [0, 1], k1, k2));
        assert!(r595_450ec0_record_passes(a, [1, 9], None, None));
        // arity <= 1 skips the second-key comparison entirely.
        assert!(r595_450ec0_record_passes(1, [1, 9], k1, k2));
        assert!(!r595_450ec0_record_passes(2, [1, 9], k1, k2));
    }

    // ------------------------------------------------------------------ 555510
    #[test]
    fn r595_555510_freelist_head_matches_dump() {
        assert_eq!(R595_555510_CHAIN_LEN, 104);
        assert_eq!(R595_555510_HEADS[0], 0x00B4_0CE0);
        for &head in R595_555510_HEADS.iter() {
            let next = head - R595_555510_NEXT_STRIDE;
            let r = r595_555510_release(next, head);
            assert!(r.delete_called);
            assert_eq!(r.returned_old_head, next);
            assert_eq!(r.new_head, head);
            assert_eq!(r.node_next, next);
            assert_eq!(r.node_magic, Some(R595_555510_MAGIC));
        }
        // pairfinal first two nodes: 0xB40CE0 -> 0xB40CC0.
        assert_eq!(
            r595_555510_release(0x00B4_0CC0, 0x00B4_0CE0).returned_old_head,
            0x00B4_0CC0
        );
    }

    #[test]
    fn r595_555510_null_node_returns_zero_without_unlink() {
        let r = r595_555510_release(0x00B4_0CE0, 0);
        assert_eq!(r.returned_old_head, 0);
        assert_eq!(r.new_head, 0x00B4_0CE0);
        assert!(!r.delete_called);
        assert_eq!(r.node_magic, None);
        let r0 = r595_555510_release(0, 0x1000);
        assert_eq!(r0.returned_old_head, 0);
        assert_eq!(r0.new_head, 0x1000);
        assert_eq!(r0.node_next, 0);
        assert_eq!(r0.node_magic, Some(0x4652_4545));
    }

    // ------------------------------------------------------------------ 484B80
    #[test]
    fn r595_484b80_post_state_and_alpha_reset_match_dump() {
        let mut s = R595UiResetState {
            dword_726bf4: 0xDEAD_BEEF,
            dword_726c18: 0x1234_5678,
            byte_726c10: 0x7F,
            dword_726c14: 0xFEED_FACE,
            dword_726c9c: 0x4142_4344,
        };
        r595_484b80_reset(&mut s);
        assert_eq!(s, R595_484B80_DUMP_POST);
        assert_eq!(s.dword_726bf4, 0);
        assert_eq!(s.dword_726c18, 0);
        assert_eq!(s.byte_726c10, 0);
        assert_eq!(s.dword_726c14, 0);
        assert_eq!(s.dword_726c9c, 255);
    }

    // ------------------------------------------------------------------ 472EA0
    #[test]
    fn r595_472ea0_cached_flags_match_all_dump_records() {
        let mut masks = [0u32; 23];
        for i in 0..23 {
            masks[i] = r595_472ea0_from_field(R595_472EA0_FIELDS_888[i]);
            assert_ne!(R595_472EA0_CACHE_PTRS[i], 0);
        }
        assert_eq!(masks, R595_472EA0_EXPECTED_MASKS);
        assert_eq!(R595_472EA0_EXPECTED_MASKS[15], 0);
        assert_eq!(R595_472EA0_EXPECTED_MASKS[16], 0x10);
        assert_eq!(R595_472EA0_EXPECTED_MASKS[21], 0x10);
        assert_eq!(R595_472EA0_EXPECTED_MASKS[22], 0);
        assert_eq!(R595_472EA0_FIELDS_888[0], 0x3802);
        assert_eq!(R595_472EA0_FIELDS_888[16], 0x4012);
        assert_eq!(R595_472EA0_FIELDS_888[22], 0x4020);
        assert_eq!(R595_472EA0_FIELD_OFFSET, 888);
        assert_eq!(R595_472EA0_FLAG_MASK, 0x10);
        assert_eq!(R595_472EA0_CACHE_SLOTS, 50);
        assert_eq!(R595_472EA0_CACHE_NONZERO, 23);
        assert!(r595_4734f0_index_in_range(0));
        assert!(r595_4734f0_index_in_range(49));
        assert!(!r595_4734f0_index_in_range(-1));
        assert!(!r595_4734f0_index_in_range(50));
    }

    #[test]
    fn r595_472ea0_runtime_caller_indices_match_dump() {
        assert_eq!(R595_472EA0_RUNTIME_INDEX_A, 10);
        assert_eq!(R595_472EA0_RUNTIME_INDEX_B, 0);
        let a =
            r595_472ea0_from_field(R595_472EA0_FIELDS_888[R595_472EA0_RUNTIME_INDEX_A as usize]);
        let b =
            r595_472ea0_from_field(R595_472EA0_FIELDS_888[R595_472EA0_RUNTIME_INDEX_B as usize]);
        assert_eq!(a, R595_472EA0_RUNTIME_RESULT_A);
        assert_eq!(b, R595_472EA0_RUNTIME_RESULT_B);
        assert_eq!(a, 0);
        assert_eq!(b, 0);
        // The records at indices 16..21 are the ones that yield 0x10.
        for i in 16..=21 {
            assert_eq!(r595_472ea0_from_field(R595_472EA0_FIELDS_888[i]), 0x10);
        }
    }
}
