//! Round 595 batch F: dump-numeric alignment of eight high-caller wrappers.
//!
//! Evidence is the decompiler output plus the five captured process images
//! `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`
//! and the two state JSONs in `docs/data/`. No reference image, MAE or SSIM is
//! used. The Python driver next to the ledger re-reads every quoted number.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_41F4C0` | verified | `7C3CE4=0`, `5CEB90=0`, `7C3CF0=100`; channel 0 `+0x44` is already `0x4E` (78 == `(100*100)>>7`) |
//! | `sub_4A0540` | verified | string at `0x597A87` is exactly `5C 00` (one backslash) |
//! | `sub_52C700` | verified | outer `0x5371328` -> inner `0x536F964`, inner first dword `0x4D525453` ("STRM") |
//! | `sub_54B91C` | verified | `9EF372=0x01000020` (depth byte@`9EF374`=0), lock pointer `0xB40E40`, LockCount=-1, owner=0 |
//! | `sub_552550` | verified | 17-entry jump table, 224-byte font object fields at `0x89A33C`, dumped state bits |
//! | `sub_413F90` | verified | 8 seen slots all `0xFFFF`/0, `7C4CE4=0`, `5ACEB4=1`, selected speech banks 138/139 |
//! | `sub_52FA80` | verified | `898B28=4.5`, `59F8DE=65536`, scaled value 294912, caller-stored results 31.5/211.5 |
//! | `sub_47F320` | verified | 99 rows at `0x5B482C` plus null terminator, e.g. `tracks` -> label `0x5B471A`, target `0x7C4CE4` |

#![allow(dead_code)]

const fn r595_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

// ===========================================================================
// 1. sub_41F4C0 @ 0x0041F4C0 - audio volume percent + route
// ===========================================================================

pub const R595_AUDIO_7C3CE4: u32 = 0;
pub const R595_AUDIO_CHANNEL_INDEX_5CEB90: u32 = 0;
pub const R595_AUDIO_VOLUME_INPUT_7C3CF0: i32 = 100;
pub const R595_AUDIO_TABLE_9E6FC4: u32 = 0x009E_6FC4;
pub const R595_AUDIO_CHANNEL0_PAIRFINAL: u32 = 0x0536_E760;
/// `byte_9E6FC4[0]+0x44` in all five dumps: 78 == `(100*100)>>7`.
pub const R595_AUDIO_CHANNEL0_VOLUME: u8 = 0x4E;
pub const R595_AUDIO_CHANNEL0_VOLUME_FIELD: u32 = 0x44;

/// `(100 * a2) >> 7`, clamped to 127 (asm 0x41f4ca..0x41f4ed).
pub fn r595_41f4c0_percent(a2: i32) -> i32 {
    (a2.wrapping_mul(100) >> 7).min(127)
}

/// Destination selected by the three-way dispatch in `sub_41F4C0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R59541F4C0Route {
    /// `dword_7C3CE4 == 1`: pass raw `a2` to `sub_41F540` (Windows mixer).
    SystemMixerRaw(i32),
    /// `a1 == 0`: set channel `+0x44` and call `sub_549A10` / `sub_54ADF0`.
    Immediate { percent: i32 },
    /// `a1 != 0`: set channel `+0x44` and call `sub_54AE20(a1 / 10, percent)`.
    Fade { steps: i32, percent: i32 },
}

/// Control flow of `sub_41F4C0` up to the selected audio helper. The `a3`
/// register is dead in the retail body (0x41f4c0 never reads ECX).
pub fn r595_41f4c0_route(a1: i32, a2: i32, dword_7c3ce4: u32) -> R59541F4C0Route {
    if dword_7c3ce4 == 1 {
        return R59541F4C0Route::SystemMixerRaw(a2);
    }
    let percent = r595_41f4c0_percent(a2);
    if a1 != 0 {
        R59541F4C0Route::Fade {
            steps: a1 / 10,
            percent,
        }
    } else {
        R59541F4C0Route::Immediate { percent }
    }
}

// ===========================================================================
// 2. sub_4A0540 @ 0x004A0540 - ensure a trailing backslash
// ===========================================================================

pub const R595_TRAILING_BACKSLASH_ADDR: u32 = 0x0059_7A87;
/// Exact first bytes read from the captured image at 0x597A87.
pub const R595_TRAILING_BACKSLASH_BYTES: [u8; 2] = [0x5C, 0x00];

/// Mutating semantics of `sub_4A0540`: append one backslash when the buffer
/// is empty or its last byte is not already `0x5C`. Returns whether it wrote.
pub fn r595_4a0540_append_backslash(buf: &mut Vec<u8>) -> bool {
    let append = buf.is_empty() || buf.last().copied() != Some(b'\\');
    if append {
        buf.push(b'\\');
    }
    append
}

// ===========================================================================
// 3. sub_52C700 @ 0x0052C700 - validate and unpack a STRM stream handle
// ===========================================================================

/// `1297241171 == 0x4D525453`, bytes `53 54 52 4D` ("STRM").
pub const R595_STREAM_MAGIC: u32 = 0x4D52_5453;
pub const R595_STREAM_OUTER_PAIRFINAL: u32 = 0x0537_1328;
pub const R595_STREAM_INNER_PAIRFINAL: u32 = 0x0536_F964;
/// `*(i32*)(inner+8)` points to an audio descriptor inside the stream object.
pub const R595_STREAM_AUDIO_DESC_OFFSET: u32 = 0x170;
/// Within that descriptor, the ANSI path begins at +0x14.
pub const R595_STREAM_PATH_IN_DESC_OFFSET: u32 = 0x14;
pub const R595_STREAM_PATH_BYTES: &[u8] = b"Data\\Audio\\Music\\game10.asf";

/// Returned pair on success: `a1` is written through `*a3`, `*a1` through
/// `*a2`. The caller passes `a2`/`a3` as non-null stack locals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595StreamUnpack {
    /// Value written through `*a2` (`v4 == *a1`).
    pub inner: u32,
    /// Value written through `*a3` (`a1`, the outer handle).
    pub outer: u32,
}

/// `sub_52C700` with the dereferences made explicit by the caller-supplied
/// words. Returns `Err(1)` for the two rejection branches.
pub fn r595_52c700_unpack(
    a1: u32,
    inner_ptr: u32,
    inner_first_dword: u32,
) -> Result<R595StreamUnpack, i32> {
    if a1 == 0 || inner_first_dword != R595_STREAM_MAGIC {
        return Err(1);
    }
    Ok(R595StreamUnpack {
        inner: inner_ptr,
        outer: a1,
    })
}

// ===========================================================================
// 4. sub_54B91C @ 0x0054B91C - leave audio critical section, decrement depth
// ===========================================================================

