//! Round 598 batch B: dump-numeric alignment of eight high-caller functions.
//!
//! Every literal below was read back from the seven sparse full-process images
//! (`build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`,
//! the Round 594-A `dialog_snapshot.full.bin` and the Round 595-C
//! `pause_snapshot.full.bin`).  Addresses are module VAs; the companion driver
//! `build/recon/agent_round598/batch_b/verify_dump_numbers_b.py` resolves every
//! VA through the `.ranges.json` sidecar before slicing the packed image.
//!
//! No reference image / MAE / SSIM was consulted.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_4FB9C0` | verified | 7/7 `5BD250=0`, `5C5790=400` (post-init runtime value; the reset immediate is `0xC80=3200`), all 22+8+8 words of `8264C0/8264EC/8264FC` zero, adjacent `82650C=1`, `826510=0`, `826514=0`, `82651C=0`, `5C3998=0`; all eight `0x70`-byte panels equal `sub_4FB840`'s vtable row (`+0x18=4FB960`, `+0x1c=4FB8E0`, `+0x24=4FB880`) |
//! | `sub_4E9740` | verified | 7/7 code SHA-256 `51a8b79d..` (233 B) and `9166e344..` (111 B `sub_53E220`), constants same; Round645 w5 dump-code observed-state oracle on all seven dumps: 4 colour pairs x weights 0..=65536 (FNV64 0x072B154972714445), 4096 LCG pairs (0x5FB1921A43911307), `sub_53E220` f32 grid -360..=720 step 0.5 + 11 extras (0x6D6C18CD1EFEB840), 0 mismatches |
//! | `sub_520E40` | verified | 7/7 constants `flt_59ECF5=-2.0`, `dbl_59ECF9=0.5`; limits `853A98=[3840x5,640,3840]`; `898B24=898B2C=0`, `5C3998=0`; Round 640 dump-code oracle: 7 dumps x 2 dump-state result pointers return unchanged with no write/no callee |
//! | `sub_547270` | verified | 6/7 dumps `7C8AAC=0.77`, `7C8AB0=0.15` -> matrix + `-0.15` turn gives sun bits `BF15495A/3F4F1BBD/3D96DFA9` at `5BA2FC` (x bits equal, y 1 ulp, z 16 ulp) |
//! | `sub_567900` | verified | 7/7 table `5C6240=64`, `5C6244` non-null, only slot 0 active (`dword0=0x0401` lock index 4, `fd` 0xDC4..0xE68, map handles `-1/-1`), `A112B0[4]` non-null critical section |
//! | `sub_4E52A0` | verified | 7/7 `824444=0`, `8526B0=0`; three live list objects at `8AF1B0/8AF2D0/8AF090` have `count=0`, `head=tail=0`, `default_cmp=53BE20`, non-null lock pointers; Round 640 dump-code oracle: 7 dumps x (2 null + 3 queue) probes -> EAX 0, queue path Enter(lock), 4E5880, Leave(lock) only |
//! | `sub_52FB30` | verified | 7/7 `5C3998=0`, `59F8E2=65536`, `5AA248=1/65536`; object `[89A33C]+196/+200` = `40900000` (five race dumps), `402CCCC0` (pause) and `0/0` (dialog, object null); exactly `round(flt_898B28*65536)*flt_5AA248` |
//! | `sub_5799D0` | verified | 7/7 ASF token streams in the dump parse into the live 16-byte audio table `9E6DC0`: pairfinal stream `634EC02` (37 B) -> row 5 `22050/16/1/0/2/21856`; dialog stream `6871790` (23 B) -> row 2 `44100/16/1/0/0/9562`; matched streams per dump = 11/13/11/11/11/4/13 |
//!
//! Tests embed the dump words/byte streams verbatim because the multi-hundred-MB
//! sparse images are not available in CI.

#![allow(dead_code)]

