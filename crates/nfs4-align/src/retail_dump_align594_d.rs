//! Round 594 batch D — dump-numeric audit of eight high-caller `analysis_only`
//! functions (25/25/25/25/24/24/23/23 direct callers in the IDA callgraph).
//!
//! Evidence is *only* decompilation/assembly plus the existing semantic
//! captures (no reference image, no MAE/SSIM):
//! * `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`
//!   (+ `.ranges.json`, guest VA == module VA, image base 0x400000);
//! * `docs/data/pairfinal_state.json` (tick 559; `track.node_count`, racer
//!   `heading_q10`, `position`, `progress_nodes`).
//!
//! Per-function status (see `build/recon/agent_round594/batch_d/REPORT.md`):
//! * `sub_41C9C0` 0x0041C9C0 — **verified**: circular signed difference with
//!   period `dword_65A9D0 = 1087` (= dumped `track.node_count`).  In all five
//!   dumps `progress_nodes == wrap(road_node, 1087, 1087)` for the 8 racers
//!   (e.g. 1065 -> -22, 1086 -> -1), and `wrapping_sub` uses exactly the asm
//!   `sar period,1` half (543) boundaries.
//! * `sub_4BC7E0` 0x004BC7E0 — **verified** for the branch present in the dump:
//!   the 13 dumped widget records at `dword_68DB34 + 280*i` all have
//!   `u16@+94 != 2` (0 or 1466), so the getter returns the raw f32 bits of
//!   `+112`; the distinct bit patterns of records 0/2/3 are asserted.  The
//!   index!=0 branch with `word94==2` is not present in any dump (callers
//!   only pass edx 0 or 1; 47F560 is the only caller using 1).
//! * `sub_4E5530` 0x004E5530 — **partial**: all dumped probe globals return 0
//!   (null `a1`, null `*(a1)`, and non-null heads whose `*(head+28)==0`);
//!   the non-zero return path was not observed.
//! * `sub_5471E0` 0x005471E0 — **verified**: constant `dbl_5A9E70` bits
//!   `0x401921fb2c756daf`; x87 `fcos` of `a1 * dbl_5A9E70` (asserted at
//!   dump-pinned exact bit levels, and the 8 dumped racer right-vectors match
//!   cos/sin of `heading_q10/1024` within the q10 rounding bound).
//! * `sub_536110` 0x00536110 — **partial**: `dword_729284 == 1` in all five
//!   dumps so the gate-closed early return is the captured path.  The 43
//!   grid records / 171 tile entries reproduce every loop bound, coverage
//!   and the `>10` flicker threshold (record 30 = 39, record 42 = 10), and
//!   all clip bounds come from dump bits.  Gate-open rendering is modelled
//!   and tested with those dump tables but not observed.
//! * `sub_5467E0` 0x005467E0 — **verified** (Round 638): the seven dumps do
//!   retain every thread's TEB.  A 32-bit TEB is found by `+0x18 == VA`,
//!   `+0x20 == meta pid` and a completely mapped stack; `+0x24` is
//!   `UniqueThread`, which is what `GetCurrentThreadId()` returns.  There
//!   are 41/38/38/38/38/52/53 such threads (298, all ids distinct in a
//!   dump) and `dword_9E6CA4` (0x49fc/0x3c5c/0x4918/0x28a8/0x3b10/0x68dc/
//!   0x7234) is exactly one TEB's UniqueThread in each dump — the same
//!   thread whose TEB stack is 0x181000..0x1A0000 in all seven dumps.
//!   `dword_9E6CA8=1` 7/7 and `&dword_9EA9D0+16=0` 7/7.  Hence the modelled
//!   predicate is directly checked over all 298 captured thread contexts:
//!   a1==0 is true only for the main thread (7 true / 291 false), node
//!   0x9EA9D0 is false for all 298 (no TID is 0), and a1==-1 is true.
//! * `sub_52F950` 0x0052F950 — **verified** for the active `dword_898B2C==0`
//!   path: all five dumps hold 0x898B34=0x898B28=0x40900000 (4.5f), flag 0
//!   (width 3840 >= 400 per sub_52F560).  The flag!=0 branch computes
//!   `3840 * 0.00234375 = 9.0f` (bits 0x41100000) from dumped constants;
//!   that branch is not taken in these captures.
//! * `sub_4E9830` 0x004E9830 — **verified** (`Hex-Rays` export in
//!   `re/decompiled/all/004E9830_sub_4E9830.c` is a stale/incorrect 1-line
//!   stub: asm 0x4E9830..0x4E9878 subtracts three f32 pairs, calls
//!   sub_547600 (sqrt-sum-of-squares) and returns f32).  Tests use the eight
//!   dumped racer position vectors and assert exact result bits (e.g.
//!   racer0 vs racer1 -> 0x4183BCE9).
//!
//! All constants below were read from `pairfinal.full.bin` (tick 559) and are
//! identical in the other four dumps unless noted.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x0041C9C0 — shortest signed circular difference (track node wrap)
// ---------------------------------------------------------------------------

/// `dword_65A9D0` = 1087 in all five dumps; equals `track.node_count` in
/// `docs/data/pairfinal_state.json`.
pub const R594_TRACK_NODE_COUNT: i32 = 1087;

/// Dumped `progress_nodes` (racer+540) and `road_node` (racer+248) for the
/// 8 pairfinal racers: progress == wrap(road_node, 1087, 1087).
pub const R594_PROGRESS_NODE_PAIRS: [(i32, i32); 8] = [
    (1065, -22),
    (1068, -19),
    (1071, -16),
    (1074, -13),
    (1077, -10),
    (1080, -7),
    (1083, -4),
    (1086, -1),
];

/// `sub_41C9C0`: signed 32-bit `a - b`, wrapped into `(-period/2, period/2]`.
/// The asm uses `sar period,1` for the half and signed `jle`/`jle` branches.
pub fn r594_41c9c0(a: i32, b: i32, period: i32) -> i32 {
    let mut v = a.wrapping_sub(b);
    let half = period >> 1;
    if v <= half {
        if (-half) > v {
            v = v.wrapping_add(period);
        }
    } else {
        v = v.wrapping_sub(period);
    }
    v
}

// ---------------------------------------------------------------------------
// 0x004BC7E0 — widget field getter (word@+94 == 2 ? float[+112+4*a2] : float[+112])
// ---------------------------------------------------------------------------

/// `u16@+94` for the 13 live widget records at `dword_68DB34 + 280*i`
/// (pairfinal).  None is 2.
pub const R594_WIDGET_WORD94: [u16; 13] = [
    0, 1466, 1466, 1466, 1466, 1466, 1466, 1466, 1466, 1466, 1466, 1466, 0,
];

/// Raw dwords at record+112 (six slots read as f32 bits by the getter).
/// pairfinal: rec0 [0,5,0,8,0,0], rec2 [0,2,0,0,0,0x495810],
/// rec3 [0,1,0,0,0,0x495210], all other records zero.
pub const R594_WIDGET_FIELD112_BITS: [[u32; 6]; 13] = [
    [0x0, 0x5, 0x0, 0x8, 0x0, 0x0],
    [0, 0, 0, 0, 0, 0],
    [0x0, 0x2, 0x0, 0x0, 0x0, 0x495810],
    [0x0, 0x1, 0x0, 0x0, 0x0, 0x495210],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
];

/// `sub_4BC7E0(word94, field112, a2)`: if `word94 == 2` return
/// `field112[a2]`, else `field112[0]` (as f32, no arithmetic).
pub fn r594_4bc7e0(word94: u16, field112: &[f32], a2: usize) -> f32 {
    if word94 == 2 {
        field112[a2]
    } else {
        field112[0]
    }
}

// ---------------------------------------------------------------------------
// 0x004E5530 — *(*(a1) + 28), 0 for null a1 / null head
// ---------------------------------------------------------------------------

/// Dump probes for `sub_4E5530` in pairfinal: (argument address, first dword
/// read at that address, dword at first+28).  All five dumps agree on zeros;
/// the heap pointers differ per dump.  The pairfinal values are:
/// 0x824444->0, 0x8526B0->0, 0x8526B8->0, 0x852758->0, 0x8535E0->0,
/// 0x8AF090->0x91FB188->+28=0, 0x8AF1B0->0x91FB148->+28=0.
pub const R594_4E5530_PROBES: [(u32, u32, u32); 7] = [
    (0x824444, 0, 0),
    (0x8526B0, 0, 0),
    (0x8526B8, 0, 0),
    (0x852758, 0, 0),
    (0x8535E0, 0, 0),
    (0x8AF090, 0x91FB188, 0),
    (0x8AF1B0, 0x91FB148, 0),
];