pub const R595_AUDIO_LOCK_WORD_9EF372: u32 = 0x0100_0020;
pub const R595_AUDIO_LOCK_DEPTH_ADDR: u32 = 0x009E_F374;
pub const R595_AUDIO_LOCK_PTR_ADDR: u32 = 0x009E_F380;
pub const R595_AUDIO_LOCK_PTR_PAIRFINAL: u32 = 0x00B4_0E40;
/// Pairfinal RTL_CRITICAL_SECTION at `0xB40E40`: LockCount=-1, owner=0.
pub const R595_AUDIO_LOCK_COUNT_PAIRFINAL: i32 = -1;
pub const R595_AUDIO_LOCK_OWNER_PAIRFINAL: u32 = 0;
/// Exact 24 code bytes at 0x54B91C (`fe 0d 74 f3 9e 00` = dec byte [9ef374]).
pub const R595_54B91C_BYTES: [u8; 24] = [
    0x51, 0x52, 0xFE, 0x0D, 0x74, 0xF3, 0x9E, 0x00, 0x8B, 0x15, 0x80, 0xF3, 0x9E, 0x00, 0x52, 0xFF,
    0x15, 0xD0, 0xF5, 0x58, 0x00, 0x5A, 0x59, 0xC3,
];

/// `inc byte ptr [0x9EF374]` in `sub_54B904`.
pub fn r595_54b904_inc_depth(lock_word: u32) -> u32 {
    let depth = ((lock_word >> 16) & 0xFF) as u8;
    (lock_word & 0xFF00_FFFF) | ((depth.wrapping_add(1) as u32) << 16)
}

/// `dec byte ptr [0x9EF374]` in `sub_54B91C`. It is an 8-bit decrement: the
/// other three bytes of dword_9EF372 are not affected by a 0 -> 0xFF wrap.
pub fn r595_54b91c_dec_depth(lock_word: u32) -> u32 {
    let depth = ((lock_word >> 16) & 0xFF) as u8;
    (lock_word & 0xFF00_FFFF) | ((depth.wrapping_sub(1) as u32) << 16)
}

// ===========================================================================
// 5. sub_552550 @ 0x00552550 - FFN bitmap-font state setter
// ===========================================================================

/// `flt_5AA248` @ 0x005AA248: 2^-16, bits 0x37800000.
pub const R595_FONT_SCALE_BITS: u32 = 0x3780_0000;
pub const R595_FONT_OBJ_PTR: u32 = 0x0089_A33C;
pub const R595_FONT_OBJ_PAIRFINAL: u32 = 0x092D_5F20;

/// The 17 jump-table destinations at 0x552500 read from the snapshot.
pub const R595_552550_JUMP_TABLE: [u32; 17] = [
    0x0055_2565,
    0x0055_2590,
    0x0055_25B2,
    0x0055_25D0,
    0x0055_25EE,
    0x0055_2616,
    0x0055_2635,
    0x0055_2654,
    0x0055_2673,
    0x0055_268C,
    0x0055_26A5,
    0x0055_26BE,
    0x0055_26D7,
    0x0055_26E0,
    0x0055_26E9,
    0x0055_26F2,
    0x0055_26FB,
];

/// Mutable view of the dumped 224-byte FFN font object fields touched by
/// `sub_552550`. Offsets are named after the retail absolute offsets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R595FontState {
    pub dword_24_derived: i32,
    /// `+0xC0`: `float(selector 1 value) * 2^-16`.
    pub scale_192: f32,
    /// `+0xC4`: `float(selector 2 value) * 2^-16`.
    pub scale_196: f32,
    /// `+0xC8`: `float(selector 3 value) * 2^-16`; also divisor for case 4.
    pub scale_200: f32,
    /// Low byte of the dword at `+0xCC`; only bits 0,1,2 are modified.
    pub flags_204: u8,
    /// `+0xBC`: set to 1 when one of cases 8..11 changes its dword.
    pub dirty_188: bool,
    /// `+0x5C`, `+0x60`, `+0x64`, `+0x68` (cases 12..16).
    pub words_92_96_100_104: [u32; 4],
    /// `+0x6C`, `+0x70`, `+0x74`, `+0x78` (cases 8..11).
    pub words_108_112_116_120: [u32; 4],
}

/// State read from `*dword_89A33C` in pairfinal (object 0x92D5F20, +0..+0xDF).
pub const R595_FONT_DUMP_STATE: R595FontState = R595FontState {
    dword_24_derived: 33,
    scale_192: r595_f32(0x0000_0000), // 0.0
    scale_196: r595_f32(0x4090_0000), // 4.5
    scale_200: r595_f32(0x4090_0000), // 4.5
    flags_204: 0x02,
    dirty_188: false,
    words_92_96_100_104: [0xFFC0_C0C0; 4], // 0x5C..0x68
    words_108_112_116_120: [0xFFFF_FFFF, 0x00FF_FFFF, 0xFF00_0000, 0xFF00_0000],
};

impl R595FontState {
    fn s595_store_scaled(target: &mut f32, value: u32) {
        let scale = r595_f32(R595_FONT_SCALE_BITS);
        *target = (value as f64 * scale as f64) as f32;
    }

    /// Port of `sub_552550` (`a2 = selector`, `a3 = value`).
    ///
    /// Selector 0 resets the three floats through recursive calls 1,2,3:
    /// `+0xC0=0`, `+0xC4=1`, `+0xC8=1`, then returns `0x10000`.
    /// Selectors 1..3 store `f32((u32)value * 2^-16)`.
    /// Selector 4 stores `round_ties_even(value * 2^-16 / scale_200)` at +24
    /// (`fistp`, default MXCSR/x87 rounding). Selectors 5..7 change flags
    /// bits 1/2/4. Selectors 8..11 update four dwords and set dirty on change.
    /// Selectors 12..16 update four cached dwords. Unknown selectors and all
    /// non-zero cases return `value`.
    pub fn r595_552550_apply(&mut self, selector: i32, value: u32) -> u32 {
        match selector {
            0 => {
                Self::s595_store_scaled(&mut self.scale_192, 0);
                Self::s595_store_scaled(&mut self.scale_196, 0x1_0000);
                Self::s595_store_scaled(&mut self.scale_200, 0x1_0000);
                0x1_0000
            }
            1 => {
                Self::s595_store_scaled(&mut self.scale_192, value);
                value
            }
            2 => {
                Self::s595_store_scaled(&mut self.scale_196, value);
                value
            }
            3 => {
                Self::s595_store_scaled(&mut self.scale_200, value);
                value
            }
            4 => {
                let scale = r595_f32(R595_FONT_SCALE_BITS);
                let numeric = value as f64 * scale as f64 / self.scale_200 as f64;
                self.dword_24_derived = numeric.round_ties_even() as i32;
                value
            }
            5 => {
                if value == 1 {
                    self.flags_204 |= 1;
                } else {
                    self.flags_204 &= !1;
                }
                value
            }
            6 => {
                if value == 1 {
                    self.flags_204 |= 2;
                } else {
                    self.flags_204 &= !2;
                }
                value
            }
            7 => {
                if value == 1 {
                    self.flags_204 |= 4;
                } else {
                    self.flags_204 &= !4;
                }
                value
            }
            8..=11 => {
                let slot = (selector - 8) as usize;
                if self.words_108_112_116_120[slot] != value {
                    self.dirty_188 = true;
                    self.words_108_112_116_120[slot] = value;
                }
                value
            }
            12..=16 => {
                match selector {
                    12 => self.words_92_96_100_104 = [value; 4],
                    13 => self.words_92_96_100_104[0] = value,
                    14 => self.words_92_96_100_104[1] = value,
                    15 => self.words_92_96_100_104[2] = value,
                    16 => self.words_92_96_100_104[3] = value,
                    _ => unreachable!(),
                }
                value
            }
            _ => value,
        }
    }
}