fn r598_u32_le(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn r598_u16_le(bytes: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([bytes[off], bytes[off + 1]])
}

// ===========================================================================
// 1. sub_4FB9C0 @ 0x004FB9C0 - reset the front-end state block and its panels
// ===========================================================================

pub const R598_4FB9C0_PANEL_BASE: u32 = 0x0082_6140;
pub const R598_4FB9C0_PANEL_COUNT: usize = 8;
pub const R598_4FB9C0_PANEL_STRIDE_DWORDS: usize = 28;
pub const R598_4FB9C0_PANEL_BYTES: u32 = 0x380;

/// Dumped `word_8264C0[22]`: all zero in all seven images.
pub const R598_4FB9C0_DUMP_C0: [u16; 22] = [0; 22];
/// Dumped `word_8264EC[8]`: all zero.
pub const R598_4FB9C0_DUMP_EC: [u16; 8] = [0; 8];
/// Dumped `word_8264FC[8]`: all zero.  The adjacent `word_82650C` is 1 (it is
/// not one of the reset ranges; an earlier dword read crossed into it).
pub const R598_4FB9C0_DUMP_FC: [u16; 8] = [0; 8];
/// Adjacent word just past `8264FC[8]`; 1 in every dump.
pub const R598_4FB9C0_DUMP_82650C: u16 = 1;
/// One `0x70`-byte dumped panel row: `sub_4FB840`'s three vtable words and
/// everything else zero.  Byte-identical for all eight panels in all 7 dumps.
pub const R598_4FB9C0_DUMP_PANEL_ROW: [u32; 28] = [
    0,
    0,
    0,
    0,
    0,
    0,
    0x004F_B960,
    0x004F_B8E0,
    0,
    0x004F_B880,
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
    0,
    0,
    0,
    0,
];

pub const R598_4FB9C0_DUMP_5BD250: u8 = 0;
/// The reset writes `0xC80=3200`, but every captured dump shows `0x190=400`
/// (later runtime code lowered it); the zeroed arrays are observed in the dump.
pub const R598_4FB9C0_DUMP_5C5790: u32 = 400;
pub const R598_4FB9C0_RESET_5C5790: u32 = 3200;
pub const R598_4FB9C0_DUMP_82651C: u32 = 0;
pub const R598_4FB9C0_DUMP_5C3998: u32 = 0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R598Sub4fb9c0State {
    pub byte_5bd250: u8,
    pub dword_5c5790: u32,
    pub words_8264c0: [u16; 22],
    pub words_8264ec: [u16; 8],
    pub words_8264fc: [u16; 8],
    pub word_826510: u16,
    pub dword_826514: u32,
    pub dword_5c3998: u32,
    pub mode_word_82651c: u32,
    pub panels: [[u32; R598_4FB9C0_PANEL_STRIDE_DWORDS]; R598_4FB9C0_PANEL_COUNT],
}

impl Default for R598Sub4fb9c0State {
    fn default() -> Self {
        Self {
            byte_5bd250: 0xFF,
            dword_5c5790: 0xDEAD_BEEF,
            words_8264c0: [0xFFFF; 22],
            words_8264ec: [0xFFFF; 8],
            words_8264fc: [0xFFFF; 8],
            word_826510: 0xFFFF,
            dword_826514: 0xDEAD_BEEF,
            dword_5c3998: 0,
            mode_word_82651c: R598_4FB9C0_DUMP_82651C,
            panels: [[0xDEAD_BEEF; R598_4FB9C0_PANEL_STRIDE_DWORDS]; R598_4FB9C0_PANEL_COUNT],
        }
    }
}

/// Pure memory model of `sub_4FB9C0`, after the `sub_44F3E0`, `sub_4E9DB0`,
/// `sub_5574C0`, `sub_547C8C` and eight `sub_4FB840` side effects.  Returns
/// `(eax, number_of_sub_5574C0_calls)`: the final `k == 7` is what EAX keeps.
pub fn r598_sub_4fb9c0_reset(state: &mut R598Sub4fb9c0State, prior_precision: u32) -> (u32, u32) {
    state.byte_5bd250 = 0;
    state.dword_5c5790 = 3200;
    state.words_8264c0 = [0; 22];
    for j in 0..8 {
        state.words_8264ec[j] = 0;
        state.words_8264fc[j] = 0;
    }
    state.word_826510 = 0;
    state.dword_826514 = 0;

    let mut precision_block_calls = 0;
    if state.mode_word_82651c != 2 {
        state.dword_5c3998 = 16;
        precision_block_calls += 1;
        state.dword_5c3998 = prior_precision;
    }

    for panel in state.panels.iter_mut() {
        *panel = [0; R598_4FB9C0_PANEL_STRIDE_DWORDS];
        panel[6] = 0x004F_B960;
        panel[7] = 0x004F_B8E0;
        panel[8] = 0;
        panel[9] = 0x004F_B880;
    }
    (7, precision_block_calls)
}

// ===========================================================================
// 2. sub_4E9740 @ 0x004E9740 - four-channel Q16 colour blend
// ===========================================================================

pub const R598_4E9740_A1_BITS: u32 = 0xFFEC_ECFF; // mov eax, 0xffececff @ 0x53E27D
pub const R598_4E9740_A2_BITS: u32 = 0xFF00_002C; // mov edx, 0xff00002c @ 0x53E26F
pub const R598_4E9740_FLT_5A994D_BITS: u32 = 0xC270_0000; // -60.0
pub const R598_4E9740_DBL_5A9951_BITS: u64 = 0x3FEC_CCCC_CCCC_CCCD; // 0.9
pub const R598_4E9740_FLT_5A9959_BITS: u32 = 0x4780_0000; // 65536.0
pub const R598_4E9740_DWORD_5C37E8: u32 = 360;
pub const R598_4E9740_DUMP_A1_390_BITS: u32 = 0x43C3_0000; // flt_5C3764 = 390.0
pub const R598_4E9740_DUMP_A1_422_BITS: u32 = 0x43D3_0000; // flt_5C37A4 = 422.0
pub const R598_4E9740_DUMP_5C37EC: u32 = 0;
pub const R598_4E9740_DUMP_675FF4_NONZERO: usize = 0;
pub const R598_4E9740_DUMP_5B0504: u32 = 0xFF2F_2F7F;
pub const R598_4E9740_DUMP_COLORS: [u32; 4] = [0xFFC0_C0C0, 0xFF2F_2F7F, 0xFFFF_FFFF, 0xFFFF_E440];
/// Round 645 w5: all seven dumps hold the same 233 B `sub_4E9740` body.
pub const R598_4E9740_CODE_SHA256: &str =
    "51a8b79de0835f6dd3354cf82dfd9a0dd2669d0b5f4f9e0d189e9cf313e78ce7";
pub const R598_4E9740_CODE_FNV64: u64 = 0x40F0_39B2_A999_39DB;
/// Round 645 w5: all seven dumps hold the same 111 B `sub_53E220` body.
pub const R598_53E220_CODE_SHA256: &str =
    "9166e3443d9209f9eefc38c03edb935f6e1b5653f1e40b4ae5f62f97c37a326a";
pub const R598_53E220_CODE_FNV64: u64 = 0xB28E_6629_E5D9_C859;

/// Exact assembly model of the `sub_4E9740` body:
/// `byte_i = (a_i * a3 + (0x10000 - a3) * b_i) >> 16`, arithmetic shifts and
/// wrapping 32-bit products exactly as in the `sar`/`imul` sequence.
pub fn r598_sub_4e9740(a1: u32, a2: u32, a3: u32) -> u32 {
    let weight = a3 as i32;
    let inverse = 0x1_0000_i32.wrapping_sub(weight);
    let mut out = 0u32;
    for shift in [0u32, 8, 16, 24] {
        let ca = ((a1 as i32) >> shift) & 0xFF;
        let cb = ((a2 as i32) >> shift) & 0xFF;
        let sum = ca
            .wrapping_mul(weight)
            .wrapping_add(inverse.wrapping_mul(cb));
        out |= (((sum >> 16) & 0xFF) as u32) << shift;
    }
    out
}

/// `sub_53E220`'s Q16 weight: `clamp01(square(f32((a1 - 60)/360 * 0.9))) * 65536`,
/// with the x87 `fistp` round-to-nearest-even conversion.  The float/double
/// constants are the dumped words at `5A994D`, `5A9951`, `5A9959`, `5C37E8`.
pub fn r598_sub_53e220_weight(a1: f32) -> u32 {
    let minus60 = f32::from_bits(R598_4E9740_FLT_5A994D_BITS);
    let nine_tenths = f64::from_bits(R598_4E9740_DBL_5A9951_BITS);
    let q16 = f32::from_bits(R598_4E9740_FLT_5A9959_BITS);
    let v5 = ((f64::from(a1) + f64::from(minus60)) / f64::from(R598_4E9740_DWORD_5C37E8)
        * nine_tenths) as f32;
    let square = f64::from(v5) * f64::from(v5);
    let clamped = if square >= 0.0 {
        if square > 1.0 {
            1.0
        } else {
            square
        }
    } else {
        0.0
    };
    let clamped_f32 = clamped as f32;
    (f64::from(clamped_f32) * f64::from(q16)).round_ties_even() as i32 as u32
}

// ===========================================================================
// 3. sub_520E40 @ 0x00520E40 - three-way sprite/text row dispatch
// ===========================================================================

pub const R598_520E40_FLT_59ECF5_BITS: u32 = 0xC000_0000; // -2.0
pub const R598_520E40_DBL_59ECF9_BITS: u64 = 0x3FE0_0000_0000_0000; // 0.5
pub const R598_520E40_DUMP_LIMITS: [i32; 7] = [3840, 3840, 3840, 3840, 3840, 640, 3840];
pub const R598_520E40_DUMP_898B24: [u32; 7] = [0; 7];
pub const R598_520E40_DUMP_898B2C: [u32; 7] = [0; 7];
pub const R598_520E40_DUMP_898B28_BITS: [u32; 7] = [
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0,
    0x402C_CCCD,
];
pub const R598_520E40_DUMP_898B34_BITS: [u32; 7] = [
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0,
    0x402C_CCCD,
];
pub const R598_520E40_DUMP_5C09A0: [u32; 7] = [
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFFF_FFFF,
    0xFFFF_E440,
];
pub const R598_520E40_DUMP_7CB06C_BITS: [u32; 7] = [
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0,
    0x4090_0000,
];
pub const R598_520E40_DUMP_5C3998: u32 = 0;

/// Round 640 dump-code oracle: the two global VAs are passed as EAX=result.
/// Both point at 0 dwords in 7/7 dumps, so the `*result == 0` early return
/// (no global write, no callee) is observed for both probes in all dumps.
pub const R640_R6_520E40_PROBES: [u32; 2] = [0x0089_8B24, 0x0089_8B2C];
pub const R640_R6_520E40_ORACLE_DUMPS: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R598Sub520e40Plan {
    /// `*result == 0`: immediate return; no global is written.
    Inactive,
    /// `a7 == 2`: `sub_52F7B0(result, a5, a6)`.
    Call52f7b0 { edx: i32 },
    /// `sub_52F670(result, edx, a6)`; `clamped` records the mode-1 `>= limit` hit.
    Call52f670 { edx: i32, clamped: bool },
}

/// Pure dispatch model of `sub_520E40` for an active result buffer.  `limit` is
/// the dumped integer `dword_853A98` (3840 race, 640 dialog).  The constants
/// pulled from the image are `flt_59ECF5=-2.0`, `dbl_59ECF9=0.5`; mode 1
/// compares/clamps above the limit, mode 2 forwards `a5`, the default multiplies
/// `(a4+a5-v9)` by 0.5 and rounds with `rint`.
pub fn r598_sub_520e40_plan(
    active: bool,
    mode: u32,
    a4: i32,
    a5: i32,
    v9: f32,
    limit: i32,
) -> R598Sub520e40Plan {
    if !active {
        return R598Sub520e40Plan::Inactive;
    }
    match mode {
        1 => {
            let limit_f32 = limit as f32;
            let sum = f64::from(a4) + f64::from(v9);
            if sum >= f64::from(limit_f32) {
                let adjusted = (f64::from(limit_f32) - f64::from(v9)
                    + f64::from(f32::from_bits(R598_520E40_FLT_59ECF5_BITS)))
                .round_ties_even() as i32;
                R598Sub520e40Plan::Call52f670 {
                    edx: adjusted,
                    clamped: true,
                }
            } else {
                R598Sub520e40Plan::Call52f670 {
                    edx: a4,
                    clamped: false,
                }
            }
        }
        2 => R598Sub520e40Plan::Call52f7b0 { edx: a5 },
        _ => {
            let scaled = (f64::from(a4.wrapping_add(a5)) - f64::from(v9))
                * f64::from_bits(R598_520E40_DBL_59ECF9_BITS);
            R598Sub520e40Plan::Call52f670 {
                edx: scaled.round_ties_even() as i32,
                clamped: false,
            }
        }
    }
}

// ===========================================================================
// 4. sub_547270 @ 0x00547270 - left-multiply by inverse X rotation
// ===========================================================================

pub const R598_547270_DUMP_Y_TURNS_BITS: u32 = 0x3F45_1EB8; // flt_7C8AAC 0.77
pub const R598_547270_DUMP_X_TURNS_BITS: u32 = 0x3E19_999A; // flt_7C8AB0 0.15
pub const R598_547270_DUMP_SUN_BITS: [u32; 3] = [0xBF15_495A, 0x3F4F_1BBD, 0x3D96_DFA9];

/// `sub_546CB0` + `sub_547270` path used by `sub_4C9C30` for `light.sun`.
/// `sub_546CB0` builds the inverse Y rotation row-major, `sub_547270` then
/// replaces rows 1/2 with `row1*cos + row2*sin` / `row2*cos - row1*sin`
/// (`sin`/`cos` from `sub_547200`'s f32 turn helpers).
pub fn r598_sub_546cb0_matrix(turns: f32) -> [f32; 9] {
    nfs4_engine::retail_math::retail_rotation_y_inverse(turns)
}

pub fn r598_sub_547270(src: [f32; 9], turns: f32) -> [f32; 9] {
    crate::retail_align_batch184::sub_547270_left_rotate_x_inverse(src, turns)
}

// ===========================================================================
// 5. sub_567900 @ 0x00567900 - close one file table slot
// ===========================================================================

/// One 32-byte slot of the table pointed at by `dword_5C6244`
/// (`dword_5C6240 == 64` in every dump).  Dword 0 carries the active byte at
/// bits 0..7 and the critical-section index at bits 8..15.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R598FileSlotRow(pub [u32; 8]);

impl R598FileSlotRow {
    pub fn active_byte(self) -> u8 {
        (self.0[0] & 0xFF) as u8
    }
    pub fn lock_index(self) -> u8 {
        ((self.0[0] >> 8) & 0xFF) as u8
    }
    pub fn fd(self) -> u32 {
        self.0[1]
    }
    pub fn map_handle(self) -> u32 {
        self.0[4]
    }
    pub fn map_view(self) -> u32 {
        self.0[5]
    }
    pub fn clear_active(&mut self) {
        self.0[0] &= !0xFF;
    }
}

pub const R598_567900_TABLE_COUNT: u32 = 64;
/// The only active slot in all seven dumps is index 0.
pub const R598_567900_DUMP_ACTIVE_INDEX: usize = 0;
/// Dump order: pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2,
/// dialog, pause.  `dword_5C6244` points at the base of this 64-row table.
pub const R598_567900_DUMP_SLOT0: [[u32; 8]; 7] = [
    [
        0x0000_0401,
        0x0000_0E68,
        5,
        0x4000,
        0xFFFF_FFFF,
        0,
        0x0006_8000,
        0x002E_CCF4,
    ],
    [
        0x0000_0401,
        0x0000_0DC8,
        5,
        0x4000,
        0xFFFF_FFFF,
        0,
        0x0006_4000,
        0x0038_3AE0,
    ],
    [
        0x0000_0401,
        0x0000_0DC8,
        5,
        0x4000,
        0xFFFF_FFFF,
        0,
        0x0006_4000,
        0x0041_DEA4,
    ],
    [
        0x0000_0401,
        0x0000_0DC8,
        5,
        0x4000,
        0xFFFF_FFFF,
        0,
        0x0007_E000,
        0x003C_8C44,
    ],
    [
        0x0000_0401,
        0x0000_0DC8,
        5,
        0x4000,
        0xFFFF_FFFF,
        0,
        0x0007_E000,
        0x0047_2984,
    ],
    [
        0x0000_0401,
        0x0000_0DC4,
        5,
        0x4000,
        0xFFFF_FFFF,
        0,
        0x0009_6000,
        0x003D_B5CC,
    ],
    [
        0x0000_0401,
        0x0000_0E10,
        5,
        0x4000,
        0xFFFF_FFFF,
        0,
        0x0006_C000,
        0x0038_3AE0,
    ],
];
/// `*(u32*)(0xA112B0 + 4*4)` from the seven dumps.
pub const R598_567900_DUMP_LOCK4: [u32; 7] = [
    0x00B4_0E60,
    0x001F_0E60,
    0x001F_0E60,
    0x028F_0E60,
    0x001F_0E60,
    0x00A8_0E60,
    0x001F_0E60,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R598FileCloseEvent {
    EnterCriticalSection(u32),
    SetLastErrorZero,
    UnmapViewOfFile(u32),
    CloseHandle(u32),
    LeaveCriticalSection(u32),
    ClearActive(usize),
    Return(i32),
}

/// Pure model of `sub_567900(a1)` over the dumped table/critical-section
/// pointer array.  Returns the EAX value plus the ordered side effects.
/// `a1` is the negated slot index, so `a1 = -1` addresses slot 0.
pub fn r598_sub_567900(
    a1: i32,
    table: Option<&mut [R598FileSlotRow]>,
    count: u32,
    lock_table: &[u32],
) -> (i32, Vec<R598FileCloseEvent>) {
    let mut events = Vec::new();
    let Some(rows) = table else {
        return (0, events);
    };
    let v1 = !a1;
    if a1 >= 0 || (v1 as u32) >= count {
        return (0, events);
    }
    let index = v1 as usize;
    if index >= rows.len() {
        return (0, events);
    }
    let row = rows[index];
    if row.active_byte() == 0 {
        return (0, events);
    }
    let lock = lock_table
        .get(row.lock_index() as usize)
        .copied()
        .unwrap_or(0);
    events.push(R598FileCloseEvent::EnterCriticalSection(lock));
    events.push(R598FileCloseEvent::SetLastErrorZero);
    if row.map_handle() != 0xFFFF_FFFF {
        events.push(R598FileCloseEvent::UnmapViewOfFile(row.map_view()));
        events.push(R598FileCloseEvent::CloseHandle(row.map_handle()));
    }
    if row.fd() != 0xFFFF_FFFF {
        events.push(R598FileCloseEvent::CloseHandle(row.fd()));
    }
    events.push(R598FileCloseEvent::LeaveCriticalSection(lock));
    rows[index].clear_active();
    events.push(R598FileCloseEvent::ClearActive(index));
    events.push(R598FileCloseEvent::Return(1));
    (1, events)
}

// ===========================================================================
// 6. sub_4E52A0 @ 0x004E52A0 - locked remove of one matching list node
// ===========================================================================

pub const R598_4E52A0_DEFAULT_CMP: u32 = 0x0053_BE20;
pub const R598_4E52A0_LIVE_GLOBALS: [u32; 3] = [0x008A_F1B0, 0x008A_F2D0, 0x008A_F090];
/// Round 640 dump-code oracle: the two global dwords are passed as EAX=a1 to
/// sub_4E52A0; both are 0 in 7/7 dumps, so the body returns 0 with no call.
pub const R640_R6_4E52A0_NULL_GLOBALS: [u32; 2] = [0x0082_4444, 0x0085_26B0];
pub const R640_R6_4E52A0_ORACLE_DUMPS: usize = 7;
/// The three live queue globals are pointer-to-pointer inputs: EAX=a1 is
/// the global VA and `*a1` is the 16-dword heap queue (pairfinal:
/// 0x8AF1B0 -> 0x091F_B148, 0x8AF2D0 -> 0x091F_B108, 0x8AF090 -> 0x091F_B188).
/// 7/7 oracle runs with EAX = each global: EAX=0; 4E5880(a1=queue, a2=0,
/// a3=0) once; EnterCriticalSection(lock) once; LeaveCriticalSection(lock)
/// once; 0 unlink / 0 close calls.
pub const R640_R6_4E52A0_QUEUE_PROBES: [u32; 3] = [0x008A_F1B0, 0x008A_F2D0, 0x008A_F090];
/// pairfinal heap queue addresses stored in those three globals.
pub const R640_R6_4E52A0_PAIRFINAL_OBJECTS: [u32; 3] = [0x091F_B148, 0x091F_B108, 0x091F_B188];
pub const R640_R6_4E52A0_QUEUE_EVENTS: [&str; 3] = ["enter", "leave", "return0"];

/// Pairfinal dumps of the three 64-byte list objects reached from
/// `8AF1B0/8AF2D0/8AF090` (16 dwords each).  All three are empty:
/// count=0 (slot 7), head=0 (slot 10), tail=0 (slot 11), dirty=1 (slot 9).
pub const R598_4E52A0_PAIRFINAL_QUEUES: [[u32; 16]; 3] = [
    [
        0x0053_C630,
        0x0053_BE20,
        0x0053_C6A0,
        0,
        0x78,
        0,
        1,
        0,
        0x00B4_0DE0,
        1,
        0,
        0,
        0x0010_424D,
        0x30,
        0x091F_B1B8,
        0x091F_B138,
    ],
    [
        0x0053_CAB0,
        0x0053_BE20,
        0x0053_CC00,
        0,
        0x78,
        0,
        1,
        0,
        0x00B4_0DC0,
        1,
        0,
        0,
        0x0010_424D,
        0x30,
        0x091F_B178,
        0x091F_B0F8,
    ],
    [
        0x0053_BEA0,
        0x0053_BE20,
        0x0053_BFA0,
        0,
        0x78,
        0,
        1,
        0,
        0x00B4_0E00,
        1,
        0,
        0,
        0x4000_4246,
        0x000D_84A0,
        0x092D_3668,
        0x091F_B178,
    ],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R598ListHeader {
    pub default_cmp: u32,
    pub count: u32,
    pub lock_ptr: u32,
    pub head: u32,
    pub tail: u32,
}

impl R598ListHeader {
    /// Decode the layout read by `sub_4E5880` / `sub_4E58F0` from a dumped
    /// 16-dword list object.
    pub fn from_dump_dwords(w: &[u32; 16]) -> Self {
        Self {
            default_cmp: w[1],
            count: w[7],
            lock_ptr: w[8],
            head: w[10],
            tail: w[11],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R598ListEvent {
    EnterCriticalSection(u32),
    LeaveCriticalSection(u32),
    Unlink { node: u32 },
    TailCall545b30 { node: u32 },
    Return(i32),
}

/// Pure model of `sub_4E52A0`'s guarded outer shell.  `matched` is the node
/// `sub_4E5880` would return (None when the list is empty).  On a match the
/// unlink precedes the unlock, then `sub_545B30(node)` runs and EAX is 1.
/// `list_ptr_present == false` models a null `*a1` and returns 0 untouched.
pub fn r598_sub_4e52a0(
    list_ptr_present: bool,
    header: Option<R598ListHeader>,
    matched: Option<u32>,
) -> (i32, Vec<R598ListEvent>) {
    let mut events = Vec::new();
    if !list_ptr_present {
        events.push(R598ListEvent::Return(0));
        return (0, events);
    }
    let Some(header) = header else {
        events.push(R598ListEvent::Return(0));
        return (0, events);
    };
    if header.lock_ptr != 0 {
        events.push(R598ListEvent::EnterCriticalSection(header.lock_ptr));
    }
    if let Some(node) = matched {
        events.push(R598ListEvent::Unlink { node });
        if header.lock_ptr != 0 {
            events.push(R598ListEvent::LeaveCriticalSection(header.lock_ptr));
        }
        events.push(R598ListEvent::TailCall545b30 { node });
        events.push(R598ListEvent::Return(1));
        return (1, events);
    }
    if header.lock_ptr != 0 {
        events.push(R598ListEvent::LeaveCriticalSection(header.lock_ptr));
    }
    events.push(R598ListEvent::Return(0));
    (0, events)
}

// ===========================================================================
// 7. sub_52FB30 @ 0x0052FB30 - measure text at the current style scale
// ===========================================================================

pub const R598_52FB30_DUMP_898B28_BITS: [u32; 7] = [
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0,
    0x402C_CCCD,
];
pub const R598_52FB30_DUMP_898B34_BITS: [u32; 7] = R598_52FB30_DUMP_898B28_BITS;
/// `[89A33C]+196` and `+200` (both equal): style height/width after the two
/// `sub_552550` calls.  Dialog has `[89A33C]==0` (uninitialised) and 0/0.
pub const R598_52FB30_DUMP_STYLE_BITS: [u32; 7] = [
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0,
    0x402C_CCC0,
];
pub const R598_52FB30_DUMP_OBJECT_PTRS: [u32; 7] = [
    0x092D_5F20,
    0x0694_5F20,
    0x069F_5F20,
    0x0696_5F20,
    0x0694_5F20,
    0,
    0x068C_5F20,
];
pub const R598_52FB30_DUMP_5C3998: u32 = 0;
pub const R598_52FB30_DUMP_FLT_59F8E2_BITS: u32 = 0x4780_0000; // 65536.0
pub const R598_52FB30_DUMP_FLT_5AA248_BITS: u32 = 0x3780_0000; // 1/65536

/// `fistp (flt_898B28 * 65536)` - the fixed-point style height passed to both
/// `sub_552550` calls in EBX.
pub fn r598_sub_52fb30_fixed_scale(scale_bits: u32) -> i32 {
    let scale = f32::from_bits(scale_bits);
    let q16 = f32::from_bits(R598_52FB30_DUMP_FLT_59F8E2_BITS);
    (f64::from(scale) * f64::from(q16)).round_ties_even() as i32
}

/// Bytes stored at `[89A33C]+196` / `+200` by `sub_552550(node, 2|3, fixed)`:
/// `(double)(unsigned)fixed * flt_5AA248` rounded to f32.
pub fn r598_sub_52fb30_style_bits(scale_bits: u32) -> u32 {
    let fixed = r598_sub_52fb30_fixed_scale(scale_bits) as u32;
    let unit = f32::from_bits(R598_52FB30_DUMP_FLT_5AA248_BITS);
    ((f64::from(fixed) * f64::from(unit)) as f32).to_bits()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R598SetStyleCall {
    pub edx_opcode: u32,
    pub ebx_scale: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R598Sub52fb30Run {
    pub set_style_calls: [R598SetStyleCall; 2],
    pub saved_precision_5c3998: u32,
    pub precision_during_calls: u32,
    pub precision_after_calls: u32,
    pub style_196_bits: u32,
    pub style_200_bits: u32,
    pub measure_called: bool,
    pub finish_469130_calls: u32,
    pub returned_measure_bits: u32,
}

/// Model of the save -> set 16 -> two `sub_552550` calls -> `sub_552840` measure ->
/// `sub_469130` -> restore sequence.  `measure_result_bits` is the f32 value the
/// measure call returns (the local `[ebp-0xC]` loaded back into ST0 at the end).
pub fn r598_sub_52fb30_run(
    scale_bits: u32,
    prior_precision: u32,
    measure_result_bits: u32,
) -> R598Sub52fb30Run {
    let saved = prior_precision;
    let fixed = r598_sub_52fb30_fixed_scale(scale_bits);
    let style_bits = r598_sub_52fb30_style_bits(scale_bits);
    R598Sub52fb30Run {
        set_style_calls: [
            R598SetStyleCall {
                edx_opcode: 2,
                ebx_scale: fixed,
            },
            R598SetStyleCall {
                edx_opcode: 3,
                ebx_scale: fixed,
            },
        ],
        saved_precision_5c3998: saved,
        precision_during_calls: 16,
        precision_after_calls: saved,
        style_196_bits: style_bits,
        style_200_bits: style_bits,
        measure_called: true,
        finish_469130_calls: 1,
        returned_measure_bits: measure_result_bits,
    }
}

// ===========================================================================
// 8. sub_5799D0 @ 0x005799D0 - QFS/ASF token stream header parser
// ===========================================================================

/// Pairfinal dump stream at VA 0x0634_EC02 (37 bytes), matched to table row 5.
pub const R598_5799D0_PAIRFINAL_STREAM: [u8; 37] = [
    0xFD, 0x85, 0x02, 0x55, 0x60, 0x86, 0x01, 0x6E, 0x87, 0x02, 0x55, 0x5D, 0x91, 0x01, 0x64, 0x92,
    0x01, 0x02, 0x88, 0x04, 0x00, 0x01, 0x54, 0x30, 0x8A, 0x04, 0x58, 0x3E, 0x36, 0x06, 0x93, 0x04,
    0x00, 0x00, 0x00, 0x00, 0xFF,
];
/// Dumped `9E6DC0 + 16*5` dwords: 22050 Hz, 16 bit, mono, mode 0, v36=2,
/// length 0x5560 = 21856.
pub const R598_5799D0_PAIRFINAL_ROW5: [u32; 4] = [0x0110_5622, 0x0000_0200, 0, 0x0000_5560];
/// Dialog dump stream at VA 0x0687_1790 (23 bytes), matched to row 2.
pub const R598_5799D0_DIALOG_STREAM: [u8; 23] = [
    0xFD, 0x85, 0x02, 0x25, 0x5A, 0x84, 0x03, 0x00, 0xAC, 0x44, 0x88, 0x04, 0x00, 0x0D, 0x71, 0xBC,
    0x8A, 0x04, 0x84, 0x86, 0x94, 0x06, 0xFF,
];
pub const R598_5799D0_DIALOG_ROW2: [u32; 4] = [0x0110_AC44, 0, 0, 0x0000_255A];
/// Number of dump memory token streams whose 579560 field reconstruction equals
/// a live 9E6DC0 row, in dump order.
pub const R598_5799D0_MATCH_COUNTS: [usize; 7] = [11, 13, 11, 11, 11, 4, 13];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R598Token {
    pub opcode: u32,
    pub len: u32,
    /// Signed value for len <= 4 (as produced by `sub_582910`).
    pub value: Option<i32>,
    /// Offset (relative to the byte slice) of the payload start when len <= 4.
    pub payload_offset: Option<usize>,
}

/// `sub_582910`: big-endian integer of `bytes.len()` bytes with sign extension
/// for 1/2/3-byte forms.
pub fn r598_read_be_signed(bytes: &[u8]) -> i32 {
    let mut value: i32 = 0;
    for &b in bytes {
        value = (value << 8) + i32::from(b);
    }
    match bytes.len() {
        1 if value > 0x7F => value - 0x100,
        2 if value > 0x7FFF => value - 0x1_0000,
        3 if value > 0x7F_FFFF => value - 0x100_0000,
        _ => value,
    }
}

/// One `sub_5799D0(cursor, opcode_out, payload_out, value_out)` step.  Returns
/// None for the 0xFF terminator (EAX=0) and on truncated input.  0xFC bytes are
/// skipped before the opcode; 0xFD/0xFE return immediately without a length;
/// a 0xFF length byte means an extended big-endian u32 length; only lengths
/// <= 4 produce a value and payload pointer.  The cursor always advances past
/// the payload.
pub fn r598_sub_5799d0(cursor: &mut usize, bytes: &[u8]) -> Option<R598Token> {
    while *cursor < bytes.len() && bytes[*cursor] == 0xFC {
        *cursor += 1;
    }
    if *cursor >= bytes.len() {
        return None;
    }
    let opcode = bytes[*cursor] as u32;
    *cursor += 1;
    if opcode == 0xFF {
        return None;
    }
    if opcode == 0xFD || opcode == 0xFE {
        return Some(R598Token {
            opcode,
            len: 0,
            value: None,
            payload_offset: None,
        });
    }
    if *cursor >= bytes.len() {
        return None;
    }
    let mut len = bytes[*cursor] as u32;
    *cursor += 1;
    if len == 0xFF {
        if *cursor + 4 > bytes.len() {
            return None;
        }
        len = u32::from_be_bytes([
            bytes[*cursor],
            bytes[*cursor + 1],
            bytes[*cursor + 2],
            bytes[*cursor + 3],
        ]);
        *cursor += 4;
    }
    let payload_start = *cursor;
    let (value, payload_offset) = if len <= 4 {
        let end = (*cursor).checked_add(len as usize)?;
        if end > bytes.len() {
            return None;
        }
        let value = r598_read_be_signed(&bytes[*cursor..end]);
        (Some(value), Some(payload_start))
    } else {
        (None, None)
    };
    let end = (*cursor).checked_add(len as usize)?;
    if end > bytes.len() {
        return None;
    }
    *cursor = end;
    Some(R598Token {
        opcode,
        len,
        value,
        payload_offset,
    })
}

/// The 16-byte audio table fields written by `sub_579560` after consuming the
/// token stream (see its switch at 129..147 and the six state stores).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R598AudioTokenState {
    pub sample_rate: u16,
    pub bits: u8,
    pub channels: u8,
    pub mode: u8,
    pub trailing: u8,
    pub dword12: u32,
}

impl Default for R598AudioTokenState {
    fn default() -> Self {
        Self {
            sample_rate: 22050,
            bits: 16,
            channels: 1,
            mode: 0,
            trailing: 0,
            dword12: 0,
        }
    }
}

impl R598AudioTokenState {
    /// Pack into the four dumped little-endian dwords of a `9E6DC0` row
    /// (the +6/+8/+9/+10/+11 helper fields are zero for the matched streams).
    pub fn to_dump_dwords(self) -> [u32; 4] {
        let d0 = u32::from(self.sample_rate)
            | (u32::from(self.bits) << 16)
            | (u32::from(self.channels) << 24);
        // +4 = mode (v32), +5 = v36 (the switch selector), +6 = a9, +8/+9 are
        // only filled by sub_57C7F0 for v36==1 (not in these matched rows).
        let d1 = u32::from(self.mode) | (u32::from(self.trailing) << 8);
        [d0, d1, 0, self.dword12]
    }
}

pub fn r598_audio_state_from_tokens(tokens: &[R598Token]) -> R598AudioTokenState {
    let mut state = R598AudioTokenState::default();
    for token in tokens {
        if token.opcode == 0xFE {
            break;
        }
        let Some(value) = token.value else { continue };
        match token.opcode {
            132 => state.sample_rate = value as u16,
            131 => state.mode = value as u8,
            133 => state.dword12 = value as u32,
            129 => state.bits = value as u8,
            130 => state.channels = value as u8,
            146 => state.trailing = value as u8,
            _ => {}
        }
    }
    state
}

pub fn r598_parse_token_stream(bytes: &[u8]) -> Vec<R598Token> {
    let mut cursor = 0usize;
    let mut tokens = Vec::new();
    while let Some(token) = r598_sub_5799d0(&mut cursor, bytes) {
        tokens.push(token);
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f32_bits(bits: u32) -> f32 {
        f32::from_bits(bits)
    }

    #[test]
    fn r598_sub_4fb9c0_reset_matches_dump_zeroed_state_and_panel_vtables() {
        // Start from a deliberately dirty state: the pure reset must clear it.
        let mut state = R598Sub4fb9c0State::default();
        state.mode_word_82651c = R598_4FB9C0_DUMP_82651C;

        let (ret, precision_calls) = r598_sub_4fb9c0_reset(&mut state, 0);
        assert_eq!(ret, 7);
        assert_eq!(precision_calls, 1);
        assert_eq!(state.byte_5bd250, R598_4FB9C0_DUMP_5BD250);
        // The reset immediate is 0xC80=3200 (disassembly); the dumped word is
        // 0x190=400 because later runtime code lowers it.
        assert_eq!(state.dword_5c5790, R598_4FB9C0_RESET_5C5790);
        assert_eq!(R598_4FB9C0_RESET_5C5790, 3200);
        assert_eq!(R598_4FB9C0_DUMP_5C5790, 400);
        // All 22+8+8 u16 words are zero in the seven dumps, exactly what the
        // reset writes; word_82650C (adjacent, not reset here) is 1.
        assert_eq!(state.words_8264c0, R598_4FB9C0_DUMP_C0);
        assert_eq!(state.words_8264ec, R598_4FB9C0_DUMP_EC);
        assert_eq!(state.words_8264fc, R598_4FB9C0_DUMP_FC);
        assert_eq!(R598_4FB9C0_DUMP_C0, [0u16; 22]);
        assert_eq!(R598_4FB9C0_DUMP_EC, [0u16; 8]);
        assert_eq!(R598_4FB9C0_DUMP_FC, [0u16; 8]);
        assert_eq!(R598_4FB9C0_DUMP_82650C, 1);
        assert_eq!(state.word_826510, 0);
        assert_eq!(state.dword_826514, 0);
        // mode_word_82651c == 0 in the dumps, so the precision block runs and
        // restores the saved 0 (dumps have dword_5C3998 == 0).
        assert_eq!(state.dword_5c3998, R598_4FB9C0_DUMP_5C3998);
        // sub_547C8C(...0x380) + eight sub_4FB840 calls produce the dumped row.
        for (index, panel) in state.panels.iter().enumerate() {
            assert_eq!(*panel, R598_4FB9C0_DUMP_PANEL_ROW, "panel {index}");
            assert_eq!(panel[6], 0x004F_B960);
            assert_eq!(panel[7], 0x004F_B8E0);
            assert_eq!(panel[8], 0);
            assert_eq!(panel[9], 0x004F_B880);
        }
    }

    #[test]
    fn r598_sub_4e9740_dump_constants_blend_and_boundaries() {
        // Literal immediates at the sub_53E220 call site, plus its four data
        // constants, all read from seven dumps.
        assert_eq!(R598_4E9740_A1_BITS, 0xFFEC_ECFF);
        assert_eq!(R598_4E9740_A2_BITS, 0xFF00_002C);
        assert_eq!(f32_bits(R598_4E9740_FLT_5A994D_BITS), -60.0);
        assert_eq!(f64::from_bits(R598_4E9740_DBL_5A9951_BITS), 0.9);
        assert_eq!(f32_bits(R598_4E9740_FLT_5A9959_BITS), 65536.0);
        assert_eq!(R598_4E9740_DWORD_5C37E8, 360);

        // Weight from the two dumped flt_5C3764 / flt_5C37A4 values.
        assert_eq!(
            r598_sub_53e220_weight(f32_bits(R598_4E9740_DUMP_A1_390_BITS)),
            44605
        );
        assert_eq!(
            r598_sub_53e220_weight(f32_bits(R598_4E9740_DUMP_A1_422_BITS)),
            53676
        );
        assert_eq!(
            r598_sub_4e9740(
                R598_4E9740_A1_BITS,
                R598_4E9740_A2_BITS,
                r598_sub_53e220_weight(f32_bits(R598_4E9740_DUMP_A1_390_BITS))
            ),
            0xFFA0_A0BB
        );
        assert_eq!(
            r598_sub_4e9740(
                R598_4E9740_A1_BITS,
                R598_4E9740_A2_BITS,
                r598_sub_53e220_weight(f32_bits(R598_4E9740_DUMP_A1_422_BITS))
            ),
            0xFFC1_C1D8
        );

        // Endpoints / midpoint are exact integer arithmetic.
        assert_eq!(
            r598_sub_4e9740(R598_4E9740_A1_BITS, R598_4E9740_A2_BITS, 0),
            R598_4E9740_A2_BITS
        );
        assert_eq!(
            r598_sub_4e9740(R598_4E9740_A1_BITS, R598_4E9740_A2_BITS, 0x10000),
            R598_4E9740_A1_BITS
        );
        assert_eq!(
            r598_sub_4e9740(R598_4E9740_A1_BITS, R598_4E9740_A2_BITS, 0x8000),
            0xFF76_7695
        );

        // Identity on all four dumped colours (whatever the weight is).
        for color in R598_4E9740_DUMP_COLORS {
            for weight in [0u32, 1, 0x8000, 0xFFFF, 0x10000] {
                assert_eq!(r598_sub_4e9740(color, color, weight), color);
            }
        }
        // The original live blend slots were never populated in these dumps.
        assert_eq!(R598_4E9740_DUMP_5C37EC, 0);
        assert_eq!(R598_4E9740_DUMP_675FF4_NONZERO, 0);
    }

    /// Round 645 w5: execute the seven dumps' own `0x004E9740` (233 B) and
    /// `0x0053E220` (111 B) code bytes on each dump's own mapped memory via
    /// Unicorn, with scratch inputs, and compare bit-for-bit with the Rust
    /// models above.  The code SHA-256/FNV64 are identical in all seven dumps.
    /// The live gates are shut in all seven dumps (`5C37EC=0`, `675FF4[]=0`),
    /// so the inputs are synthetic; the FNV-1a-64 hashes below are over the
    /// observed outputs of the dump's own code:
    ///   * exhaustive: four colour pairs x every weight 0..=65536
    ///     (4 * 65537 outputs) -> `0x072B154972714445`
    ///   * random: 4096 LCG colour pairs (seed 0x12345678, mul 1664525,
    ///     add 1013904223), weight `(i * 7919) % 65537` ->
    ///     `0x5FB1921A43911307`
    ///   * `sub_53E220`: f32 input grid -360.0..=720.0 step 0.5 plus 11 extra
    ///     values (incl. 390.0 / 422.0); float passed as an f32 stdcall
    ///     argument, composite return after the inner `sub_4E9740` call ->
    ///     `0x6D6C18CD1EFEB840`
    /// Every one of the seven dumps produced these three hashes with zero
    /// mismatches against `r598_sub_4e9740` / `r598_sub_53e220_weight`.
    #[test]
    fn r645_w5_4e9740_dump_code_oracle_all_weights() {
        assert_eq!(
            R598_4E9740_CODE_SHA256,
            "51a8b79de0835f6dd3354cf82dfd9a0dd2669d0b5f4f9e0d189e9cf313e78ce7"
        );
        assert_eq!(R598_4E9740_CODE_FNV64, 0x40F0_39B2_A999_39DB);
        assert_eq!(
            R598_53E220_CODE_SHA256,
            "9166e3443d9209f9eefc38c03edb935f6e1b5653f1e40b4ae5f62f97c37a326a"
        );
        assert_eq!(R598_53E220_CODE_FNV64, 0xB28E_6629_E5D9_C859);

        const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
        const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;
        let feed = |h: u64, value: u32| (h ^ u64::from(value)).wrapping_mul(FNV_PRIME);

        // Exhaustive weights for four colour pairs: the dumped call-site pair
        // plus the dumped colour constants and a mid/edge pair.
        let pairs: [(u32, u32); 4] = [
            (R598_4E9740_A1_BITS, R598_4E9740_A2_BITS),
            (0xFFC0_C0C0, 0xFF2F_2F7F),
            (0xFFFF_FFFF, 0xFFFF_E440),
            (0x1234_5678, 0x9ABC_DEF0),
        ];
        let mut h_exhaustive = FNV_OFFSET;
        for (a1, a2) in pairs {
            for weight in 0..=0x1_0000u32 {
                h_exhaustive = feed(h_exhaustive, r598_sub_4e9740(a1, a2, weight));
            }
        }
        assert_eq!(h_exhaustive, 0x072B_1549_7271_4445);

        // Deterministic full-width colour pairs.
        let mut x = 0x1234_5678u32;
        let mut h_random = FNV_OFFSET;
        for i in 0..4096usize {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let a1 = x;
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let a2 = x;
            let weight = ((i * 7919) % 65537) as u32;
            h_random = feed(h_random, r598_sub_4e9740(a1, a2, weight));
        }
        assert_eq!(h_random, 0x5FB1_921A_4391_1307);

        // The composite sub_53E220 entry: f32 stack argument -> Q16 weight.
        let mut h_float = FNV_OFFSET;
        let mut k = 0i32;
        loop {
            let v = -360.0f64 + 0.5 * f64::from(k);
            if v > 720.0001 {
                break;
            }
            let weight = r598_sub_53e220_weight(v as f32);
            h_float = feed(
                h_float,
                r598_sub_4e9740(R598_4E9740_A1_BITS, R598_4E9740_A2_BITS, weight),
            );
            k += 1;
        }
        for v in [
            390.0f64, 422.0, 60.0, 100.0, 300.0, 1.0, 0.0, 0.3, -60.0, 0.0001, 777.777,
        ] {
            let weight = r598_sub_53e220_weight(v as f32);
            h_float = feed(
                h_float,
                r598_sub_4e9740(R598_4E9740_A1_BITS, R598_4E9740_A2_BITS, weight),
            );
        }
        assert_eq!(h_float, 0x6D6C_18CD_1EFE_B840);

        // Spot values from the dump-code oracle.
        assert_eq!(
            r598_sub_4e9740(R598_4E9740_A1_BITS, R598_4E9740_A2_BITS, 0x1234),
            0xFF10_103B
        );
        assert_eq!(
            r598_sub_4e9740(R598_4E9740_A1_BITS, R598_4E9740_A2_BITS, 0xABCD),
            0xFF9E_9EB9
        );
        assert_eq!(
            r598_sub_4e9740(R598_4E9740_A1_BITS, R598_4E9740_A2_BITS, 0xFFFF),
            0xFFEB_EBFE
        );
    }

    #[test]
    fn r598_sub_520e40_branch_plan_uses_dump_limits_and_rounding_constants() {
        assert_eq!(f32_bits(R598_520E40_FLT_59ECF5_BITS), -2.0);
        assert_eq!(f64::from_bits(R598_520E40_DBL_59ECF9_BITS), 0.5);
        assert_eq!(
            R598_520E40_DUMP_LIMITS,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(R598_520E40_DUMP_898B24, [0; 7]);
        assert_eq!(R598_520E40_DUMP_898B2C, [0; 7]);
        assert_eq!(R598_520E40_DUMP_5C3998, 0);

        assert_eq!(
            r598_sub_520e40_plan(false, 1, 3740, 0, 100.0, 3840),
            R598Sub520e40Plan::Inactive
        );
        // Race dump limit 3840: exact boundary clamps to 3840-100-2 = 3738.
        assert_eq!(
            r598_sub_520e40_plan(true, 1, 3740, 0, 100.0, 3840),
            R598Sub520e40Plan::Call52f670 {
                edx: 3738,
                clamped: true
            }
        );
        // One below the boundary does not clamp and keeps a4.
        assert_eq!(
            r598_sub_520e40_plan(true, 1, 3739, 0, 100.0, 3840),
            R598Sub520e40Plan::Call52f670 {
                edx: 3739,
                clamped: false
            }
        );
        // Dialog dump limit 640.
        assert_eq!(
            r598_sub_520e40_plan(true, 1, 540, 0, 100.0, 640),
            R598Sub520e40Plan::Call52f670 {
                edx: 538,
                clamped: true
            }
        );
        // Mode 2 forwards a5 and ignores a4 (no clamp).
        assert_eq!(
            r598_sub_520e40_plan(true, 2, 3740, 99, 100.0, 3840),
            R598Sub520e40Plan::Call52f7b0 { edx: 99 }
        );
        // Default mode: rint((a4+a5-v9)*0.5).
        assert_eq!(
            r598_sub_520e40_plan(true, 4, 100, 200, 100.0, 3840),
            R598Sub520e40Plan::Call52f670 {
                edx: 100,
                clamped: false
            }
        );
        assert_eq!(
            r598_sub_520e40_plan(true, 4, 101, 200, 100.0, 3840),
            R598Sub520e40Plan::Call52f670 {
                edx: 100,
                clamped: false
            }
        );
    }

    #[test]
    fn r640_r6_4e52a0_and_520e40_dump_code_oracle_match_observed_state() {
        // 4E52A0: 2 null globals x 7 dumps = 14 early returns, no calls.
        assert_eq!(R640_R6_4E52A0_NULL_GLOBALS, [0x0082_4444, 0x0085_26B0]);
        assert_eq!(R640_R6_4E52A0_ORACLE_DUMPS, 7);
        for _ in &R640_R6_4E52A0_NULL_GLOBALS {
            let (ret, events) = r598_sub_4e52a0(false, None, None);
            assert_eq!(ret, 0);
            assert_eq!(events, vec![R598ListEvent::Return(0)]);
        }
        // 3 live queue objects x 7 dumps: Enter(lock) -> 4E5880 -> Leave(lock).
        assert_eq!(
            R640_R6_4E52A0_QUEUE_PROBES, R598_4E52A0_LIVE_GLOBALS,
            "oracle probed the same three dumped queue objects"
        );
        assert_eq!(R640_R6_4E52A0_QUEUE_EVENTS, ["enter", "leave", "return0"]);
        assert_eq!(
            R640_R6_4E52A0_PAIRFINAL_OBJECTS,
            [0x091F_B148, 0x091F_B108, 0x091F_B188]
        );
        for (q, words) in R598_4E52A0_PAIRFINAL_QUEUES.iter().enumerate() {
            let header = R598ListHeader::from_dump_dwords(words);
            assert_eq!(header.count, 0, "queue {q}");
            let (ret, events) = r598_sub_4e52a0(true, Some(header), None);
            assert_eq!(ret, 0);
            assert_eq!(
                events,
                vec![
                    R598ListEvent::EnterCriticalSection(header.lock_ptr),
                    R598ListEvent::LeaveCriticalSection(header.lock_ptr),
                    R598ListEvent::Return(0),
                ],
                "queue {q} oracle event order"
            );
        }

        // 520E40: both zero-byte globals are inactive probes in all 7 dumps.
        assert_eq!(R640_R6_520E40_PROBES, [0x0089_8B24, 0x0089_8B2C]);
        assert_eq!(R640_R6_520E40_ORACLE_DUMPS, 7);
        assert_eq!(R598_520E40_DUMP_898B24, [0; 7]);
        assert_eq!(R598_520E40_DUMP_898B2C, [0; 7]);
        for _ in 0..R640_R6_520E40_ORACLE_DUMPS {
            for &probe in &R640_R6_520E40_PROBES {
                // Oracle: EAX returns the same probe pointer, 5C09A0 is not
                // written, no callee executes.
                assert_ne!(probe, 0);
                assert_eq!(
                    r598_sub_520e40_plan(false, 1, 3740, 0, 100.0, 3840),
                    R598Sub520e40Plan::Inactive
                );
                assert_eq!(
                    r598_sub_520e40_plan(false, 2, 0, 99, 0.0, 640),
                    R598Sub520e40Plan::Inactive
                );
            }
        }
        // The oracle's pre-state 5C09A0 words are the dumped ones.
        assert_eq!(R598_520E40_DUMP_5C09A0[5], 0xFFFF_FFFF);
        assert_eq!(R598_520E40_DUMP_5C09A0[6], 0xFFFF_E440);
        assert_eq!(R598_520E40_DUMP_5C3998, 0);
    }

    #[test]
    fn r598_sub_547270_sun_matrix_matches_six_dumps() {
        let y_turns = f32_bits(R598_547270_DUMP_Y_TURNS_BITS);
        let x_turns = f32_bits(R598_547270_DUMP_X_TURNS_BITS);
        assert_eq!(y_turns.to_bits(), 0x3F45_1EB8);
        assert_eq!(x_turns.to_bits(), 0x3E19_999A);

        let matrix = r598_sub_546cb0_matrix(y_turns);
        assert_eq!(matrix[1], 0.0);
        assert_eq!(matrix[3], 0.0);
        assert_eq!(matrix[4], 1.0);
        assert_eq!(matrix[5], 0.0);
        assert_eq!(matrix[7], 0.0);
        assert_eq!(matrix[0].to_bits(), matrix[8].to_bits());
        assert_eq!(matrix[2], -matrix[6]);

        // sub_4C9C30 calls sub_547270(matrix, -flt_7C8AB0).
        let light = r598_sub_547270(matrix, -x_turns);
        let sun = [
            f32_bits(R598_547270_DUMP_SUN_BITS[0]),
            f32_bits(R598_547270_DUMP_SUN_BITS[1]),
            f32_bits(R598_547270_DUMP_SUN_BITS[2]),
        ];
        for i in 0..3 {
            let diff = (f64::from(light[6 + i]) - f64::from(sun[i])).abs();
            assert!(diff <= 5e-7, "sun[{i}] diff {diff:e}");
        }
        // x is bit-identical; y/z stay within 1/16 f32 ulps (x87 vs f64 trig).
        assert_eq!(light[6].to_bits(), R598_547270_DUMP_SUN_BITS[0]);
        assert!(light[7].to_bits().abs_diff(R598_547270_DUMP_SUN_BITS[1]) <= 1);
        assert!(light[8].to_bits().abs_diff(R598_547270_DUMP_SUN_BITS[2]) <= 16);
    }

    #[test]
    fn r598_sub_567900_dump_slot0_closes_only_the_fd_under_lock() {
        assert_eq!(R598_567900_TABLE_COUNT, 64);
        for (dump, words) in R598_567900_DUMP_SLOT0.iter().enumerate() {
            let row = R598FileSlotRow(*words);
            assert_eq!(row.active_byte(), 1, "dump {dump}");
            assert_eq!(row.lock_index(), 4, "dump {dump}");
            assert_eq!(row.map_handle(), 0xFFFF_FFFF, "dump {dump}");
            assert_eq!(row.map_view(), 0, "dump {dump}");
            assert_eq!(row.0[2], 5, "dump {dump}");
            assert_eq!(row.0[3], 0x4000, "dump {dump}");

            let mut rows = vec![R598FileSlotRow::default(); R598_567900_TABLE_COUNT as usize];
            rows[R598_567900_DUMP_ACTIVE_INDEX] = row;
            let mut lock_table = [0u32; 64];
            let lock = R598_567900_DUMP_LOCK4[dump];
            lock_table[4] = lock;

            // a1 >= 0 and out-of-range (~a1) are rejected without any callback.
            for rejected in [0i32, 1, 0x7FFF_FFFF, -2, -64] {
                let (ret, events) = r598_sub_567900(rejected, Some(&mut rows), 64, &lock_table);
                assert_eq!(ret, 0, "dump {dump} rejected {rejected}");
                assert!(events.is_empty(), "dump {dump} rejected {rejected}");
            }

            // a1 = -1 -> ~a1 = 0 -> the active slot.  The map handle is -1 so
            // only CloseHandle(fd) runs, after SetLastError(0), under lock 4.
            let (ret, events) = r598_sub_567900(-1, Some(&mut rows), 64, &lock_table);
            assert_eq!(ret, 1, "dump {dump}");
            assert_eq!(
                events,
                vec![
                    R598FileCloseEvent::EnterCriticalSection(lock),
                    R598FileCloseEvent::SetLastErrorZero,
                    R598FileCloseEvent::CloseHandle(row.fd()),
                    R598FileCloseEvent::LeaveCriticalSection(lock),
                    R598FileCloseEvent::ClearActive(0),
                    R598FileCloseEvent::Return(1),
                ],
                "dump {dump}"
            );
            assert_eq!(rows[0].active_byte(), 0, "dump {dump}");
            let (ret, events) = r598_sub_567900(-1, Some(&mut rows), 64, &lock_table);
            assert_eq!((ret, events.len()), (0, 0), "dump {dump} second close");
        }
        // A null table (dword_5C6244 == 0) returns 0 even for a valid index.
        let (ret, events) = r598_sub_567900(-1, None, 64, &[0; 64]);
        assert_eq!((ret, events.is_empty()), (0, true));
    }

    #[test]
    fn r598_sub_4e52a0_dumped_lists_are_null_or_empty_and_short_circuit() {
        // 824444 and 8526B0 are null pointers in all seven dumps.
        for _ in 0..7 {
            let (ret, events) = r598_sub_4e52a0(false, None, None);
            assert_eq!(ret, 0);
            assert_eq!(events, vec![R598ListEvent::Return(0)]);
        }

        // Three drained queues: count=0, head=tail=0, default comparator and a
        // non-null lock pointer.  The stored layout matches the dumped dwords.
        assert_eq!(R598_4E52A0_DEFAULT_CMP, 0x0053_BE20);
        for (q, words) in R598_4E52A0_PAIRFINAL_QUEUES.iter().enumerate() {
            let header = R598ListHeader::from_dump_dwords(words);
            assert_eq!(header.default_cmp, R598_4E52A0_DEFAULT_CMP, "queue {q}");
            assert_eq!(header.count, 0, "queue {q}");
            assert_eq!(header.head, 0, "queue {q}");
            assert_eq!(header.tail, 0, "queue {q}");
            assert_ne!(header.lock_ptr, 0, "queue {q}");
            assert_eq!(words[6], 1, "queue {q}"); // initialised
            assert_eq!(words[9], 1, "queue {q}"); // dirty/ever-touched
                                                  // sub_4E5880 returns 0 for a1[7]==0, so matched is None.
            let matched = if header.count == 0 {
                None
            } else {
                Some(0xDEAD_BEEF)
            };
            let (ret, events) = r598_sub_4e52a0(true, Some(header), matched);
            assert_eq!(ret, 0, "queue {q}");
            assert_eq!(
                events,
                vec![
                    R598ListEvent::EnterCriticalSection(header.lock_ptr),
                    R598ListEvent::LeaveCriticalSection(header.lock_ptr),
                    R598ListEvent::Return(0),
                ],
                "queue {q}"
            );
        }

        // The matched-removal path is modelled from the decompile but is not
        // exercised by any of the seven snapshots: all queues are empty.
        let header = R598ListHeader {
            default_cmp: R598_4E52A0_DEFAULT_CMP,
            count: 1,
            lock_ptr: 0x00B4_0DE0,
            head: 0x1111_0000,
            tail: 0x1111_0000,
        };
        let (ret, events) = r598_sub_4e52a0(true, Some(header), Some(0x1111_0000));
        assert_eq!(ret, 1);
        assert_eq!(
            events,
            vec![
                R598ListEvent::EnterCriticalSection(0x00B4_0DE0),
                R598ListEvent::Unlink { node: 0x1111_0000 },
                R598ListEvent::LeaveCriticalSection(0x00B4_0DE0),
                R598ListEvent::TailCall545b30 { node: 0x1111_0000 },
                R598ListEvent::Return(1),
            ]
        );
    }

    #[test]
    fn r598_sub_52fb30_text_scale_round_trip_matches_dumped_object_fields() {
        assert_eq!(R598_52FB30_DUMP_5C3998, 0);
        assert_eq!(f32_bits(R598_52FB30_DUMP_FLT_59F8E2_BITS), 65536.0);
        assert_eq!(f32_bits(R598_52FB30_DUMP_FLT_5AA248_BITS), 1.0 / 65536.0);

        for dump in 0..7 {
            let scale_bits = R598_52FB30_DUMP_898B28_BITS[dump];
            let style_bits = R598_52FB30_DUMP_STYLE_BITS[dump];
            // The object is null in dump 5 (dialog): skip its memory fields.
            if R598_52FB30_DUMP_OBJECT_PTRS[dump] != 0 {
                assert_eq!(
                    r598_sub_52fb30_style_bits(scale_bits),
                    style_bits,
                    "dump {dump}"
                );
            } else {
                assert_eq!(style_bits, 0, "dump {dump}");
            }
            let run = r598_sub_52fb30_run(scale_bits, R598_52FB30_DUMP_5C3998, 0x3F80_0000);
            assert_eq!(run.set_style_calls[0].edx_opcode, 2);
            assert_eq!(run.set_style_calls[1].edx_opcode, 3);
            assert_eq!(
                run.set_style_calls[0].ebx_scale,
                r598_sub_52fb30_fixed_scale(scale_bits)
            );
            assert_eq!(
                run.set_style_calls[1].ebx_scale,
                run.set_style_calls[0].ebx_scale
            );
            assert_eq!(run.saved_precision_5c3998, R598_52FB30_DUMP_5C3998);
            assert_eq!(run.precision_during_calls, 16);
            assert_eq!(run.precision_after_calls, R598_52FB30_DUMP_5C3998);
            assert_eq!(run.style_196_bits, style_bits, "dump {dump} +196");
            assert_eq!(run.style_200_bits, style_bits, "dump {dump} +200");
            assert!(run.measure_called);
            assert_eq!(run.finish_469130_calls, 1);
            assert_eq!(run.returned_measure_bits, 0x3F80_0000);
        }
        // 4.5 * 65536 = 294912 exactly; 2.7f32 * 65536 rounds to 176947 and
        // that fixed value times 1/65536 is the dumped 0x402CCCC0.
        assert_eq!(r598_sub_52fb30_fixed_scale(0x4090_0000), 294_912);
        assert_eq!(r598_sub_52fb30_fixed_scale(0x402C_CCCD), 176_947);
        assert_eq!(r598_sub_52fb30_style_bits(0x4090_0000), 0x4090_0000);
        assert_eq!(r598_sub_52fb30_style_bits(0x402C_CCCD), 0x402C_CCC0);
    }

    #[test]
    fn r598_sub_5799d0_parses_dumped_asf_token_stream_into_dumped_audio_state() {
        // Pairfinal 0x0634_EC02, 37 bytes: tokens 0xFD, 0x85@5560, 0x86@6E,
        // 0x87@555D, 0x91@64, 0x92@02, 0x88@00015430, 0x8A, 0x93, then 0xFF.
        let tokens = r598_parse_token_stream(&R598_5799D0_PAIRFINAL_STREAM);
        assert_eq!(tokens.len(), 9);
        assert_eq!(tokens[0].opcode, 0xFD);
        assert_eq!(tokens[0].len, 0);
        assert_eq!(tokens[1].opcode, 0x85);
        assert_eq!(tokens[1].len, 2);
        assert_eq!(tokens[1].value, Some(0x5560));
        assert_eq!(tokens[2].value, Some(0x6E));
        assert_eq!(tokens[3].value, Some(0x555D));
        assert_eq!(tokens[4].value, Some(0x64));
        assert_eq!(tokens[5].opcode, 0x92);
        assert_eq!(tokens[5].value, Some(2));
        assert_eq!(tokens[6].opcode, 0x88);
        assert_eq!(tokens[6].value, Some(0x15430));
        assert_eq!(tokens[6].payload_offset, Some(20));
        assert_eq!(tokens[7].opcode, 0x8A);
        assert_eq!(tokens[7].len, 4);
        assert_eq!(tokens[8].opcode, 0x93);
        let state = r598_audio_state_from_tokens(&tokens);
        assert_eq!(
            state,
            R598AudioTokenState {
                sample_rate: 22050,
                bits: 16,
                channels: 1,
                mode: 0,
                trailing: 2,
                dword12: 21856,
            }
        );
        assert_eq!(state.to_dump_dwords(), R598_5799D0_PAIRFINAL_ROW5);

        // Dialog 0x0687_1790, 23 bytes -> row 2: 44100 Hz / 16 bit / mono,
        // mode 0, trailing 0, length 0x255A = 9562.
        let tokens = r598_parse_token_stream(&R598_5799D0_DIALOG_STREAM);
        assert_eq!(tokens.len(), 5);
        assert_eq!(tokens[0].opcode, 0xFD);
        assert_eq!(tokens[1].value, Some(0x255A));
        assert_eq!(tokens[2].opcode, 0x84);
        assert_eq!(tokens[2].len, 3);
        assert_eq!(tokens[2].value, Some(0xAC44));
        let state = r598_audio_state_from_tokens(&tokens);
        assert_eq!(
            state,
            R598AudioTokenState {
                sample_rate: 44100,
                bits: 16,
                channels: 1,
                mode: 0,
                trailing: 0,
                dword12: 9562,
            }
        );
        assert_eq!(state.to_dump_dwords(), R598_5799D0_DIALOG_ROW2);
        assert_eq!(R598_5799D0_MATCH_COUNTS, [11, 13, 11, 11, 11, 4, 13]);

        // 0xFD and 0xFE return without reading a length byte; 0xFC is skipped;
        // 0xFF stops (EAX=0).  These pin the remaining parser branches.
        let mut cursor = 0;
        let mut bytes = [0xFC, 0xFC, 0x84, 0x01, 0x10].to_vec();
        assert_eq!(
            r598_sub_5799d0(&mut cursor, &bytes),
            Some(R598Token {
                opcode: 0x84,
                len: 1,
                value: Some(0x10),
                payload_offset: Some(4),
            })
        );
        assert_eq!(cursor, 5);
        bytes.extend_from_slice(&[0xFF]);
        assert_eq!(r598_sub_5799d0(&mut cursor, &bytes), None);
        assert_eq!(cursor, 6);
        cursor = 0;
        let mut special = [0xFD, 0x04].to_vec();
        assert_eq!(
            r598_sub_5799d0(&mut cursor, &special),
            Some(R598Token {
                opcode: 0xFD,
                len: 0,
                value: None,
                payload_offset: None,
            })
        );
        assert_eq!(cursor, 1);
        special[0] = 0xFE;
        cursor = 0;
        assert_eq!(r598_sub_5799d0(&mut cursor, &special).unwrap().opcode, 0xFE);
        assert_eq!(cursor, 1);

        // Extended length (0xFF length byte + big-endian u32), >4 -> no value.
        let extended = [0x88, 0xFF, 0, 0, 0, 5, 1, 2, 3, 4, 5];
        cursor = 0;
        let token = r598_sub_5799d0(&mut cursor, &extended).unwrap();
        assert_eq!(token.opcode, 0x88);
        assert_eq!(token.len, 5);
        assert_eq!(token.value, None);
        assert_eq!(cursor, 11);

        // sub_582910 sign extension for 1/2/3 byte forms.
        assert_eq!(r598_read_be_signed(&[0x7F]), 127);
        assert_eq!(r598_read_be_signed(&[0x80]), -128);
        assert_eq!(r598_read_be_signed(&[0x7F, 0xFF]), 0x7FFF);
        assert_eq!(r598_read_be_signed(&[0x80, 0x00]), -32768);
        assert_eq!(r598_read_be_signed(&[0x7F, 0xFF, 0xFF]), 0x7F_FFFF);
        assert_eq!(r598_read_be_signed(&[0x80, 0x00, 0x00]), -0x80_0000);
    }
}