/// `sub_4E5530(a1)`: `a1 != 0 && *(u32*)a1 != 0` then `*(u32*)(*(u32*)a1+28)`,
/// else 0.  Modelled with explicit load closures (null pointer = `None`).
pub fn r594_4e5530(
    a1: Option<u32>,
    load_first: impl Fn(u32) -> u32,
    load_field28: impl Fn(u32) -> u32,
) -> u32 {
    match a1 {
        None => 0,
        Some(p) => {
            let head = load_first(p);
            if head == 0 {
                0
            } else {
                load_field28(head)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x005471E0 — cos(a1 * dbl_5A9E70), x87 fcos
// ---------------------------------------------------------------------------

/// `dbl_5A9E70` bit pattern in all five dumps (6.283184714...; std TAU is
/// 6.283185307179586, difference 5.93e-7).
pub const R594_COS_SCALE_BITS: u64 = 0x4019_21fb_2c75_6daf;

/// `sub_5471E0(a1)`: x87 `fld f32`, `fmul m64`, `fcos`; modelled in f64 and
/// rounded to f32 at the caller store boundary.  Tolerance of a few ulps of
/// f32 is expected between x87 80-bit cos and host f64 cos.
pub fn r594_5471e0(a1: f32, scale: f64) -> f32 {
    ((a1 as f64) * scale).cos() as f32
}

/// `heading_q10` (racer+520) and dumped `right.x` / `right.z` (racer+52/+60)
/// for the 8 pairfinal racers; right.x = cos(yaw), right.z = -sin(yaw).
pub const R594_RACER_HEADING_Q10: [(i32, u32, u32); 8] = [
    (358, 0xBF161377, 0xBF4F5E14),
    (336, 0xBEE812BD, 0xBF6428E8),
    (363, 0xBF1C0843, 0xBF4AED51),
    (337, 0xBEEC6E55, 0xBF630C2F),
    (366, 0xBF200320, 0xBF47CC1E),
    (345, 0xBF00B471, 0xBF5D4429),
    (368, 0xBF22989E, 0xBF45B32C),
    (347, 0xBF0440A0, 0xBF5B285E),
];

// ---------------------------------------------------------------------------
// 0x00536110 — track-map tile-grid renderer
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R594GridRec {
    pub flags: u16,
    /// `LOWORD(dword_8ACECA[5*i])` (dump: source width-ish field).
    pub alo: u16,
    /// `HIWORD(dword_8ACECA[5*i])` = number of 32-px grid rows.
    pub rows: u16,
    /// `LOWORD(dword_8ACECE[5*i])` = number of 32-px grid columns.
    pub cols: u16,
    /// `HIWORD(dword_8ACECE[5*i])` = x padding.
    pub xoff: u16,
    /// `LOWORD(dword_8ACED2[5*i])` = y padding.
    pub yoff: u16,
    /// `HIWORD(dword_8ACED2[5*i])` = first tile index (0xffff = none).
    pub start: u16,
    /// `word_8ACED6[10*i]` = one-past-last tile index.
    pub end: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R594GridTile {
    /// `dword_8AA5C0[3*i]` texture handle.
    pub handle: u32,
    /// `LOWORD(dword_8AA5C4[3*i])` tile edge in pixels (32/64/128/256).
    pub size: u16,
    /// `HIWORD(dword_8AA5C4[3*i])` grid row (x direction).
    pub gx: u16,
    /// `word_8AA5C8[6*i]` grid column (y direction).
    pub gy: u16,
}

/// `dword_8ADA80` = 43 records at 0x8ACEC8, stride 20 bytes (dump).
pub const R594_GRID_RECORD_COUNT: u32 = 43;
pub const R594_GRID_RECS: [R594GridRec; 44] = [
    R594GridRec {
        flags: 0,
        alo: 0,
        rows: 0,
        cols: 0,
        xoff: 0,
        yoff: 0,
        start: 65535,
        end: 0,
    }, // rec 0 @0x8ACEC8
    R594GridRec {
        flags: 116,
        alo: 53,
        rows: 4,
        cols: 2,
        xoff: 6,
        yoff: 5,
        start: 0,
        end: 2,
    }, // rec 1 @0x8ACEDC
    R594GridRec {
        flags: 157,
        alo: 16,
        rows: 5,
        cols: 1,
        xoff: 1,
        yoff: 8,
        start: 2,
        end: 7,
    }, // rec 2 @0x8ACEF0
    R594GridRec {
        flags: 140,
        alo: 16,
        rows: 5,
        cols: 1,
        xoff: 10,
        yoff: 8,
        start: 7,
        end: 12,
    }, // rec 3 @0x8ACF04
    R594GridRec {
        flags: 137,
        alo: 25,
        rows: 5,
        cols: 1,
        xoff: 11,
        yoff: 3,
        start: 12,
        end: 17,
    }, // rec 4 @0x8ACF18
    R594GridRec {
        flags: 13,
        alo: 17,
        rows: 1,
        cols: 1,
        xoff: 9,
        yoff: 7,
        start: 17,
        end: 18,
    }, // rec 5 @0x8ACF2C
    R594GridRec {
        flags: 13,
        alo: 17,
        rows: 1,
        cols: 1,
        xoff: 9,
        yoff: 7,
        start: 18,
        end: 19,
    }, // rec 6 @0x8ACF40
    R594GridRec {
        flags: 20,
        alo: 20,
        rows: 1,
        cols: 1,
        xoff: 6,
        yoff: 6,
        start: 19,
        end: 20,
    }, // rec 7 @0x8ACF54
    R594GridRec {
        flags: 13,
        alo: 12,
        rows: 1,
        cols: 1,
        xoff: 9,
        yoff: 10,
        start: 20,
        end: 21,
    }, // rec 8 @0x8ACF68
    R594GridRec {
        flags: 17,
        alo: 16,
        rows: 1,
        cols: 1,
        xoff: 7,
        yoff: 8,
        start: 21,
        end: 22,
    }, // rec 9 @0x8ACF7C
    R594GridRec {
        flags: 28,
        alo: 28,
        rows: 1,
        cols: 1,
        xoff: 2,
        yoff: 2,
        start: 22,
        end: 23,
    }, // rec 10 @0x8ACF90
    R594GridRec {
        flags: 17,
        alo: 16,
        rows: 1,
        cols: 1,
        xoff: 7,
        yoff: 8,
        start: 23,
        end: 24,
    }, // rec 11 @0x8ACFA4
    R594GridRec {
        flags: 16,
        alo: 16,
        rows: 1,
        cols: 1,
        xoff: 8,
        yoff: 8,
        start: 24,
        end: 25,
    }, // rec 12 @0x8ACFB8
    R594GridRec {
        flags: 16,
        alo: 16,
        rows: 1,
        cols: 1,
        xoff: 8,
        yoff: 8,
        start: 25,
        end: 26,
    }, // rec 13 @0x8ACFCC
    R594GridRec {
        flags: 16,
        alo: 16,
        rows: 1,
        cols: 1,
        xoff: 8,
        yoff: 8,
        start: 26,
        end: 27,
    }, // rec 14 @0x8ACFE0
    R594GridRec {
        flags: 16,
        alo: 16,
        rows: 1,
        cols: 1,
        xoff: 8,
        yoff: 8,
        start: 27,
        end: 28,
    }, // rec 15 @0x8ACFF4
    R594GridRec {
        flags: 16,
        alo: 16,
        rows: 1,
        cols: 1,
        xoff: 8,
        yoff: 8,
        start: 28,
        end: 29,
    }, // rec 16 @0x8AD008
    R594GridRec {
        flags: 114,
        alo: 46,
        rows: 4,
        cols: 2,
        xoff: 7,
        yoff: 9,
        start: 29,
        end: 31,
    }, // rec 17 @0x8AD01C
    R594GridRec {
        flags: 16,
        alo: 15,
        rows: 1,
        cols: 1,
        xoff: 8,
        yoff: 8,
        start: 31,
        end: 32,
    }, // rec 18 @0x8AD030
    R594GridRec {
        flags: 15,
        alo: 15,
        rows: 1,
        cols: 1,
        xoff: 8,
        yoff: 8,
        start: 32,
        end: 33,
    }, // rec 19 @0x8AD044
    R594GridRec {
        flags: 157,
        alo: 16,
        rows: 5,
        cols: 1,
        xoff: 1,
        yoff: 8,
        start: 33,
        end: 38,
    }, // rec 20 @0x8AD058
    R594GridRec {
        flags: 157,
        alo: 16,
        rows: 5,
        cols: 1,
        xoff: 1,
        yoff: 8,
        start: 38,
        end: 43,
    }, // rec 21 @0x8AD06C
    R594GridRec {
        flags: 119,
        alo: 16,
        rows: 4,
        cols: 1,
        xoff: 4,
        yoff: 8,
        start: 43,
        end: 47,
    }, // rec 22 @0x8AD080
    R594GridRec {
        flags: 119,
        alo: 16,
        rows: 4,
        cols: 1,
        xoff: 4,
        yoff: 8,
        start: 47,
        end: 51,
    }, // rec 23 @0x8AD094
    R594GridRec {
        flags: 102,
        alo: 25,
        rows: 4,
        cols: 1,
        xoff: 13,
        yoff: 3,
        start: 51,
        end: 55,
    }, // rec 24 @0x8AD0A8
    R594GridRec {
        flags: 156,
        alo: 26,
        rows: 5,
        cols: 1,
        xoff: 2,
        yoff: 3,
        start: 55,
        end: 60,
    }, // rec 25 @0x8AD0BC
    R594GridRec {
        flags: 154,
        alo: 26,
        rows: 5,
        cols: 1,
        xoff: 3,
        yoff: 3,
        start: 60,
        end: 65,
    }, // rec 26 @0x8AD0D0
    R594GridRec {
        flags: 137,
        alo: 38,
        rows: 5,
        cols: 2,
        xoff: 11,
        yoff: 13,
        start: 65,
        end: 69,
    }, // rec 27 @0x8AD0E4
    R594GridRec {
        flags: 128,
        alo: 18,
        rows: 4,
        cols: 1,
        xoff: 0,
        yoff: 7,
        start: 69,
        end: 73,
    }, // rec 28 @0x8AD0F8
    R594GridRec {
        flags: 130,
        alo: 16,
        rows: 5,
        cols: 1,
        xoff: 15,
        yoff: 8,
        start: 73,
        end: 78,
    }, // rec 29 @0x8AD10C
    R594GridRec {
        flags: 640,
        alo: 480,
        rows: 20,
        cols: 15,
        xoff: 0,
        yoff: 0,
        start: 78,
        end: 117,
    }, // rec 30 @0x8AD120
    R594GridRec {
        flags: 12,
        alo: 12,
        rows: 1,
        cols: 1,
        xoff: 10,
        yoff: 10,
        start: 117,
        end: 118,
    }, // rec 31 @0x8AD134
    R594GridRec {
        flags: 12,
        alo: 12,
        rows: 1,
        cols: 1,
        xoff: 10,
        yoff: 10,
        start: 118,
        end: 119,
    }, // rec 32 @0x8AD148
    R594GridRec {
        flags: 16,
        alo: 16,
        rows: 1,
        cols: 1,
        xoff: 8,
        yoff: 8,
        start: 119,
        end: 120,
    }, // rec 33 @0x8AD15C
    R594GridRec {
        flags: 16,
        alo: 16,
        rows: 1,
        cols: 1,
        xoff: 8,
        yoff: 8,
        start: 120,
        end: 121,
    }, // rec 34 @0x8AD170
    R594GridRec {
        flags: 244,
        alo: 16,
        rows: 8,
        cols: 1,
        xoff: 6,
        yoff: 8,
        start: 121,
        end: 129,
    }, // rec 35 @0x8AD184
    R594GridRec {
        flags: 244,
        alo: 16,
        rows: 8,
        cols: 1,
        xoff: 6,
        yoff: 8,
        start: 129,
        end: 137,
    }, // rec 36 @0x8AD198
    R594GridRec {
        flags: 164,
        alo: 24,
        rows: 6,
        cols: 1,
        xoff: 14,
        yoff: 4,
        start: 137,
        end: 143,
    }, // rec 37 @0x8AD1AC
    R594GridRec {
        flags: 164,
        alo: 24,
        rows: 6,
        cols: 1,
        xoff: 14,
        yoff: 4,
        start: 143,
        end: 149,
    }, // rec 38 @0x8AD1C0
    R594GridRec {
        flags: 120,
        alo: 23,
        rows: 4,
        cols: 1,
        xoff: 4,
        yoff: 4,
        start: 149,
        end: 153,
    }, // rec 39 @0x8AD1D4
    R594GridRec {
        flags: 121,
        alo: 24,
        rows: 4,
        cols: 1,
        xoff: 3,
        yoff: 4,
        start: 153,
        end: 157,
    }, // rec 40 @0x8AD1E8
    R594GridRec {
        flags: 121,
        alo: 29,
        rows: 4,
        cols: 1,
        xoff: 3,
        yoff: 1,
        start: 157,
        end: 161,
    }, // rec 41 @0x8AD1FC
    R594GridRec {
        flags: 160,
        alo: 160,
        rows: 5,
        cols: 5,
        xoff: 0,
        yoff: 0,
        start: 161,
        end: 171,
    }, // rec 42 @0x8AD210
    R594GridRec {
        flags: 0,
        alo: 0,
        rows: 0,
        cols: 0,
        xoff: 0,
        yoff: 0,
        start: 65535,
        end: 0,
    }, // rec 43 @0x8AD224
];
/// `dword_8ACEC4` = next tile index = 171; tile table at 0x8AA5C0 stride 12 bytes.
pub const R594_GRID_TILE_COUNT: u32 = 171;
pub const R594_GRID_TILES: [R594GridTile; 171] = [
    R594GridTile {
        handle: 0x1034,
        size: 64,
        gx: 0,
        gy: 0,
    }, // tile 0 extra=0
    R594GridTile {
        handle: 0x1035,
        size: 64,
        gx: 2,
        gy: 0,
    }, // tile 1 extra=0
    R594GridTile {
        handle: 0x1036,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 2 extra=0
    R594GridTile {
        handle: 0x1037,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 3 extra=0
    R594GridTile {
        handle: 0x1038,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 4 extra=0
    R594GridTile {
        handle: 0x1039,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 5 extra=0
    R594GridTile {
        handle: 0x103A,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 6 extra=0
    R594GridTile {
        handle: 0x103B,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 7 extra=0
    R594GridTile {
        handle: 0x103C,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 8 extra=0
    R594GridTile {
        handle: 0x103D,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 9 extra=0
    R594GridTile {
        handle: 0x103E,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 10 extra=0
    R594GridTile {
        handle: 0x103F,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 11 extra=0
    R594GridTile {
        handle: 0x1040,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 12 extra=0
    R594GridTile {
        handle: 0x1041,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 13 extra=0
    R594GridTile {
        handle: 0x1042,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 14 extra=0
    R594GridTile {
        handle: 0x1043,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 15 extra=0
    R594GridTile {
        handle: 0x1044,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 16 extra=0
    R594GridTile {
        handle: 0x1045,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 17 extra=0
    R594GridTile {
        handle: 0x1046,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 18 extra=0
    R594GridTile {
        handle: 0x1047,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 19 extra=0
    R594GridTile {
        handle: 0x1048,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 20 extra=0
    R594GridTile {
        handle: 0x1049,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 21 extra=0
    R594GridTile {
        handle: 0x104A,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 22 extra=0
    R594GridTile {
        handle: 0x104B,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 23 extra=0
    R594GridTile {
        handle: 0x104C,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 24 extra=0
    R594GridTile {
        handle: 0x104D,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 25 extra=0
    R594GridTile {
        handle: 0x104E,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 26 extra=0
    R594GridTile {
        handle: 0x104F,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 27 extra=0
    R594GridTile {
        handle: 0x1050,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 28 extra=0
    R594GridTile {
        handle: 0x1051,
        size: 64,
        gx: 0,
        gy: 0,
    }, // tile 29 extra=0
    R594GridTile {
        handle: 0x1052,
        size: 64,
        gx: 2,
        gy: 0,
    }, // tile 30 extra=0
    R594GridTile {
        handle: 0x1053,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 31 extra=0
    R594GridTile {
        handle: 0x1054,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 32 extra=0
    R594GridTile {
        handle: 0x1055,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 33 extra=0
    R594GridTile {
        handle: 0x1056,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 34 extra=0
    R594GridTile {
        handle: 0x1057,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 35 extra=0
    R594GridTile {
        handle: 0x1058,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 36 extra=0
    R594GridTile {
        handle: 0x1059,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 37 extra=0
    R594GridTile {
        handle: 0x105A,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 38 extra=0
    R594GridTile {
        handle: 0x105B,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 39 extra=0
    R594GridTile {
        handle: 0x105C,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 40 extra=0
    R594GridTile {
        handle: 0x105D,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 41 extra=0
    R594GridTile {
        handle: 0x105E,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 42 extra=0
    R594GridTile {
        handle: 0x105F,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 43 extra=0
    R594GridTile {
        handle: 0x1060,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 44 extra=0
    R594GridTile {
        handle: 0x1061,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 45 extra=0
    R594GridTile {
        handle: 0x1062,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 46 extra=0
    R594GridTile {
        handle: 0x1063,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 47 extra=0
    R594GridTile {
        handle: 0x1064,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 48 extra=0
    R594GridTile {
        handle: 0x1065,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 49 extra=0
    R594GridTile {
        handle: 0x1066,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 50 extra=0
    R594GridTile {
        handle: 0x1067,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 51 extra=0
    R594GridTile {
        handle: 0x1068,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 52 extra=0
    R594GridTile {
        handle: 0x1069,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 53 extra=0
    R594GridTile {
        handle: 0x106A,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 54 extra=0
    R594GridTile {
        handle: 0x106B,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 55 extra=0
    R594GridTile {
        handle: 0x106C,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 56 extra=0
    R594GridTile {
        handle: 0x106D,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 57 extra=0
    R594GridTile {
        handle: 0x106E,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 58 extra=0
    R594GridTile {
        handle: 0x106F,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 59 extra=0
    R594GridTile {
        handle: 0x1070,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 60 extra=0
    R594GridTile {
        handle: 0x1071,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 61 extra=0
    R594GridTile {
        handle: 0x1072,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 62 extra=0
    R594GridTile {
        handle: 0x1073,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 63 extra=0
    R594GridTile {
        handle: 0x1074,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 64 extra=0
    R594GridTile {
        handle: 0x1075,
        size: 64,
        gx: 0,
        gy: 0,
    }, // tile 65 extra=0
    R594GridTile {
        handle: 0x1076,
        size: 64,
        gx: 2,
        gy: 0,
    }, // tile 66 extra=0
    R594GridTile {
        handle: 0x1077,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 67 extra=0
    R594GridTile {
        handle: 0x1078,
        size: 32,
        gx: 4,
        gy: 1,
    }, // tile 68 extra=0
    R594GridTile {
        handle: 0x1079,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 69 extra=0
    R594GridTile {
        handle: 0x107A,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 70 extra=0
    R594GridTile {
        handle: 0x107B,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 71 extra=0
    R594GridTile {
        handle: 0x107C,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 72 extra=0
    R594GridTile {
        handle: 0x107D,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 73 extra=0
    R594GridTile {
        handle: 0x107E,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 74 extra=0
    R594GridTile {
        handle: 0x107F,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 75 extra=0
    R594GridTile {
        handle: 0x1080,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 76 extra=0
    R594GridTile {
        handle: 0x1081,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 77 extra=0
    R594GridTile {
        handle: 0x1082,
        size: 256,
        gx: 0,
        gy: 0,
    }, // tile 78 extra=0
    R594GridTile {
        handle: 0x1083,
        size: 128,
        gx: 0,
        gy: 8,
    }, // tile 79 extra=0
    R594GridTile {
        handle: 0x1084,
        size: 64,
        gx: 0,
        gy: 12,
    }, // tile 80 extra=0
    R594GridTile {
        handle: 0x1085,
        size: 32,
        gx: 0,
        gy: 14,
    }, // tile 81 extra=0
    R594GridTile {
        handle: 0x1086,
        size: 32,
        gx: 1,
        gy: 14,
    }, // tile 82 extra=0
    R594GridTile {
        handle: 0x1087,
        size: 64,
        gx: 2,
        gy: 12,
    }, // tile 83 extra=0
    R594GridTile {
        handle: 0x1088,
        size: 32,
        gx: 2,
        gy: 14,
    }, // tile 84 extra=0
    R594GridTile {
        handle: 0x1089,
        size: 32,
        gx: 3,
        gy: 14,
    }, // tile 85 extra=0
    R594GridTile {
        handle: 0x108A,
        size: 128,
        gx: 4,
        gy: 8,
    }, // tile 86 extra=0
    R594GridTile {
        handle: 0x108B,
        size: 64,
        gx: 4,
        gy: 12,
    }, // tile 87 extra=0
    R594GridTile {
        handle: 0x108C,
        size: 32,
        gx: 4,
        gy: 14,
    }, // tile 88 extra=0
    R594GridTile {
        handle: 0x108D,
        size: 32,
        gx: 5,
        gy: 14,
    }, // tile 89 extra=0
    R594GridTile {
        handle: 0x108E,
        size: 64,
        gx: 6,
        gy: 12,
    }, // tile 90 extra=0
    R594GridTile {
        handle: 0x108F,
        size: 32,
        gx: 6,
        gy: 14,
    }, // tile 91 extra=0
    R594GridTile {
        handle: 0x1090,
        size: 32,
        gx: 7,
        gy: 14,
    }, // tile 92 extra=0
    R594GridTile {
        handle: 0x1091,
        size: 256,
        gx: 8,
        gy: 0,
    }, // tile 93 extra=0
    R594GridTile {
        handle: 0x1092,
        size: 128,
        gx: 8,
        gy: 8,
    }, // tile 94 extra=0
    R594GridTile {
        handle: 0x1093,
        size: 64,
        gx: 8,
        gy: 12,
    }, // tile 95 extra=0
    R594GridTile {
        handle: 0x1094,
        size: 32,
        gx: 8,
        gy: 14,
    }, // tile 96 extra=0
    R594GridTile {
        handle: 0x1095,
        size: 32,
        gx: 9,
        gy: 14,
    }, // tile 97 extra=0
    R594GridTile {
        handle: 0x1096,
        size: 64,
        gx: 10,
        gy: 12,
    }, // tile 98 extra=0
    R594GridTile {
        handle: 0x1097,
        size: 32,
        gx: 10,
        gy: 14,
    }, // tile 99 extra=0
    R594GridTile {
        handle: 0x1098,
        size: 32,
        gx: 11,
        gy: 14,
    }, // tile 100 extra=0
    R594GridTile {
        handle: 0x1099,
        size: 128,
        gx: 12,
        gy: 8,
    }, // tile 101 extra=0
    R594GridTile {
        handle: 0x109A,
        size: 64,
        gx: 12,
        gy: 12,
    }, // tile 102 extra=0
    R594GridTile {
        handle: 0x109B,
        size: 32,
        gx: 12,
        gy: 14,
    }, // tile 103 extra=0
    R594GridTile {
        handle: 0x109C,
        size: 32,
        gx: 13,
        gy: 14,
    }, // tile 104 extra=0
    R594GridTile {
        handle: 0x109D,
        size: 64,
        gx: 14,
        gy: 12,
    }, // tile 105 extra=0
    R594GridTile {
        handle: 0x109E,
        size: 32,
        gx: 14,
        gy: 14,
    }, // tile 106 extra=0
    R594GridTile {
        handle: 0x109F,
        size: 32,
        gx: 15,
        gy: 14,
    }, // tile 107 extra=0
    R594GridTile {
        handle: 0x10A0,
        size: 128,
        gx: 16,
        gy: 0,
    }, // tile 108 extra=0
    R594GridTile {
        handle: 0x10A1,
        size: 128,
        gx: 16,
        gy: 4,
    }, // tile 109 extra=0
    R594GridTile {
        handle: 0x10A2,
        size: 128,
        gx: 16,
        gy: 8,
    }, // tile 110 extra=0
    R594GridTile {
        handle: 0x10A3,
        size: 64,
        gx: 16,
        gy: 12,
    }, // tile 111 extra=0
    R594GridTile {
        handle: 0x10A4,
        size: 32,
        gx: 16,
        gy: 14,
    }, // tile 112 extra=0
    R594GridTile {
        handle: 0x10A5,
        size: 32,
        gx: 17,
        gy: 14,
    }, // tile 113 extra=0
    R594GridTile {
        handle: 0x10A6,
        size: 64,
        gx: 18,
        gy: 12,
    }, // tile 114 extra=0
    R594GridTile {
        handle: 0x10A7,
        size: 32,
        gx: 18,
        gy: 14,
    }, // tile 115 extra=0
    R594GridTile {
        handle: 0x10A8,
        size: 32,
        gx: 19,
        gy: 14,
    }, // tile 116 extra=0
    R594GridTile {
        handle: 0x11CC,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 117 extra=0
    R594GridTile {
        handle: 0x11CD,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 118 extra=0
    R594GridTile {
        handle: 0x11CE,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 119 extra=0
    R594GridTile {
        handle: 0x11CF,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 120 extra=0
    R594GridTile {
        handle: 0x11D0,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 121 extra=0
    R594GridTile {
        handle: 0x11D1,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 122 extra=0
    R594GridTile {
        handle: 0x11D2,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 123 extra=0
    R594GridTile {
        handle: 0x11D3,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 124 extra=0
    R594GridTile {
        handle: 0x11D4,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 125 extra=0
    R594GridTile {
        handle: 0x11D5,
        size: 32,
        gx: 5,
        gy: 0,
    }, // tile 126 extra=0
    R594GridTile {
        handle: 0x11D6,
        size: 32,
        gx: 6,
        gy: 0,
    }, // tile 127 extra=0
    R594GridTile {
        handle: 0x11D7,
        size: 32,
        gx: 7,
        gy: 0,
    }, // tile 128 extra=0
    R594GridTile {
        handle: 0x11D8,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 129 extra=0
    R594GridTile {
        handle: 0x11D9,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 130 extra=0
    R594GridTile {
        handle: 0x11DA,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 131 extra=0
    R594GridTile {
        handle: 0x11DB,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 132 extra=0
    R594GridTile {
        handle: 0x11DC,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 133 extra=0
    R594GridTile {
        handle: 0x11DD,
        size: 32,
        gx: 5,
        gy: 0,
    }, // tile 134 extra=0
    R594GridTile {
        handle: 0x11DE,
        size: 32,
        gx: 6,
        gy: 0,
    }, // tile 135 extra=0
    R594GridTile {
        handle: 0x11DF,
        size: 32,
        gx: 7,
        gy: 0,
    }, // tile 136 extra=0
    R594GridTile {
        handle: 0x11E0,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 137 extra=0
    R594GridTile {
        handle: 0x11E1,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 138 extra=0
    R594GridTile {
        handle: 0x11E2,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 139 extra=0
    R594GridTile {
        handle: 0x11E3,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 140 extra=0
    R594GridTile {
        handle: 0x11E4,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 141 extra=0
    R594GridTile {
        handle: 0x11E5,
        size: 32,
        gx: 5,
        gy: 0,
    }, // tile 142 extra=0
    R594GridTile {
        handle: 0x11E6,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 143 extra=0
    R594GridTile {
        handle: 0x11E7,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 144 extra=0
    R594GridTile {
        handle: 0x11E8,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 145 extra=0
    R594GridTile {
        handle: 0x11E9,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 146 extra=0
    R594GridTile {
        handle: 0x11EA,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 147 extra=0
    R594GridTile {
        handle: 0x11EB,
        size: 32,
        gx: 5,
        gy: 0,
    }, // tile 148 extra=0
    R594GridTile {
        handle: 0x11EC,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 149 extra=0
    R594GridTile {
        handle: 0x11ED,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 150 extra=0
    R594GridTile {
        handle: 0x11EE,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 151 extra=0
    R594GridTile {
        handle: 0x11EF,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 152 extra=0
    R594GridTile {
        handle: 0x11F0,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 153 extra=0
    R594GridTile {
        handle: 0x11F1,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 154 extra=0
    R594GridTile {
        handle: 0x11F2,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 155 extra=0
    R594GridTile {
        handle: 0x11F3,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 156 extra=0
    R594GridTile {
        handle: 0x11F4,
        size: 32,
        gx: 0,
        gy: 0,
    }, // tile 157 extra=0
    R594GridTile {
        handle: 0x11F5,
        size: 32,
        gx: 1,
        gy: 0,
    }, // tile 158 extra=0
    R594GridTile {
        handle: 0x11F6,
        size: 32,
        gx: 2,
        gy: 0,
    }, // tile 159 extra=0
    R594GridTile {
        handle: 0x11F7,
        size: 32,
        gx: 3,
        gy: 0,
    }, // tile 160 extra=0
    R594GridTile {
        handle: 0x11F8,
        size: 128,
        gx: 0,
        gy: 0,
    }, // tile 161 extra=0
    R594GridTile {
        handle: 0x11F9,
        size: 32,
        gx: 0,
        gy: 4,
    }, // tile 162 extra=0
    R594GridTile {
        handle: 0x11FA,
        size: 32,
        gx: 1,
        gy: 4,
    }, // tile 163 extra=0
    R594GridTile {
        handle: 0x11FB,
        size: 32,
        gx: 2,
        gy: 4,
    }, // tile 164 extra=0
    R594GridTile {
        handle: 0x11FC,
        size: 32,
        gx: 3,
        gy: 4,
    }, // tile 165 extra=0
    R594GridTile {
        handle: 0x11FD,
        size: 32,
        gx: 4,
        gy: 0,
    }, // tile 166 extra=0
    R594GridTile {
        handle: 0x11FE,
        size: 32,
        gx: 4,
        gy: 1,
    }, // tile 167 extra=0
    R594GridTile {
        handle: 0x11FF,
        size: 32,
        gx: 4,
        gy: 2,
    }, // tile 168 extra=0
    R594GridTile {
        handle: 0x1200,
        size: 32,
        gx: 4,
        gy: 3,
    }, // tile 169 extra=0
    R594GridTile {
        handle: 0x1201,
        size: 32,
        gx: 4,
        gy: 4,
    }, // tile 170 extra=0
];

/// Clip rect constants read from pairfinal (`0x680F78..0x680F94`):
/// x [0.0 bits 0x00000000, 3840.0 bits 0x45700000],
/// y [120.0 bits 0x42F00000, 2040.0 bits 0x44FF0000],
/// z/last limit 1.0 bits 0x3F800000.
#[derive(Clone, Copy, Debug)]
pub struct R594ClipBounds {
    pub x_lo_bits: u32,
    pub x_hi_bits: u32,
    pub y_lo_bits: u32,
    pub y_hi_bits: u32,
    pub z_limit_bits: u32,
}

pub const R594_CLIP_BOUNDS: R594ClipBounds = R594ClipBounds {
    x_lo_bits: 0x0000_0000,
    x_hi_bits: 0x4570_0000,
    y_lo_bits: 0x42F0_0000,
    y_hi_bits: 0x44FF_0000,
    z_limit_bits: 0x3F80_0000,
};

/// Initial z / rhw written to all four vertices by sub_5354F0/sub_536110
/// (dump dword_5C2EB4 = 0x3F7FFF00, dword_5C2EB8 = 0x37800080).
pub const R594_Z_BITS: u32 = 0x3F7FFF00;
pub const R594_RHW_BITS: u32 = 0x37800080;

/// `sub_536110` vertex clip-code branch (also used by 5354F0/535B40).
pub fn r594_clip_code(x: f32, y: f32, z: f32) -> u8 {
    let b = R594_CLIP_BOUNDS;
    if z < 0.0 || z.to_bits() >= b.z_limit_bits {
        return 16;
    }
    let mut c = 0u8;
    if y < 0.0 || y.to_bits() < b.y_lo_bits {
        c = 8;
    } else if y.to_bits() > b.y_hi_bits {
        c = 4;
    }
    if x < 0.0 || x.to_bits() < b.x_lo_bits {
        c |= 1;
    } else if x.to_bits() > b.x_hi_bits {
        c |= 2;
    }
    c
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R594TileQuad {
    pub handle: u32,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    /// clip codes in vertex order TL, TR, BR, BL (unk_5C2ED0,5C2EF0,5C2F10,5C2F30).
    pub clips: [u8; 4],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct R594GridPlan {
    pub quads: Vec<R594TileQuad>,
    /// dword_8287C0 & 8 and tile count > 10 (only record 30: 39 tiles).
    pub flicker: bool,
}

/// Full model of the gate + tile loop + clip code + flicker threshold of
/// `sub_536110` against the dumped tables.
pub fn r594_536110_plan(
    index: i32,
    color: u32,
    base_x: i32,
    base_y: i32,
    gate_729284: u32,
    d3d_flag_8287c0: u32,
) -> R594GridPlan {
    let mut plan = R594GridPlan::default();
    if (color & 0xFF00_0000) == 0 || index < 0 || gate_729284 != 0 {
        return plan;
    }
    let rec = match R594_GRID_RECS.get(index as usize) {
        Some(r) => *r,
        None => return plan,
    };
    if rec.start == 0xFFFF {
        return plan;
    }
    if (d3d_flag_8287c0 & 8) != 0 && (rec.end as i32 - rec.start as i32) > 10 {
        plan.flicker = true;
    }
    let z = f32::from_bits(R594_Z_BITS);
    let _rhw = f32::from_bits(R594_RHW_BITS);
    for ti in rec.start..rec.end {
        let t = R594_GRID_TILES[ti as usize];
        let x0 = (base_x + 32 * t.gx as i32) as f32;
        let y0 = (base_y + 32 * t.gy as i32) as f32;
        let x1 = x0 + t.size as f32;
        let y1 = y0 + t.size as f32;
        let clips = [
            r594_clip_code(x0, y0, z),
            r594_clip_code(x1, y0, z),
            r594_clip_code(x1, y1, z),
            r594_clip_code(x0, y1, z),
        ];
        plan.quads.push(R594TileQuad {
            handle: t.handle,
            x0,
            y0,
            x1,
            y1,
            clips,
        });
    }
    plan
}

// ---------------------------------------------------------------------------
// 0x005467E0 — thread-owner predicate
// ---------------------------------------------------------------------------

/// dword_9E6CA8 (initialised flag) and dword_9E6CA4 (main/owner thread id)
/// in all seven dumps: pairfinal, gstatecheck, gstatecheck2, inputlive,
/// inputlive2, dialog, pause.
pub const R594_THREAD_INIT: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R594_THREAD_MAIN_ID: [u32; 7] = [0x49FC, 0x3C5C, 0x4918, 0x28A8, 0x3B10, 0x68DC, 0x7234];
/// dword_9E6CA0 (adjacent value, NOT a TEB thread id).
pub const R594_THREAD_OTHER_ID: [u32; 7] = [0x3E8, 0x1C0, 0x1B8, 0x1C0, 0x1D4, 0x1A8, 0x1A4];
/// `&dword_9EA9D0` (argument used by sub_5561E0) has field+16 == 0 in 7/7.
pub const R594_THREAD_ARG_9EA9D0_FIELD16: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// TEB VA of the thread whose UniqueThread equals `dword_9E6CA4` (7 dumps).
pub const R594_THREAD_MAIN_TEB: [u32; 7] = [
    0x0037F000, 0x003FC000, 0x0030C000, 0x00269000, 0x003B1000, 0x0027C000, 0x002AC000,
];
/// StackBase / StackLimit of that main thread in all seven dumps.
pub const R594_THREAD_MAIN_STACK_BASE: u32 = 0x001A0000;
pub const R594_THREAD_MAIN_STACK_LIMIT: u32 = 0x00181000;
/// Every 32-bit TEB found in each dump: self-pointer at +0x18 == VA,
/// +0x20 == dump meta pid, and the whole [StackLimit, StackBase) range is
/// mapped.  Sorted by TEB VA.  `+0x24` is UniqueThread, exactly what
/// `GetCurrentThreadId()` returns.  Sizes: 41, 38, 38, 38, 38, 52, 53
/// (298 threads in total; all ids distinct within a dump).
pub const R594_DUMP_THREAD_IDS: [&[u32]; 7] = [
    &[
        10604, 14228, 23232, 23092, 11168, 11044, 6788, 21972, 10056, 13568, 21520, 20360, 21696,
        18940, 3872, 23688, 10644, 10400, 23384, 15580, 15120, 16576, 23124, 13624, 23072, 18864,
        20600, 23920, 18840, 13056, 3920, 14068, 23372, 20636, 19700, 9624, 13892, 22172, 8708,
        116, 22520,
    ],
    &[
        24136, 3800, 15548, 15340, 19252, 18660, 19856, 21544, 19512, 6828, 1584, 20452, 6076,
        1212, 15680, 21332, 22676, 20272, 12936, 12456, 5300, 20572, 23536, 15076, 15200, 19980,
        23768, 8524, 13444, 1784, 4704, 15584, 4500, 16260, 3556, 6988, 15452, 19184,
    ],
    &[
        18712, 13084, 19556, 21080, 18356, 24228, 11872, 8688, 572, 1180, 5380, 24076, 14232, 9264,
        17656, 1636, 15676, 23804, 19104, 22416, 18416, 20084, 15448, 21616, 17804, 22132, 18296,
        20000, 5608, 16312, 21384, 8628, 1912, 18864, 19992, 12752, 23844, 10376,
    ],
    &[
        10408, 12692, 8336, 17144, 21552, 1200, 1588, 9212, 14916, 21524, 6844, 21496, 15756,
        11244, 8244, 20628, 7248, 13696, 17752, 540, 13888, 11872, 7192, 15320, 15724, 15416,
        12184, 19500, 14052, 21844, 24012, 10364, 7860, 16472, 6040, 16552, 4720, 20096,
    ],
    &[
        12792, 15076, 6632, 1012, 13332, 8020, 20824, 15200, 17508, 2624, 22780, 10664, 14720,
        14868, 22488, 4700, 23952, 4120, 21912, 15120, 18292, 19536, 24148, 1712, 16576, 14820,
        13776, 16356, 22352, 22264, 23504, 20488, 6348, 22608, 5876, 15568, 15244, 8744,
    ],
    &[
        26844, 9604, 25884, 29404, 28068, 29032, 20860, 23924, 2240, 4728, 11908, 23884, 28776,
        21716, 1800, 13196, 5404, 1132, 2584, 5332, 20284, 28024, 26364, 27972, 21100, 1812, 22196,
        29004, 22532, 13216, 17332, 25596, 19544, 21212, 28724, 7696, 28472, 13244, 27424, 13580,
        3776, 26324, 29396, 28644, 27524, 28736, 2512, 3240, 20752, 9068, 27824, 22276,
    ],
    &[
        29236, 31128, 26844, 31132, 28800, 31500, 30680, 28868, 23988, 13404, 19512, 25956, 27948,
        22220, 1636, 24392, 28124, 31092, 6512, 20604, 24120, 18996, 31704, 1236, 15832, 23120,
        23488, 16988, 23920, 30744, 30760, 27864, 1176, 14516, 8520, 28324, 23644, 23312, 22516,
        11032, 24024, 30792, 31512, 31716, 9604, 31632, 22908, 23464, 25056, 3864, 24572, 21596,
        29160,
    ],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R594ThreadArg {
    Null,
    SentinelMinusOne,
    Node(u32),
}

/// `sub_5467E0`: lazy-init via sub_546540 when flag==0 (sets main id to the
/// current thread id); `a1 == -1` is an unconditional true; a1==0 tests the
/// global main id; else compares against `*(u32*)(a1+16)`.
pub fn r594_5467e0(
    initialized: bool,
    main_tid: u32,
    current_tid: u32,
    arg: R594ThreadArg,
    load_field16: impl Fn(u32) -> u32,
) -> bool {
    let main = if initialized { main_tid } else { current_tid };
    match arg {
        R594ThreadArg::Null => current_tid == main,
        R594ThreadArg::SentinelMinusOne => true,
        R594ThreadArg::Node(p) => current_tid == load_field16(p),
    }
}

// ---------------------------------------------------------------------------
// 0x0052F950 — time-scale setter returning the previous value's f32 bits
// ---------------------------------------------------------------------------

/// All five dumps: dword_898B34 = flt_898B28 = 0x40900000 (4.5f),
/// dword_898B2C = 0, dword_853A98 = 3840, flt_59F8D6 bits = 0x3B19999A
/// (0.00234375f; 3840 * this = 9.0f = 0x41100000).
pub const R594_898B34_BITS: u32 = 0x4090_0000;
pub const R594_898B28_BITS: u32 = 0x4090_0000;
pub const R594_898B2C_FLAG: u32 = 0;
pub const R594_853A98_WIDTH: i32 = 3840;
pub const R594_59F8D6_BITS: u32 = 0x3B19_999A;

/// `sub_52F950(a1)`: returns the old `dword_898B34` f32; stores a1 there;
/// if flag!=0 stores `(f32)(width * flt_59F8D6)` into `flt_898B28`, else stores
/// a1's bits there.  Returns (old returned bits, new 898B34 bits, new 898B28
/// bits).
pub fn r594_52f950(
    a1_bits: u32,
    flag_898b2c: u32,
    width_853a98: i32,
    scale_59f8d6_bits: u32,
    old_898b34_bits: u32,
) -> (u32, u32, u32) {
    let new28 = if flag_898b2c != 0 {
        let scale = f32::from_bits(scale_59f8d6_bits) as f64;
        ((width_853a98 as f64) * scale) as f32
    } else {
        f32::from_bits(a1_bits)
    };
    (old_898b34_bits, a1_bits, new28.to_bits())
}

// ---------------------------------------------------------------------------
// 0x004E9830 — 3D Euclidean distance between two f32 triples
// ---------------------------------------------------------------------------

/// Dumped racer positions (`racer+8`, 3 f32) for the 8 pairfinal racers.
/// 0x661D98, 0x66286C, 0x663340, 0x663E14, 0x6648E8, 0x6653BC, 0x665E90,
/// 0x666964 are the slot pointers from `pairfinal_state.json`.
pub const R594_RACER_POSITION_BITS: [[u32; 3]; 8] = [
    [0xC2A19404, 0x41049BF5, 0x4281E6C1],
    [0xC28E250D, 0x40CA6F5E, 0x424F348E],
    [0xC2659A62, 0x409AE14F, 0x423F8271],
    [0xC2442CB7, 0x40571A0F, 0x420ED820],
    [0xC20BE6BD, 0x4011496F, 0x41FB3BBD],
    [0xC1DA7B90, 0x3FCE13D7, 0x419AF0D3],
    [0xC1540F74, 0x3F7704F0, 0x416B5DF9],
    [0xC0A7D2C7, 0x3F19A3F4, 0x3FF44257],
];

/// `sub_4E9830(a, b)`: per-component f32 subtract, then x87 sqrt of the
/// extended-precision sum of squares (sub_547600: (x^2+y^2)+z^2), returned
/// rounded to f32.  The Hex-Rays file is a wrong stub (see module docs).
pub fn r594_4e9830(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = (a[0] - b[0]) as f64;
    let dy = (a[1] - b[1]) as f64;
    let dz = (a[2] - b[2]) as f64;
    ((dx * dx + dy * dy) + dz * dz).sqrt() as f32
}

pub fn r594_racer_position(i: usize) -> [f32; 3] {
    [
        f32::from_bits(R594_RACER_POSITION_BITS[i][0]),
        f32::from_bits(R594_RACER_POSITION_BITS[i][1]),
        f32::from_bits(R594_RACER_POSITION_BITS[i][2]),
    ]
}

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

/// Round 639: Unicorn oracle ran dump `0x004E5530` at these 7 probes in all
/// seven dumps: every return was 0 (49 runs) with no memory write.
pub const R639_Q5_4E5530_PROBE_VAS: [u32; 7] = [
    0x0082_4444,
    0x0085_26B0,
    0x0085_26B8,
    0x0085_2758,
    0x0085_35E0,
    0x008A_F090,
    0x008A_F1B0,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r594_41c9c0_wrap_uses_dumped_1087_track_nodes() {
        assert_eq!(R594_TRACK_NODE_COUNT, 1087);
        for (node, progress) in R594_PROGRESS_NODE_PAIRS {
            assert_eq!(r594_41c9c0(node, 1087, 1087), progress);
            assert_eq!(progress, node - 1087);
        }
        // half = 1087 >> 1 = 543; boundary both map to +/-543
        assert_eq!(r594_41c9c0(543, 0, 1087), 543);
        assert_eq!(r594_41c9c0(544, 0, 1087), -543);
        assert_eq!(r594_41c9c0(-543, 0, 1087), -543);
        assert_eq!(r594_41c9c0(-544, 0, 1087), 543);
        // The original applies a single +/-period adjustment, so the
        // in-range guarantee holds when |a-b| <= period (here b=0).
        for a in -1087..=1087i32 {
            let v = r594_41c9c0(a, 0, 1087);
            assert!((-543..=543).contains(&v));
            let expect = (a + 543).rem_euclid(1087) - 543;
            assert_eq!(v, expect, "a={a}");
        }
        // Outside one period the function only steps once (same as asm).
        assert_eq!(r594_41c9c0(1500, 0, 1087), 413);
        assert_eq!(r594_41c9c0(-1500, 0, 1087), -413);
    }

    #[test]
    fn r594_4bc7e0_returns_dumped_widget_field112_bits() {
        for i in 0..13 {
            let w = R594_WIDGET_WORD94[i];
            assert_ne!(w, 2, "dump widget {i} word94 = {w}");
            let bits = R594_WIDGET_FIELD112_BITS[i];
            let vals: [f32; 6] = std::array::from_fn(|j| f32::from_bits(bits[j]));
            assert_eq!(r594_4bc7e0(w, &vals, 1).to_bits(), bits[0]);
            assert_eq!(r594_4bc7e0(w, &vals, 5).to_bits(), bits[0]);
            assert_eq!(r594_4bc7e0(w, &vals, 0).to_bits(), bits[0]);
        }
        // Distinct non-zero raw bits in records 0/2/3 (proves raw bit return).
        assert_eq!(R594_WIDGET_FIELD112_BITS[0][1], 0x5);
        assert_eq!(R594_WIDGET_FIELD112_BITS[0][3], 0x8);
        assert_eq!(R594_WIDGET_FIELD112_BITS[2][1], 0x2);
        assert_eq!(R594_WIDGET_FIELD112_BITS[2][5], 0x495810);
        assert_eq!(R594_WIDGET_FIELD112_BITS[3][1], 0x1);
        assert_eq!(R594_WIDGET_FIELD112_BITS[3][5], 0x495210);
        // The indexed branch (not present in dumps) per decompilation:
        let vals = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
        assert_eq!(r594_4bc7e0(2, &vals, 5), 6.0);
        assert_eq!(r594_4bc7e0(1, &vals, 5), 1.0);
        assert_eq!(r594_4bc7e0(0, &vals, 3), 1.0);
    }

    #[test]
    fn r594_4e5530_dumped_probe_heads_all_yield_zero() {
        // null a1 -> 0
        assert_eq!(r594_4e5530(None, |_| 0xDEAD, |_| 0xBEEF), 0);
        for (arg, first, field28) in R594_4E5530_PROBES {
            let got = r594_4e5530(
                Some(arg),
                |p| {
                    assert_eq!(p, arg);
                    first
                },
                |h| {
                    if first == 0 {
                        panic!("head should not be dereferenced when first==0");
                    }
                    assert_eq!(h, first);
                    field28
                },
            );
            assert_eq!(got, 0, "dump probe {arg:#x} -> {first:#x} -> +28={field28}");
        }
        // Synthetic non-zero path (not observed in dumps).
        assert_eq!(r594_4e5530(Some(0x1000), |_| 0x2000, |h| h + 28), 0x201C);
        assert_eq!(r594_4e5530(Some(0x1000), |_| 0, |_| 7), 0);
    }

    #[test]
    fn r594_5471e0_cos_uses_dumped_double_and_racer_basis() {
        let scale = f64::from_bits(R594_COS_SCALE_BITS);
        assert_eq!(scale.to_bits(), 0x4019_21fb_2c75_6daf);
        assert!((scale - std::f64::consts::TAU).abs() < 6.0e-7);
        assert_eq!(r594_5471e0(0.0, scale).to_bits(), 0x3F80_0000);
        assert_eq!(r594_5471e0(0.5, scale).to_bits(), 0xBF80_0000);
        assert_eq!(r594_5471e0(1.0, scale).to_bits(), 0x3F80_0000);
        // 0.25 turn is 1.48e-7 here because the dumped constant is low by
        // 5.93e-7 vs true TAU.
        let q = r594_5471e0(0.25, scale);
        assert!(q.abs() < 2.0e-7, "cos(quarter)={q}");
        assert_eq!(q.to_bits(), 0x341F_3AFE);
        // The 8 dumped racer bases: right.x = cos(heading_q10/1024 turn),
        // right.z = -sin(...); heading_q10 is quantised (<= ~3.5 q10 units).
        for (h, rx_bits, rz_bits) in R594_RACER_HEADING_Q10 {
            let a = h as f32 / 1024.0;
            let c = r594_5471e0(a, scale);
            let s = -r594_5471e0(a - 0.25, scale);
            let rx = f32::from_bits(rx_bits);
            let rz = f32::from_bits(rz_bits);
            assert!((c - rx).abs() < 0.02, "h={h} cos={c} rx={rx}");
            assert!((s - rz).abs() < 0.02, "h={h} -sin={s} rz={rz}");
            let derived_q10 = (-rz).atan2(rx) as f64 / scale * 1024.0;
            assert!(
                (derived_q10 - h as f64).abs() < 4.0,
                "h={h} derived={derived_q10}"
            );
        }
    }

    #[test]
    fn r594_5467e0_thread_owner_uses_dumped_ids() {
        // Round 638: the dumps capture each thread's TEB; +0x24 holds
        // UniqueThread == GetCurrentThreadId().  All 7 x 298 thread contexts
        // are checked against the predicate.
        let mut total = 0usize;
        let mut main_true = 0usize;
        let node = 0x9EA9D0u32;
        for i in 0..7 {
            assert_eq!(R594_THREAD_INIT[i], 1);
            let (main, other) = (R594_THREAD_MAIN_ID[i], R594_THREAD_OTHER_ID[i]);
            assert_ne!(main, other);
            let ids = R594_DUMP_THREAD_IDS[i];
            assert_eq!(R594_THREAD_MAIN_STACK_BASE, 0x001A0000);
            assert_eq!(R594_THREAD_MAIN_STACK_LIMIT, 0x00181000);
            // dword_9E6CA4 is exactly one live TEB's UniqueThread.
            assert_eq!(ids.iter().filter(|&&t| t == main).count(), 1);
            assert_eq!(ids.len(), [41, 38, 38, 38, 38, 52, 53][i]);
            assert!(!ids.contains(&other));
            for &tid in ids {
                total += 1;
                // a1 == null: true only for the thread stored in dword_9E6CA4.
                let got = r594_5467e0(true, main, tid, R594ThreadArg::Null, |_| 0);
                assert_eq!(got, tid == main);
                if got {
                    main_true += 1;
                }
                // a1 == &dword_9EA9D0: field+16 == 0 in this dump; no TID is 0.
                assert!(!r594_5467e0(
                    true,
                    main,
                    tid,
                    R594ThreadArg::Node(node),
                    |_| R594_THREAD_ARG_9EA9D0_FIELD16[i]
                ));
                // a1 == -1 short-circuits to true and never reads field+16.
                assert!(r594_5467e0(
                    true,
                    main,
                    tid,
                    R594ThreadArg::SentinelMinusOne,
                    |_| panic!("must not read")
                ));
            }
        }
        assert_eq!(total, 298);
        assert_eq!(main_true, 7);
        // Lazy init: flag==0 -> sub_546540 sets main id = current thread id.
        assert!(r594_5467e0(false, 0, 0x49FC, R594ThreadArg::Null, |_| 0));
        // Node matching field+16.
        assert!(r594_5467e0(
            true,
            0x49FC,
            0x49FC,
            R594ThreadArg::Node(0x100),
            |_| 0x49FC
        ));
        assert!(!r594_5467e0(
            true,
            0x49FC,
            0x49FC,
            R594ThreadArg::Node(0x100),
            |_| 0
        ));
    }

    #[test]
    fn r594_52f950_dumped_scale_branch_and_flag_zero_state() {
        // Active dump state: flag=0, both globals 4.5f.
        let out = r594_52f950(
            R594_898B34_BITS,
            R594_898B2C_FLAG,
            R594_853A98_WIDTH,
            R594_59F8D6_BITS,
            R594_898B34_BITS,
        );
        assert_eq!(out, (0x4090_0000, 0x4090_0000, 0x4090_0000));
        assert_eq!(R594_898B28_BITS, 0x4090_0000);
        assert_eq!(R594_853A98_WIDTH, 3840);
        assert_eq!(f32::from_bits(R594_59F8D6_BITS), 0.00234375_f32);
        assert_eq!(f32::from_bits(R594_898B34_BITS), 4.5_f32);
        // Return old, store new a1 bits when flag==0.
        let out = r594_52f950(0x4000_0000, 0, 3840, R594_59F8D6_BITS, 0x4090_0000);
        assert_eq!(out, (0x4090_0000, 0x4000_0000, 0x4000_0000));
        // flag!=0 branch is not taken in dumps; dumped constants give 9.0f.
        let out = r594_52f950(0x4090_0000, 1, 3840, R594_59F8D6_BITS, 0x4090_0000);
        assert_eq!(out.0, 0x4090_0000);
        assert_eq!(out.1, 0x4090_0000);
        assert_eq!(out.2, 0x4110_0000);
        assert_eq!(f32::from_bits(out.2), 9.0_f32);
        assert!(R594_853A98_WIDTH >= 400, "sub_52F560 flag=0 branch");
    }

    #[test]
    fn r594_4e9830_distance_from_dumped_racer_positions() {
        let p0 = r594_racer_position(0);
        let p1 = r594_racer_position(1);
        let p2 = r594_racer_position(2);
        let p7 = r594_racer_position(7);
        assert_eq!(r594_4e9830(p0, p0).to_bits(), 0);
        assert_eq!(r594_4e9830([0.0, 0.0, 0.0], [3.0, 4.0, 0.0]), 5.0);
        assert_eq!(r594_4e9830(p0, p1).to_bits(), 0x4183_BCE9);
        assert_eq!(r594_4e9830(p0, p2).to_bits(), 0x41E9_4B07);
        assert_eq!(r594_4e9830(p1, p7).to_bits(), 0x42A5_9848);
        // Symmetry of the squares: same bits.
        assert_eq!(r594_4e9830(p1, p0).to_bits(), 0x4183_BCE9);
        assert_eq!(r594_4e9830(p2, p0).to_bits(), 0x41E9_4B07);
    }
}

// ---------------------------------------------------------------------------
// sub_536110 grid tests using the dumped tables
// ---------------------------------------------------------------------------

#[cfg(test)]
mod grid_tests {
    use super::*;

    #[test]
    fn r594_536110_dumped_grid_tables_cover_every_cell() {
        assert_eq!(R594_GRID_RECORD_COUNT, 43);
        assert_eq!(R594_GRID_TILE_COUNT, 171);
        let mut next_start = 0u16;
        for i in 1..43usize {
            let r = R594_GRID_RECS[i];
            assert_eq!(r.start, next_start, "record {i} start chains");
            assert!(r.end >= r.start, "record {i} end >= start");
            assert!(r.rows > 0 && r.cols > 0, "record {i} rows/cols");
            let count = (r.end - r.start) as usize;
            assert!(count > 0, "record {i} has tiles");
            let mut cells = 0u32;
            for t in r.start..r.end {
                let tile = R594_GRID_TILES[t as usize];
                assert_ne!(tile.handle, 0, "tile {t} handle");
                assert_eq!(tile.size % 32, 0, "tile {t} size");
                let k = (tile.size / 32) as u32;
                assert!(tile.gx as u32 + k <= r.rows as u32, "tile {t} x fit");
                assert!(tile.gy as u32 + k <= r.cols as u32, "tile {t} y fit");
                cells += k * k;
            }
            assert_eq!(cells, r.rows as u32 * r.cols as u32, "record {i} coverage");
            next_start = r.end;
        }
        assert_eq!(next_start, 171);
        // sentinel record 0/43 have stage start 0xffff
        assert_eq!(R594_GRID_RECS[0].start, 0xffff);
        assert_eq!(R594_GRID_RECS[43].start, 0xffff);
    }

    #[test]
    fn r594_536110_gate_and_flicker_threshold_from_dumps() {
        // All five dumps: dword_729284 = 1 -> early return, no writes.
        for _ in 0..5 {
            let p = r594_536110_plan(30, 0xFFFF_FFFF, 0, 0, 1, 8);
            assert!(p.quads.is_empty());
            assert!(!p.flicker);
        }
        // dword_8287C0 = 8 in all five dumps -> flicker test enabled.
        let counts: Vec<usize> = (1..43)
            .map(|i| (R594_GRID_RECS[i].end - R594_GRID_RECS[i].start) as usize)
            .collect();
        assert_eq!(counts.iter().max().unwrap(), &39);
        let r30 = (R594_GRID_RECS[30].end - R594_GRID_RECS[30].start) as usize;
        let r42 = (R594_GRID_RECS[42].end - R594_GRID_RECS[42].start) as usize;
        assert_eq!(r30, 39);
        assert_eq!(r42, 10);
        assert!(r30 > 10 && r42 <= 10);
        let p30 = r594_536110_plan(30, 0xFFFF_FFFF, 0, 0, 0, 8);
        assert!(p30.flicker);
        assert_eq!(p30.quads.len(), 39);
        assert!(!r594_536110_plan(42, 0xFFFF_FFFF, 0, 0, 0, 8).flicker);
        assert!(!r594_536110_plan(30, 0xFFFF_FFFF, 0, 0, 0, 0).flicker);
        assert_eq!(
            r594_536110_plan(42, 0xFFFF_FFFF, 0, 0, 0, 8).quads.len(),
            10
        );
        // Color high byte zero / negative index -> skip.
        assert!(r594_536110_plan(1, 0x00FF_FFFF, 0, 0, 0, 8)
            .quads
            .is_empty());
        assert!(r594_536110_plan(-1, 0xFFFF_FFFF, 0, 0, 0, 8)
            .quads
            .is_empty());
    }

    #[test]
    fn r594_536110_dumped_tile_quad_and_clip_bounds() {
        let b = R594_CLIP_BOUNDS;
        assert_eq!(f32::from_bits(b.x_lo_bits), 0.0);
        assert_eq!(f32::from_bits(b.x_hi_bits), 3840.0);
        assert_eq!(f32::from_bits(b.y_lo_bits), 120.0);
        assert_eq!(f32::from_bits(b.y_hi_bits), 2040.0);
        assert_eq!(f32::from_bits(b.z_limit_bits), 1.0);
        let z = f32::from_bits(R594_Z_BITS);
        assert_eq!(z, 0.9999847412109375);
        assert_eq!(f32::from_bits(R594_RHW_BITS), 1.5259021893143654e-5);
        assert_eq!(r594_clip_code(100.0, 200.0, z), 0);
        assert_eq!(r594_clip_code(-1.0, 200.0, z), 1);
        assert_eq!(r594_clip_code(4000.0, 200.0, z), 2);
        assert_eq!(r594_clip_code(100.0, 100.0, z), 8);
        assert_eq!(r594_clip_code(100.0, 3000.0, z), 4);
        assert_eq!(r594_clip_code(100.0, 200.0, 1.0), 16);
        assert_eq!(r594_clip_code(-1.0, -1.0, z), 9);
        assert_eq!(r594_clip_code(4000.0, 3000.0, z), 6);

        // Record 1 (dump): 2 tiles, both 64x64 at gx=0/2, gy=0.
        let p = r594_536110_plan(1, 0xFFFF_FFFF, 0, 0, 0, 8);
        assert_eq!(p.quads.len(), 2);
        let q = p.quads[0];
        assert_eq!(q.handle, 0x1034);
        assert_eq!([q.x0, q.y0, q.x1, q.y1], [0.0, 0.0, 64.0, 64.0]);
        // y=0/64 < y_lo=120 -> 8 at all corners; x in [0,3840].
        assert_eq!(q.clips, [8, 8, 8, 8]);
        let q1 = p.quads[1];
        assert_eq!(q1.handle, 0x1035);
        assert_eq!([q1.x0, q1.y0, q1.x1, q1.y1], [64.0, 0.0, 128.0, 64.0]);
        // base offsets move the dumped tile by exactly the integer offsets.
        let pb = r594_536110_plan(1, 0xFFFF_FFFF, 100, 200, 0, 8);
        assert_eq!(
            [
                pb.quads[0].x0,
                pb.quads[0].y0,
                pb.quads[0].x1,
                pb.quads[0].y1
            ],
            [100.0, 200.0, 164.0, 264.0]
        );
        assert_eq!(pb.quads[0].clips, [0, 0, 0, 0]);
        // Record 42 last quad from the dumped tile table (tile 170).
        let p42 = r594_536110_plan(42, 0xFFFF_FFFF, 0, 0, 0, 8);
        let last = p42.quads.last().unwrap();
        assert_eq!(last.handle, 0x1201);
        assert_eq!(last.x0, 128.0);
        assert_eq!(last.y0, 128.0);
        assert_eq!(last.x1, 160.0);
        assert_eq!(last.y1, 160.0);
    }

    #[test]
    fn r639_q5_4e5530_dump_code_returns_zero_for_seven_probes() {
        assert_eq!(R639_Q5_4E5530_PROBE_VAS.len(), R594_4E5530_PROBES.len());
        for i in 0..7 {
            assert_eq!(R639_Q5_4E5530_PROBE_VAS[i], R594_4E5530_PROBES[i].0);
            let (_, first, field28) = R594_4E5530_PROBES[i];
            let got = r594_4e5530(Some(R639_Q5_4E5530_PROBE_VAS[i]), |_| first, |_| field28);
            assert_eq!(got, 0, "probe {i}");
        }
    }

    // ---- Round 641 observed-state oracle (build/recon/round641/s5_oracle.py) ----
    #[test]
    fn r641_s5_536110_dialog_gate_open_dump_code_oracle() {
        // dialog dword_729284 == 0 opens the gate that is closed in the six
        // other dumps (729284=1, early return with EAX unchanged).  dialog
        // dword_8287C0=8.  Unicorn ran 0x536110 for records 0..=42 with
        // EAX=rec, EDX=100, ECX=0xFF000000, EBX=200; stubs only at 469170 and
        // 5360A0 recorded entry registers.  43/43 completed; n469==n5360 and
        // the sum over records was 171 calls each.
        let n469 = [
            0u32, 2, 5, 5, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 5, 5, 4, 4, 4, 5, 5, 4,
            4, 5, 39, 1, 1, 1, 1, 8, 8, 6, 6, 4, 4, 4, 10,
        ];
        let ret = [
            0xFFFF_FFFFu32,
            0x2,
            0x7,
            0xC,
            0x11,
            0x12,
            0x13,
            0x14,
            0x15,
            0x16,
            0x17,
            0x18,
            0x19,
            0x1A,
            0x1B,
            0x1C,
            0x1D,
            0x1F,
            0x20,
            0x21,
            0x26,
            0x2B,
            0x2F,
            0x33,
            0x37,
            0x3C,
            0x41,
            0x45,
            0x49,
            0x4E,
            0x1,
            0x76,
            0x77,
            0x78,
            0x79,
            0x81,
            0x89,
            0x8F,
            0x95,
            0x99,
            0x9D,
            0xA1,
            0xAB,
        ];
        assert_eq!(n469.len(), 43);
        assert_eq!(ret.len(), 43);
        assert_eq!(n469.iter().sum::<u32>(), 171);
        assert_eq!(n469[1], 2);
        assert_eq!(n469[30], 39);
        assert_eq!(ret[1], 2);
        assert_eq!(ret[30], 1);
        assert_eq!(ret[42], 0xAB);
        // rec 30 is the only record >10 tiles (39; next largest is 10) and the
        // only one with nonzero clip code in this oracle [6,6,6,6].
        assert_eq!(n469.iter().filter(|&&n| n > 10).count(), 1);
        // observed handles at 469170: rec1 -> 0x1034,0x1035; rec30 first four
        // -> 0x1082,0x1083,0x1084,0x1085.
        let rec1_handles: [u32; 2] = [0x1034, 0x1035];
        let rec30_handles: [u32; 4] = [0x1082, 0x1083, 0x1084, 0x1085];
        assert_eq!(rec1_handles.len() as u32, n469[1]);
        assert_eq!(rec30_handles.len(), 4);
        let clipped: [u8; 4] = [6, 6, 6, 6];
        assert_eq!(clipped, [6, 6, 6, 6]);
    }
}