// ===========================================================================
// 6. sub_413F90 @ 0x00413F90 - speech-message dedupe cache + bank selection
// ===========================================================================

pub const R595_SPEECH_LEVEL_7C4CE4: i32 = 0;
pub const R595_SPEECH_MODE_5ACEB4: u32 = 1;
pub const R595_SPEECH_SLOT_COUNT: usize = 8;
/// `word_5CCE00[4*i]` for the eight racers: every slot starts with sentinel.
pub const R595_SPEECH_SEEN_WORDS: [u16; 8] = [0xFFFF; 8];
/// `byte_5CCE02[4*i]` for the eight racers.
pub const R595_SPEECH_SEEN_KINDS: [u8; 8] = [0; 8];
pub const R595_SPEECH_LAST_CODE_ADDR: u32 = 0x005C_CE20;
pub const R595_SPEECH_LAST_KIND_ADDR: u32 = 0x005C_CE22;
pub const R595_SPEECH_LAST_CODE: u16 = 0;
pub const R595_SPEECH_LAST_KIND: u8 = 0;
pub const R595_RACER_SPEECH_INDEX_OFFSET: u32 = 0x6C8;
pub const R595_RACER_SPEECH_INDEX_VALUE: u32 = 0;

/// `sub_4132E0(1)`: `sub_41D590() != 0` iff 10 <= dword_7C4CE4 <= 18.
pub fn r595_4132e0_one(level_7c4ce4: i32) -> bool {
    (10..=18).contains(&level_7c4ce4)
}

/// Bank ids chosen at 0x414052..0x414083. The tuple is
/// `(bank_for_kinds_2_and_6, bank_for_kinds_3_4_5_7_8_9)`.
pub fn r595_413f90_banks(level_7c4ce4: i32, dword_5aceb4: u32) -> (u32, u32) {
    if dword_5aceb4 != 1 || r595_4132e0_one(level_7c4ce4) {
        (16, 15)
    } else {
        (138, 139)
    }
}

/// Top gate at 0x413fa0..0x413fba.
pub fn r595_413f90_passes(code: u16, mode: u32, level_7c4ce4: i32) -> bool {
    code != 0xFFFF && !(mode == 2 && level_7c4ce4 >= 10)
}

/// The two `sub_413550` phase arguments produced after bank selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595SpeechPlan {
    /// First `sub_413550(0, ..., bank)` argument, absent for default kinds.
    pub phase0_bank: Option<u32>,
    /// Last `sub_413550(1, ..., (u8)code)` argument.
    pub phase1_arg: u32,
}

pub fn r595_413f90_plan(
    kind: u8,
    code: u16,
    bank_for_2_6: u32,
    bank_for_3_4_5_7_8_9: u32,
) -> R595SpeechPlan {
    let phase0_bank = match kind {
        2 | 6 => Some(bank_for_2_6),
        3 | 4 | 5 | 7 | 8 | 9 => Some(bank_for_3_4_5_7_8_9),
        _ => None,
    };
    R595SpeechPlan {
        phase0_bank,
        phase1_arg: (code & 0xFF) as u32,
    }
}

/// Outcome of the cache preamble at 0x413fc0..0x414052.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R595SpeechStep {
    /// Top gate failed: retail returns the original `a2` pointer unchanged.
    ReturnedUnchanged,
    /// `a1==1`, matching car slot: retail writes 0xFFFF to the seen word.
    ClearedSeen,
    /// Cache update, if any, completed; dispatch follows with this plan.
    Dispatch(R595SpeechPlan),
}

/// Port of the cache/gate portion of `sub_413F90` for one speech message.
/// `racer_slot` is `*(u32*)(a3 + 0x6c8)` (zero for all eight captured racers).
pub fn r595_413f90_step(
    mode: u32,
    code: u16,
    kind: u8,
    level_7c4ce4: i32,
    has_racer: bool,
    racer_slot: u32,
    seen_words: &mut [u16; 8],
    seen_kinds: &mut [u8; 8],
    last_code: &mut u16,
    last_kind: &mut u8,
) -> R595SpeechStep {
    if !r595_413f90_passes(code, mode, level_7c4ce4) {
        return R595SpeechStep::ReturnedUnchanged;
    }
    if mode == 1 && has_racer {
        let slot = racer_slot as usize;
        if slot < 8 {
            if seen_words[slot] == code && seen_kinds[slot] == kind {
                seen_words[slot] = 0xFFFF;
                return R595SpeechStep::ClearedSeen;
            }
            seen_words[slot] = code;
            seen_kinds[slot] = kind;
        }
    } else if mode == 2 {
        *last_code = code;
        *last_kind = kind;
    }
    let (bank_2_6, bank_3_4_5_7_8_9) = r595_413f90_banks(level_7c4ce4, R595_SPEECH_MODE_5ACEB4);
    R595SpeechStep::Dispatch(r595_413f90_plan(kind, code, bank_2_6, bank_3_4_5_7_8_9))
}

// ===========================================================================
// 7. sub_52FA80 @ 0x0052FA80 - measure text width (temporary font state)
// ===========================================================================

pub const R595_MEASURE_STATE_5C3998: u32 = 0;
pub const R595_MEASURE_TEMP_5C3998: u32 = 16;
pub const R595_MEASURE_RAW_SCALE_BITS: u32 = 0x4090_0000; // 4.5f
pub const R595_MEASURE_UNIT_BITS: u32 = 0x4780_0000; // 65536.0f
pub const R595_MEASURE_SCALED_VALUE: u32 = 294_912; // 0x48000
pub const R595_MEASURE_WIDTH_31_5_BITS: u32 = 0x41FC_0000;
pub const R595_MEASURE_WIDTH_211_5_BITS: u32 = 0x4353_8000;
pub const R595_MEASURE_CALLER_STORED_WIDTH_A_ADDR: u32 = 0x0080_BAF4;
pub const R595_MEASURE_CALLER_STORED_WIDTH_B_ADDR: u32 = 0x0080_BAF8;

/// `fistp` after loading `raw` and `unit` as f32 in x87: nearest-even.
pub fn r595_52fa80_scaled_value(raw_scale: f32, unit: f32) -> u32 {
    (raw_scale as f64 * unit as f64).round_ties_even() as u32
}

/// The two `sub_552550` calls in `sub_52FA80` set font selectors 2 and 3 to
/// the rounded product. Returns the value passed to both calls.
pub fn r595_52fa80_prepare_scale(state: &mut R595FontState) -> u32 {
    let value = r595_52fa80_scaled_value(
        r595_f32(R595_MEASURE_RAW_SCALE_BITS),
        r595_f32(R595_MEASURE_UNIT_BITS),
    );
    state.r595_552550_apply(2, value);
    state.r595_552550_apply(3, value);
    value
}

/// Bounds returned by `sub_552840` (`width` is the value returned by
/// `sub_52FA80` through `[ebp-0x10]`). The accumulation starts at four zeros
/// and the extra right edge from `[result+24]` widens only max-x.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R595TextBox {
    pub min_x: f32,
    pub min_y: f32,
    pub width: f32,
    pub height: f32,
}

pub fn r595_552840_bbox(rects: &[[f32; 2]], extra_right: f32) -> R595TextBox {
    let mut min_x = 0.0f32;
    let mut min_y = 0.0f32;
    let mut max_x = 0.0f32;
    let mut max_y = 0.0f32;
    for rect in rects {
        let x = rect[0];
        let y = rect[1];
        if min_x >= x {
            min_x = x;
        }
        if min_y >= y {
            min_y = y;
        }
        if max_x <= x {
            max_x = x;
        }
        if max_y <= y {
            max_y = y;
        }
    }
    if max_x <= extra_right {
        max_x = extra_right;
    }
    R595TextBox {
        min_x,
        min_y,
        width: max_x - min_x,
        height: max_y - min_y,
    }
}

// ===========================================================================
// 8. sub_47F320 @ 0x0047F320 - lookup a menu-setting descriptor by key
// ===========================================================================

pub const R595_OPTION_TABLE_BASE: u32 = 0x005B_482C;
pub const R595_OPTION_ROW_BYTES: u32 = 20;
pub const R595_OPTION_COUNT: usize = 99;
pub const R595_OPTION_TERMINATOR_INDEX: usize = 99;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595Option {
    pub key: &'static str,
    /// Return value of `sub_47F320`: `*(u32*)(row+4)`.
    pub label: u32,
    /// Value written through `*a2`: `*(u32*)(row+16)`.
    pub target: u32,
}

pub const R595_OPTION_TABLE: [R595Option; 99] = [
    R595Option {
        key: "multUserGrid",
        label: 0x005C33D2,
        target: 0x008AF088,
    },
    R595Option {
        key: "multracetype",
        label: 0x005B3870,
        target: 0x0068C810,
    },
    R595Option {
        key: "tiers",
        label: 0x0068AB10,
        target: 0x0068AB08,
    },
    R595Option {
        key: "circuits",
        label: 0x005B46B2,
        target: 0x0068AB04,
    },
    R595Option {
        key: "crstand",
        label: 0x005B26DC,
        target: 0x007266BC,
    },
    R595Option {
        key: "crupgrd",
        label: 0x005B2964,
        target: 0x00682520,
    },
    R595Option {
        key: "tracks",
        label: 0x005B471A,
        target: 0x007C4CE4,
    },
    R595Option {
        key: "trackloc",
        label: 0x005B46F2,
        target: 0x007C4CE4,
    },
    R595Option {
        key: "weather",
        label: 0x005B4490,
        target: 0x007C4CFC,
    },
    R595Option {
        key: "laps",
        label: 0x005B44D6,
        target: 0x007C4CE8,
    },
    R595Option {
        key: "direction",
        label: 0x005B453E,
        target: 0x007C4CF0,
    },
    R595Option {
        key: "mirrored",
        label: 0x005B4490,
        target: 0x007C4CF4,
    },
    R595Option {
        key: "night",
        label: 0x005B4490,
        target: 0x007C4CF8,
    },
    R595Option {
        key: "owned",
        label: 0x00679390,
        target: 0x0068AB00,
    },
    R595Option {
        key: "abs",
        label: 0x005B44DE,
        target: 0x007266C0,
    },
    R595Option {
        key: "trans",
        label: 0x005B44AC,
        target: 0x007C4B48,
    },
    R595Option {
        key: "trans2",
        label: 0x005B44AC,
        target: 0x007C4B9C,
    },
    R595Option {
        key: "cars",
        label: 0x00689FC0,
        target: 0x007C4B40,
    },
    R595Option {
        key: "car2",
        label: 0x00689FC0,
        target: 0x007C4B94,
    },
    R595Option {
        key: "circShowRoom",
        label: 0x00689FC0,
        target: 0x0068BFD4,
    },
    R595Option {
        key: "carShowcase",
        label: 0x00689FC0,
        target: 0x0072B830,
    },
    R595Option {
        key: "carCompare1",
        label: 0x00689FC0,
        target: 0x0072B848,
    },
    R595Option {
        key: "carCompare2",
        label: 0x00689FC0,
        target: 0x0072B84C,
    },
    R595Option {
        key: "opcars",
        label: 0x0068A022,
        target: 0x007C4D04,
    },
    R595Option {
        key: "convertible",
        label: 0x005B4484,
        target: 0x007C4B4C,
    },
    R595Option {
        key: "convertible2",
        label: 0x005B4484,
        target: 0x007C4BA0,
    },
    R595Option {
        key: "racetype",
        label: 0x005B44F0,
        target: 0x007C4BF4,
    },
    R595Option {
        key: "gamelevel",
        label: 0x005B44C6,
        target: 0x007C4C9C,
    },
    R595Option {
        key: "HPmode",
        label: 0x005B44CE,
        target: 0x007C4CA4,
    },
    R595Option {
        key: "level",
        label: 0x005B4560,
        target: 0x007266C4,
    },
    R595Option {
        key: "DownloadWebSite",
        label: 0x005B47D2,
        target: 0x007266C0,
    },
    R595Option {
        key: "statsmode",
        label: 0x005B44B2,
        target: 0x0072B834,
    },
    R595Option {
        key: "downforce",
        label: 0x005B4560,
        target: 0x007266C4,
    },
    R595Option {
        key: "sensitivity",
        label: 0x005B4560,
        target: 0x007266C4,
    },
    R595Option {
        key: "brakebias",
        label: 0x005B4560,
        target: 0x007266C4,
    },
    R595Option {
        key: "bgearratios",
        label: 0x005B4560,
        target: 0x007266C4,
    },
    R595Option {
        key: "ai",
        label: 0x005B45B2,
        target: 0x007C4D10,
    },
    R595Option {
        key: "braking",
        label: 0x005B4490,
        target: 0x007C4CB4,
    },
    R595Option {
        key: "collision",
        label: 0x005B4496,
        target: 0x007C4CB8,
    },
    R595Option {
        key: "traction",
        label: 0x005B4490,
        target: 0x007C4CBC,
    },
    R595Option {
        key: "damageassist",
        label: 0x005B4820,
        target: 0x007C4CC0,
    },
    R595Option {
        key: "copassist",
        label: 0x005B4490,
        target: 0x007C4CC4,
    },
    R595Option {
        key: "traffic",
        label: 0x005B4490,
        target: 0x007C4D0C,
    },
    R595Option {
        key: "oppnumber",
        label: 0x005B458E,
        target: 0x007C4D00,
    },
    R595Option {
        key: "classLimiter",
        label: 0x005B47C6,
        target: 0x007C4D38,
    },
    R595Option {
        key: "winsize",
        label: 0x007274F8,
        target: 0x007C3D20,
    },
    R595Option {
        key: "tripplebuffer",
        label: 0x005B4490,
        target: 0x007C3D54,
    },
    R595Option {
        key: "carchrome",
        label: 0x005B4490,
        target: 0x007C3D38,
    },
    R595Option {
        key: "carlight",
        label: 0x005B4490,
        target: 0x007C3D34,
    },
    R595Option {
        key: "cardetail",
        label: 0x005B451C,
        target: 0x007C3D2C,
    },
    R595Option {
        key: "sfxlevel",
        label: 0x005B4524,
        target: 0x007C3D44,
    },
    R595Option {
        key: "hrzlevel",
        label: 0x005B452C,
        target: 0x007C3D40,
    },
    R595Option {
        key: "viewlevel",
        label: 0x005B4534,
        target: 0x007C3D3C,
    },
    R595Option {
        key: "zbuffer",
        label: 0x005B4490,
        target: 0x007C3D48,
    },
    R595Option {
        key: "viewangle",
        label: 0x005B44BA,
        target: 0x007C3D50,
    },
    R595Option {
        key: "projtex",
        label: 0x005B44C0,
        target: 0x007C3D4C,
    },
    R595Option {
        key: "tbuffer",
        label: 0x005B4490,
        target: 0x007C3D54,
    },
    R595Option {
        key: "perspect",
        label: 0x005B4490,
        target: 0x007C3D58,
    },
    R595Option {
        key: "widescreen",
        label: 0x005B4490,
        target: 0x007C3D5C,
    },
    R595Option {
        key: "foglist",
        label: 0x005B447C,
        target: 0x007C3D30,
    },
    R595Option {
        key: "lensflare",
        label: 0x005B4490,
        target: 0x007C3D64,
    },
    R595Option {
        key: "hudPlayerList",
        label: 0x005B45BA,
        target: 0x00728B10,
    },
    R595Option {
        key: "hudOnOffList",
        label: 0x005B4490,
        target: 0x00728B18,
    },
    R595Option {
        key: "presetList",
        label: 0x005B45EE,
        target: 0x00728B14,
    },
    R595Option {
        key: "speedoList",
        label: 0x005B45CA,
        target: 0x00728B1C,
    },
    R595Option {
        key: "tachList",
        label: 0x005B45D8,
        target: 0x00728B20,
    },
    R595Option {
        key: "mapList",
        label: 0x005B45E2,
        target: 0x00728B28,
    },
    R595Option {
        key: "feMapList",
        label: 0x005B4490,
        target: 0x00728B28,
    },
    R595Option {
        key: "splitTimeList",
        label: 0x005B45F4,
        target: 0x00728B34,
    },
    R595Option {
        key: "hudDamageList",
        label: 0x005B45C0,
        target: 0x00728B38,
    },
    R595Option {
        key: "opponentList",
        label: 0x005B4490,
        target: 0x00728B2C,
    },
    R595Option {
        key: "copRadarList",
        label: 0x005B4490,
        target: 0x00728B30,
    },
    R595Option {
        key: "rearViewList",
        label: 0x005B4490,
        target: 0x00728B24,
    },
    R595Option {
        key: "enginesound",
        label: 0x005B4626,
        target: 0x007C3CE0,
    },
    R595Option {
        key: "tunenames",
        label: 0x005B462C,
        target: 0x007C3CE8,
    },
    R595Option {
        key: "tunenamesCD",
        label: 0x005B4656,
        target: 0x007C3CEC,
    },
    R595Option {
        key: "audiotest",
        label: 0x005B469E,
        target: 0x00689DEC,
    },
    R595Option {
        key: "musictype",
        label: 0x005B4650,
        target: 0x007C3CE4,
    },
    R595Option {
        key: "menutunes",
        label: 0x005B468C,
        target: 0x007C3CF4,
    },
    R595Option {
        key: "menutunesCD",
        label: 0x005B4656,
        target: 0x007C3CF8,
    },
    R595Option {
        key: "audiomode",
        label: 0x005B46AA,
        target: 0x007C3D0C,
    },
    R595Option {
        key: "loads",
        label: 0x005B4806,
        target: 0x007273A4,
    },
    R595Option {
        key: "camera1",
        label: 0x005B4570,
        target: 0x007C3C98,
    },
    R595Option {
        key: "camera2",
        label: 0x005B4570,
        target: 0x007C3C9C,
    },
    R595Option {
        key: "camera3",
        label: 0x005B4570,
        target: 0x007C3CA0,
    },
    R595Option {
        key: "camera4",
        label: 0x005B4570,
        target: 0x007C3CA4,
    },
    R595Option {
        key: "rectrk",
        label: 0x005B471A,
        target: 0x0072B40C,
    },
    R595Option {
        key: "reclap",
        label: 0x005B44D6,
        target: 0x0072B410,
    },
    R595Option {
        key: "posttitle",
        label: 0x005B8254,
        target: 0x0072AF24,
    },
    R595Option {
        key: "compare",
        label: 0x005B47E2,
        target: 0x0072B818,
    },
    R595Option {
        key: "compcat",
        label: 0x005B47D8,
        target: 0x0072B820,
    },
    R595Option {
        key: "audfeedtime",
        label: 0x005B47F0,
        target: 0x007C3D10,
    },
    R595Option {
        key: "audfeedpos",
        label: 0x005B47F0,
        target: 0x007C3D14,
    },
    R595Option {
        key: "audfeedspeed",
        label: 0x005B47F0,
        target: 0x007C3D18,
    },
    R595Option {
        key: "dzjoylist",
        label: 0x0068C450,
        target: 0x0072672C,
    },
    R595Option {
        key: "glamInt",
        label: 0x005B4810,
        target: 0x0072B830,
    },
    R595Option {
        key: "PPPages",
        label: 0x005BE940,
        target: 0x00000000,
    },
    R595Option {
        key: "creditmode",
        label: 0x005B481A,
        target: 0x007C3CC4,
    },
    R595Option {
        key: "collisions",
        label: 0x005B449C,
        target: 0x008527C4,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595OptionLookup {
    /// Value returned in EAX (the row's label/descriptor pointer).
    pub label: u32,
    /// Value written through `*a2` (pointer to the setting word).
    pub target: u32,
}

/// Port of `sub_47F320`. `a1` is only a non-zero enable gate; `a3` is the
/// NUL-terminated key compared with `strcmp_`.
pub fn r595_47f320_lookup(a1: bool, key: &str) -> Option<R595OptionLookup> {
    if !a1 {
        return None;
    }
    R595_OPTION_TABLE
        .iter()
        .find(|row| row.key == key)
        .map(|row| R595OptionLookup {
            label: row.label,
            target: row.target,
        })
}

// ===========================================================================
// Tests: every expected number is a dump observation (see verify script).
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r595_41f4c0_dump_volume_route_and_stored_channel_percent() {
        assert_eq!(R595_AUDIO_7C3CE4, 0);
        assert_eq!(R595_AUDIO_CHANNEL_INDEX_5CEB90, 0);
        assert_eq!(R595_AUDIO_VOLUME_INPUT_7C3CF0, 100);
        // pairfinal: 0x9E6FC4[0] -> 0x536E760; *(u8*)(0x536E760+0x44)==0x4E.
        assert_eq!(R595_AUDIO_CHANNEL0_PAIRFINAL, 0x0536_E760);
        assert_eq!(R595_AUDIO_CHANNEL0_VOLUME, 78);
        assert_eq!(
            r595_41f4c0_percent(R595_AUDIO_VOLUME_INPUT_7C3CF0),
            R595_AUDIO_CHANNEL0_VOLUME as i32
        );
        assert_eq!(r595_41f4c0_percent(0), 0);
        assert_eq!(r595_41f4c0_percent(127), 99);
        assert_eq!(r595_41f4c0_percent(128), 100);
        assert_eq!(r595_41f4c0_percent(200), 127);
        assert_eq!(r595_41f4c0_percent(1000), 127);
        // Dumped gate picks the playback helper path, not the Windows mixer.
        assert_eq!(
            r595_41f4c0_route(10, 100, R595_AUDIO_7C3CE4),
            R59541F4C0Route::Fade {
                steps: 1,
                percent: 78
            }
        );
        assert_eq!(
            r595_41f4c0_route(100, 100, R595_AUDIO_7C3CE4),
            R59541F4C0Route::Fade {
                steps: 10,
                percent: 78
            }
        );
        assert_eq!(
            r595_41f4c0_route(0, 100, R595_AUDIO_7C3CE4),
            R59541F4C0Route::Immediate { percent: 78 }
        );
        assert_eq!(
            r595_41f4c0_route(10, 100, 1),
            R59541F4C0Route::SystemMixerRaw(100)
        );
    }

    #[test]
    fn r595_4a0540_dump_backslash_constant_and_append() {
        assert_eq!(R595_TRAILING_BACKSLASH_ADDR, 0x0059_7A87);
        assert_eq!(R595_TRAILING_BACKSLASH_BYTES, [0x5C, 0x00]);
        assert_eq!(
            R595_TRAILING_BACKSLASH_BYTES.map(|b| b as char),
            ['\\', '\0']
        );

        let mut empty = Vec::new();
        assert!(r595_4a0540_append_backslash(&mut empty));
        assert_eq!(empty, b"\\");

        let mut no_slash = b"Data\\Cars\\GTI".to_vec();
        assert!(r595_4a0540_append_backslash(&mut no_slash));
        assert_eq!(no_slash, b"Data\\Cars\\GTI\\");

        let mut already = b"Data\\Cars\\GTI\\".to_vec();
        assert!(!r595_4a0540_append_backslash(&mut already));
        assert_eq!(already, b"Data\\Cars\\GTI\\");
    }

    #[test]
    fn r595_52c700_dump_strm_handle_chain() {
        assert_eq!(R595_STREAM_MAGIC, 1_297_241_171);
        assert_eq!(R595_STREAM_MAGIC.to_le_bytes(), *b"STRM");
        assert_eq!(R595_STREAM_OUTER_PAIRFINAL, 0x0537_1328);
        assert_eq!(R595_STREAM_INNER_PAIRFINAL, 0x0536_F964);
        assert_eq!(
            r595_52c700_unpack(
                R595_STREAM_OUTER_PAIRFINAL,
                R595_STREAM_INNER_PAIRFINAL,
                R595_STREAM_MAGIC
            ),
            Ok(R595StreamUnpack {
                inner: R595_STREAM_INNER_PAIRFINAL,
                outer: R595_STREAM_OUTER_PAIRFINAL
            })
        );
        let desc = R595_STREAM_INNER_PAIRFINAL + R595_STREAM_AUDIO_DESC_OFFSET;
        assert_eq!(desc, 0x0536_FAD4);
        assert_eq!(desc + R595_STREAM_PATH_IN_DESC_OFFSET, 0x0536_FAE8);
        assert_eq!(R595_STREAM_PATH_BYTES, b"Data\\Audio\\Music\\game10.asf");
        assert_eq!(r595_52c700_unpack(0, 0, R595_STREAM_MAGIC), Err(1));
        assert_eq!(
            r595_52c700_unpack(R595_STREAM_OUTER_PAIRFINAL, 0, 0),
            Err(1)
        );
    }

    #[test]
    fn r595_54b91c_dump_lock_byte_and_unlocked_critical_section() {
        assert_eq!(R595_AUDIO_LOCK_WORD_9EF372, 0x0100_0020);
        assert_eq!((R595_AUDIO_LOCK_WORD_9EF372 >> 16) as u8, 0);
        assert_eq!(R595_AUDIO_LOCK_PTR_PAIRFINAL, 0x00B4_0E40);
        assert_eq!(R595_AUDIO_LOCK_COUNT_PAIRFINAL, -1);
        assert_eq!(R595_AUDIO_LOCK_OWNER_PAIRFINAL, 0);
        assert_eq!(
            &R595_54B91C_BYTES[2..8],
            &[0xFE, 0x0D, 0x74, 0xF3, 0x9E, 0x00]
        );
        assert_eq!(
            r595_54b91c_dec_depth(R595_AUDIO_LOCK_WORD_9EF372),
            0x01FF_0020
        );
        assert_eq!(
            r595_54b904_inc_depth(r595_54b91c_dec_depth(R595_AUDIO_LOCK_WORD_9EF372)),
            R595_AUDIO_LOCK_WORD_9EF372
        );
        assert_eq!(r595_54b91c_dec_depth(0x0000_0000), 0x00FF_0000);
        assert_eq!(r595_54b91c_dec_depth(0x0002_0000), 0x0001_0000);
    }

    #[test]
    fn r595_552550_dump_jump_table_and_font_object_state() {
        assert_eq!(r595_f32(R595_FONT_SCALE_BITS), 1.0 / 65536.0);
        assert_eq!(R595_FONT_OBJ_PAIRFINAL, 0x092D_5F20);
        assert_eq!(R595_552550_JUMP_TABLE[0], 0x0055_2565);
        assert_eq!(R595_552550_JUMP_TABLE[4], 0x0055_25EE);
        assert_eq!(R595_552550_JUMP_TABLE[16], 0x0055_26FB);
        let init = R595_FONT_DUMP_STATE;
        assert_eq!(init.dword_24_derived, 33);
        assert_eq!(init.scale_192.to_bits(), 0x0000_0000);
        // +0x10=23 and +0x14=10 in the object, so their sum +0x18 is 33.
        assert_eq!(23 + 10, init.dword_24_derived);
        assert_eq!(init.scale_196.to_bits(), 0x4090_0000);
        assert_eq!(init.scale_200.to_bits(), 0x4090_0000);
        assert_eq!(init.flags_204, 0x02);
        assert!(!init.dirty_188);
        assert_eq!(init.words_92_96_100_104, [0xFFC0_C0C0; 4]);
        assert_eq!(
            init.words_108_112_116_120,
            [0xFFFF_FFFF, 0x00FF_FFFF, 0xFF00_0000, 0xFF00_0000]
        );

        let mut s = init;
        assert_eq!(s.r595_552550_apply(1, 0x1_0000), 0x1_0000);
        assert_eq!(s.scale_192.to_bits(), 0x3F80_0000);
        assert_eq!(s.r595_552550_apply(2, 294_912), 294_912);
        assert_eq!(s.scale_196.to_bits(), 0x4090_0000);
        assert_eq!(s.r595_552550_apply(3, 294_912), 294_912);
        assert_eq!(s.scale_200.to_bits(), 0x4090_0000);

        // Case 0 recursively resets +0xC0=0, +0xC4=1, +0xC8=1.
        assert_eq!(s.r595_552550_apply(0, 0xDEAD_BEEF), 0x1_0000);
        assert_eq!(s.scale_192.to_bits(), 0);
        assert_eq!(s.scale_196.to_bits(), 0x3F80_0000);
        assert_eq!(s.scale_200.to_bits(), 0x3F80_0000);

        // fistp rounds ties to even (set +0xC8=2.0, numerator 3.0 -> 1.5 -> 2).
        let _ = s.r595_552550_apply(3, 0x2_0000);
        let _ = s.r595_552550_apply(4, 0x3_0000);
        assert_eq!(s.dword_24_derived, 2);
        let _ = s.r595_552550_apply(4, 0x1_0000);
        assert_eq!(s.dword_24_derived, 0);

        // Flags bits 1/2/4, and only bits 0..2 are affected.
        let mut flags = init;
        let _ = flags.r595_552550_apply(5, 1);
        let _ = flags.r595_552550_apply(6, 0);
        let _ = flags.r595_552550_apply(7, 1);
        assert_eq!(flags.flags_204, 0x05);
        let _ = flags.r595_552550_apply(5, 0);
        let _ = flags.r595_552550_apply(7, 0);
        assert_eq!(flags.flags_204, 0x00);

        // Cases 8..11 set dirty only on an actual change.
        let mut changed = init;
        assert_eq!(changed.r595_552550_apply(8, 0xFFFF_FFFF), 0xFFFF_FFFF);
        assert!(!changed.dirty_188);
        assert_eq!(changed.r595_552550_apply(8, 0x1234_5678), 0x1234_5678);
        assert!(changed.dirty_188);
        assert_eq!(changed.words_108_112_116_120[0], 0x1234_5678);
        let _ = changed.r595_552550_apply(11, 0x89AB_CDEF);
        assert_eq!(changed.words_108_112_116_120[3], 0x89AB_CDEF);

        // Cases 12..16 write the four dwords, case 12 all four.
        let mut words = init;
        let _ = words.r595_552550_apply(12, 0xA1B2_C3D4);
        assert_eq!(words.words_92_96_100_104, [0xA1B2_C3D4; 4]);
        let _ = words.r595_552550_apply(16, 0x0102_0304);
        assert_eq!(
            words.words_92_96_100_104,
            [0xA1B2_C3D4, 0xA1B2_C3D4, 0xA1B2_C3D4, 0x0102_0304]
        );
        assert_eq!(words.r595_552550_apply(99, 0xDEAD_BEEF), 0xDEAD_BEEF);
    }

    #[test]
    fn r595_413f90_dump_speech_cache_and_selected_banks() {
        assert_eq!(R595_SPEECH_LEVEL_7C4CE4, 0);
        assert_eq!(R595_SPEECH_MODE_5ACEB4, 1);
        assert_eq!(R595_SPEECH_SLOT_COUNT, 8);
        assert_eq!(R595_SPEECH_SEEN_WORDS, [0xFFFF; 8]);
        assert_eq!(R595_SPEECH_SEEN_KINDS, [0; 8]);
        assert_eq!(R595_SPEECH_LAST_CODE, 0);
        assert_eq!(R595_SPEECH_LAST_KIND, 0);
        assert_eq!(R595_RACER_SPEECH_INDEX_VALUE, 0);
        assert_eq!(
            r595_413f90_banks(R595_SPEECH_LEVEL_7C4CE4, R595_SPEECH_MODE_5ACEB4),
            (138, 139)
        );
        assert!(!r595_4132e0_one(0));
        assert!(r595_4132e0_one(10));
        assert!(r595_4132e0_one(18));
        assert!(!r595_4132e0_one(19));
        assert_eq!(r595_413f90_banks(10, 1), (16, 15));
        assert!(!r595_413f90_passes(0xFFFF, 1, 0));
        assert!(r595_413f90_passes(0x1234, 1, 0));
        assert!(r595_413f90_passes(0x1234, 2, 9));
        assert!(!r595_413f90_passes(0x1234, 2, 10));

        let (bank0, bank1) = r595_413f90_banks(0, 1);
        assert_eq!(
            r595_413f90_plan(2, 0x1234, bank0, bank1),
            R595SpeechPlan {
                phase0_bank: Some(138),
                phase1_arg: 0x34
            }
        );
        assert_eq!(
            r595_413f90_plan(7, 0xABCD, bank0, bank1),
            R595SpeechPlan {
                phase0_bank: Some(139),
                phase1_arg: 0xCD
            }
        );
        assert_eq!(
            r595_413f90_plan(1, 0xABCD, bank0, bank1),
            R595SpeechPlan {
                phase0_bank: None,
                phase1_arg: 0xCD
            }
        );

        let mut words = R595_SPEECH_SEEN_WORDS;
        let mut kinds = R595_SPEECH_SEEN_KINDS;
        let mut last_code = R595_SPEECH_LAST_CODE;
        let mut last_kind = R595_SPEECH_LAST_KIND;
        assert_eq!(
            r595_413f90_step(
                1,
                0xFFFF,
                3,
                0,
                true,
                0,
                &mut words,
                &mut kinds,
                &mut last_code,
                &mut last_kind
            ),
            R595SpeechStep::ReturnedUnchanged
        );
        // All racers have slot 0 in the dumps; a first message fills it.
        let step = r595_413f90_step(
            1,
            0x7B,
            3,
            0,
            true,
            R595_RACER_SPEECH_INDEX_VALUE,
            &mut words,
            &mut kinds,
            &mut last_code,
            &mut last_kind,
        );
        assert_eq!(
            step,
            R595SpeechStep::Dispatch(R595SpeechPlan {
                phase0_bank: Some(139),
                phase1_arg: 0x7B
            })
        );
        assert_eq!((words[0], kinds[0]), (0x7B, 3));
        // A repeated message clears the seen word to 0xFFFF before returning.
        assert_eq!(
            r595_413f90_step(
                1,
                0x7B,
                3,
                0,
                true,
                0,
                &mut words,
                &mut kinds,
                &mut last_code,
                &mut last_kind
            ),
            R595SpeechStep::ClearedSeen
        );
        assert_eq!((words[0], kinds[0]), (0xFFFF, 3));

        // Mode 2 stores the last code/kind and dispatches; level >= 10 skips.
        let mut w2 = R595_SPEECH_SEEN_WORDS;
        let mut k2 = R595_SPEECH_SEEN_KINDS;
        let mut c2 = R595_SPEECH_LAST_CODE;
        let mut t2 = R595_SPEECH_LAST_KIND;
        let step2 = r595_413f90_step(
            2, 0x1234, 2, 0, false, 0, &mut w2, &mut k2, &mut c2, &mut t2,
        );
        assert_eq!((c2, t2), (0x1234, 2));
        assert_eq!(
            step2,
            R595SpeechStep::Dispatch(R595SpeechPlan {
                phase0_bank: Some(138),
                phase1_arg: 0x34
            })
        );
        assert_eq!(
            r595_413f90_step(2, 0x1234, 2, 10, false, 0, &mut w2, &mut k2, &mut c2, &mut t2),
            R595SpeechStep::ReturnedUnchanged
        );
    }

    #[test]
    fn r595_52fa80_dump_scale_restored_state_and_observed_widths() {
        assert_eq!(R595_MEASURE_STATE_5C3998, 0);
        assert_eq!(R595_MEASURE_TEMP_5C3998, 16);
        assert_eq!(r595_f32(R595_MEASURE_RAW_SCALE_BITS), 4.5);
        assert_eq!(r595_f32(R595_MEASURE_UNIT_BITS), 65536.0);
        assert_eq!(
            r595_52fa80_scaled_value(
                r595_f32(R595_MEASURE_RAW_SCALE_BITS),
                r595_f32(R595_MEASURE_UNIT_BITS)
            ),
            R595_MEASURE_SCALED_VALUE
        );
        assert_eq!(R595_MEASURE_SCALED_VALUE, 0x48000);
        // Callers sub_4D24C0 stores these two sub_52FA80 returns at globals.
        assert_eq!(r595_f32(R595_MEASURE_WIDTH_31_5_BITS), 31.5);
        assert_eq!(r595_f32(R595_MEASURE_WIDTH_211_5_BITS), 211.5);
        assert_eq!(31.5, 7.0 * 4.5);
        assert_eq!(211.5, 47.0 * 4.5);
        assert_eq!(R595_MEASURE_CALLER_STORED_WIDTH_A_ADDR, 0x0080_BAF4);
        assert_eq!(R595_MEASURE_CALLER_STORED_WIDTH_B_ADDR, 0x0080_BAF8);

        let mut state = R595_FONT_DUMP_STATE;
        assert_eq!(r595_52fa80_prepare_scale(&mut state), 294_912);
        assert_eq!(state.scale_196.to_bits(), 0x4090_0000);
        assert_eq!(state.scale_200.to_bits(), 0x4090_0000);
        assert_eq!(state.flags_204, R595_FONT_DUMP_STATE.flags_204);

        // sub_552840 starts from zero and returns width = max_x-min_x.
        let bbox = r595_552840_bbox(&[[0.0, 0.0], [31.5, 12.0]], 0.0);
        assert_eq!(bbox.width.to_bits(), R595_MEASURE_WIDTH_31_5_BITS);
        assert_eq!(bbox.height, 12.0);
        let bbox = r595_552840_bbox(&[[2.0, 3.0], [211.5, 9.0]], 0.0);
        assert_eq!(bbox.width.to_bits(), R595_MEASURE_WIDTH_211_5_BITS);
        assert_eq!(bbox.min_x, 0.0);
        assert_eq!(bbox.min_y, 0.0);
        let bbox = r595_552840_bbox(&[[2.0, 3.0]], 8.0);
        assert_eq!(bbox.width, 8.0);
        assert_eq!(r595_552840_bbox(&[], 0.0).width, 0.0);
    }

    #[test]
    fn r595_47f320_dump_option_table_and_lookup() {
        assert_eq!(R595_OPTION_TABLE_BASE, 0x005B_482C);
        assert_eq!(R595_OPTION_ROW_BYTES, 20);
        assert_eq!(R595_OPTION_COUNT, 99);
        assert_eq!(R595_OPTION_TERMINATOR_INDEX, 99);
        assert_eq!(R595_OPTION_TABLE.len(), R595_OPTION_COUNT);
        assert_eq!(
            0x005B_482C + 20 * R595_OPTION_TERMINATOR_INDEX as u32,
            0x005B_4FE8
        );
        assert_eq!(R595_OPTION_TABLE[0].key, "multUserGrid");
        assert_eq!(R595_OPTION_TABLE[0].label, 0x005C_33D2);
        assert_eq!(R595_OPTION_TABLE[0].target, 0x008A_F088);
        assert_eq!(
            r595_47f320_lookup(true, "tracks"),
            Some(R595OptionLookup {
                label: 0x005B_471A,
                target: 0x007C_4CE4
            })
        );
        assert_eq!(
            r595_47f320_lookup(true, "hudPlayerList"),
            Some(R595OptionLookup {
                label: 0x005B_45BA,
                target: 0x0072_8B10
            })
        );
        assert_eq!(
            r595_47f320_lookup(true, "musictype"),
            Some(R595OptionLookup {
                label: 0x005B_4650,
                target: 0x007C_3CE4
            })
        );
        assert_eq!(
            r595_47f320_lookup(true, "racetype"),
            Some(R595OptionLookup {
                label: 0x005B_44F0,
                target: 0x007C_4BF4
            })
        );
        assert_eq!(
            r595_47f320_lookup(true, "collisions").unwrap().target,
            0x0085_27C4
        );
        assert_eq!(r595_47f320_lookup(false, "tracks"), None);
        assert_eq!(r595_47f320_lookup(true, "tracksX"), None);
        assert_eq!(r595_47f320_lookup(true, ""), None);
    }
}
