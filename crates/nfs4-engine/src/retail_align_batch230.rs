//! Retail 4.50 alignment batch 230.
//!
//! Every function below starts from an `untouched`, non-library, non-thunk,
//! `decompiled_ok` row of `docs/data/function_inventory.json`. A global scan
//! of `docs/FUNCTION_ALIGNMENT.md`, `crates/**/*.rs` and all pending
//! `build/recon/ledger_snippets/*.md` files found no earlier use of these
//! names.
//!
//! The batch has two groups:
//!
//! * 41 lazy TAPI32 entry-point wrappers in `0x0058BDC4..0x0058E27A`. Each
//!   one caches the resolved procedure address in its own `dword_5C...`
//!   global, calls it on the first successful lookup, and keeps a `-1`
//!   cache sentinel when the lookup fails. The wrappers are driven by a
//!   generic lazy-call helper with caller-supplied resolver and call
//!   closures; the numeric resolver/call values and the `-1` cache state are
//!   asserted separately for every entry point.
//! * Two MMX fixed-point stereo sample-rate converters, `sub_5829F0`
//!   (8-bit stereo) and `sub_582B10` (16-bit stereo), that complete the
//!   `sub_582970`/`sub_582A90` family already ported in batch 226. Their
//!   word/dword lane arithmetic, signed saturation and overlapping packed
//!   stores are reproduced with plain integer helpers.
//!
//! In `build/rdc/pairfinal.full.bin` all 41 cache globals
//! (`0x005CACF8..0x005CAEDC`) are zero, which is the null/unresolved state
//! tested by the decompiled wrappers.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// Lazy TAPI32 entry points: 0x0058BDC4 .. 0x0058E27A
// ---------------------------------------------------------------------------

/// Cached state of one TAPI32 entry-point global (`dword_5C...`).
///
/// The original global has three observable states: null (lookup not yet
/// attempted), `-1` (lookup failed and is cached), and a resolved address.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RetailTapiSlot {
    /// The global is still null. The next call consults the resolver.
    #[default]
    Unresolved,
    /// The global holds `-1`: lookup failed, so the cached error is returned.
    Unavailable,
    /// The global holds a resolved procedure address.
    Resolved(u32),
}

/// Return code of `GetTheFunctionPtr` (`0x00589CF8`) when the export lookup
/// fails (`0x80000049`, i.e. `-2147483575`).
pub const RETAIL_FUNCTION_PTR_MISSING: u32 = 0x8000_0049;

/// Cached `-1`-state error of the `line*` wrappers (`-2147483575`).
pub const RETAIL_LINE_CALL_CACHED_ERROR: u32 = 0x8000_0049;

/// Cached `-1`-state error of the `phone*` wrappers (`-1879048163`).
pub const RETAIL_PHONE_CALL_CACHED_ERROR: u32 = 0x9000_001D;

/// Cached `-1`-state error of the `tapiRequestMakeCall*` wrappers (`-16`).
pub const RETAIL_TAPI_REQUEST_CACHED_ERROR: u32 = 0xFFFF_FFF0;

/// Shared body of the 41 wrappers: while the slot is null, call `resolve`
/// (which stands for `GetTheFunctionPtr`); on success remember the address and
/// call the procedure; on failure remember the `-1` sentinel and return the
/// resolver status. Later calls either use the cached address or return the
/// wrapper-specific cached error.
fn retail_tapi_dispatch<const N: usize>(
    slot: &mut RetailTapiSlot,
    resolve: impl FnOnce() -> Result<u32, u32>,
    cached_error: u32,
    args: [u32; N],
    call: impl FnOnce(u32, [u32; N]) -> u32,
) -> Result<u32, u32> {
    match *slot {
        RetailTapiSlot::Resolved(address) => Ok(call(address, args)),
        RetailTapiSlot::Unavailable => Err(cached_error),
        RetailTapiSlot::Unresolved => match resolve() {
            Ok(address) => {
                *slot = RetailTapiSlot::Resolved(address);
                Ok(call(address, args))
            }
            Err(code) => {
                *slot = RetailTapiSlot::Unavailable;
                Err(code)
            }
        },
    }
}

macro_rules! retail_lazy_tapi {
    ($(#[$meta:meta])* $name:ident, $error:expr) => {
        $(#[$meta])*
        pub fn $name<const N: usize>(
            slot: &mut RetailTapiSlot,
            resolve: impl FnOnce() -> Result<u32, u32>,
            call: impl FnOnce(u32, [u32; N]) -> u32,
            args: [u32; N],
        ) -> Result<u32, u32> {
            retail_tapi_dispatch(slot, resolve, $error, args, call)
        }
    };
}

retail_lazy_tapi!(
    #[doc = "Original: `sub_58BDC4` @ `0x0058BDC4` — lazy 6-argument TAPI32 `lineNegotiateExtVersion` via cache global `dword_5CACF8`."]
    sub_58bdc4,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58BE19` @ `0x0058BE19` — lazy 9-argument TAPI32 `lineOpen` via cache global `dword_5CACFC`."]
    sub_58be19,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58BE77` @ `0x0058BE77` — lazy 9-argument TAPI32 `lineOpenA` via cache global `dword_5CAD00`."]
    sub_58be77,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58BED5` @ `0x0058BED5` — lazy 9-argument TAPI32 `lineOpenW` via cache global `dword_5CAD04`."]
    sub_58bed5,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58BF82` @ `0x0058BF82` — lazy 4-argument TAPI32 `lineParkA` via cache global `dword_5CAD0C`."]
    sub_58bf82,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58BFD1` @ `0x0058BFD1` — lazy 4-argument TAPI32 `lineParkW` via cache global `dword_5CAD10`."]
    sub_58bfd1,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58C020` @ `0x0058C020` — lazy 5-argument TAPI32 `linePickup` via cache global `dword_5CAD14`."]
    sub_58c020,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58C607` @ `0x0058C607` — lazy 6-argument TAPI32 `lineSetAppPriority` via cache global `dword_5CAD64`."]
    sub_58c607,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58C65C` @ `0x0058C65C` — lazy 6-argument TAPI32 `lineSetAppPriorityA` via cache global `dword_5CAD68`."]
    sub_58c65c,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58C6B1` @ `0x0058C6B1` — lazy 6-argument TAPI32 `lineSetAppPriorityW` via cache global `dword_5CAD6C`."]
    sub_58c6b1,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58C798` @ `0x0058C798` — lazy 5-argument TAPI32 `lineSetCallParams` via cache global `dword_5CAD78`."]
    sub_58c798,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58C831` @ `0x0058C831` — lazy 5-argument TAPI32 `lineSetCallQualityOfService` via cache global `dword_5CAD80`."]
    sub_58c831,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58C911` @ `0x0058C911` — lazy 4-argument TAPI32 `lineSetDevConfig` via cache global `dword_5CAD8C`."]
    sub_58c911,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58C960` @ `0x0058C960` — lazy 4-argument TAPI32 `lineSetDevConfigA` via cache global `dword_5CAD90`."]
    sub_58c960,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58C9AF` @ `0x0058C9AF` — lazy 4-argument TAPI32 `lineSetDevConfigW` via cache global `dword_5CAD94`."]
    sub_58c9af,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CB8D` @ `0x0058CB8D` — lazy 7-argument TAPI32 `lineSetTerminal` via cache global `dword_5CADAC`."]
    sub_58cb8d,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CBE5` @ `0x0058CBE5` — lazy 4-argument TAPI32 `lineSetTollList` via cache global `dword_5CADB0`."]
    sub_58cbe5,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CC34` @ `0x0058CC34` — lazy 4-argument TAPI32 `lineSetTollListA` via cache global `dword_5CADB4`."]
    sub_58cc34,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CC83` @ `0x0058CC83` — lazy 4-argument TAPI32 `lineSetTollListW` via cache global `dword_5CADB8`."]
    sub_58cc83,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CCD2` @ `0x0058CCD2` — lazy 6-argument TAPI32 `lineSetupConference` via cache global `dword_5CADBC`."]
    sub_58ccd2,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CD27` @ `0x0058CD27` — lazy 6-argument TAPI32 `lineSetupConferenceA` via cache global `dword_5CADC0`."]
    sub_58cd27,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CD7C` @ `0x0058CD7C` — lazy 6-argument TAPI32 `lineSetupConferenceW` via cache global `dword_5CADC4`."]
    sub_58cd7c,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CEB2` @ `0x0058CEB2` — lazy 1-argument TAPI32 `lineShutdown` via cache global `dword_5CADD4`."]
    sub_58ceb2,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CF3C` @ `0x0058CF3C` — lazy 7-argument TAPI32 `lineTranslateAddress` via cache global `dword_5CADDC`."]
    sub_58cf3c,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CF94` @ `0x0058CF94` — lazy 7-argument TAPI32 `lineTranslateAddressA` via cache global `dword_5CADE0`."]
    sub_58cf94,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58CFEC` @ `0x0058CFEC` — lazy 7-argument TAPI32 `lineTranslateAddressW` via cache global `dword_5CADE4`."]
    sub_58cfec,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58D044` @ `0x0058D044` — lazy 5-argument TAPI32 `lineTranslateDialog` via cache global `dword_5CADE8`."]
    sub_58d044,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58D096` @ `0x0058D096` — lazy 5-argument TAPI32 `lineTranslateDialogA` via cache global `dword_5CADEC`."]
    sub_58d096,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58D0E8` @ `0x0058D0E8` — lazy 5-argument TAPI32 `lineTranslateDialogW` via cache global `dword_5CADF0`."]
    sub_58d0e8,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58D213` @ `0x0058D213` — lazy 4-argument TAPI32 `lineUnparkA` via cache global `dword_5CAE00`."]
    sub_58d213,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58D262` @ `0x0058D262` — lazy 4-argument TAPI32 `lineUnparkW` via cache global `dword_5CAE04`."]
    sub_58d262,
    RETAIL_LINE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58D5F4` @ `0x0058D5F4` — lazy 5-argument TAPI32 `phoneGetDevCapsW` via cache global `dword_5CAE34`."]
    sub_58d5f4,
    RETAIL_PHONE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58DA97` @ `0x0058DA97` — lazy 4-argument TAPI32 `phoneGetStatusMessages` via cache global `dword_5CAE74`."]
    sub_58da97,
    RETAIL_PHONE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58DB83` @ `0x0058DB83` — lazy 7-argument TAPI32 `phoneInitializeExA` via cache global `dword_5CAE80`."]
    sub_58db83,
    RETAIL_PHONE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58DBDB` @ `0x0058DBDB` — lazy 7-argument TAPI32 `phoneInitializeExW` via cache global `dword_5CAE84`."]
    sub_58dbdb,
    RETAIL_PHONE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58DC33` @ `0x0058DC33` — lazy 6-argument TAPI32 `phoneNegotiateAPIVersion` via cache global `dword_5CAE88`."]
    sub_58dc33,
    RETAIL_PHONE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58DC88` @ `0x0058DC88` — lazy 6-argument TAPI32 `phoneNegotiateExtVersion` via cache global `dword_5CAE8C`."]
    sub_58dc88,
    RETAIL_PHONE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58DCDD` @ `0x0058DCDD` — lazy 7-argument TAPI32 `phoneOpen` via cache global `dword_5CAE90`."]
    sub_58dcdd,
    RETAIL_PHONE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58DE65` @ `0x0058DE65` — lazy 5-argument TAPI32 `phoneSetDisplay` via cache global `dword_5CAEA4`."]
    sub_58de65,
    RETAIL_PHONE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58DFE3` @ `0x0058DFE3` — lazy 4-argument TAPI32 `phoneSetStatusMessages` via cache global `dword_5CAEB8`."]
    sub_58dfe3,
    RETAIL_PHONE_CALL_CACHED_ERROR
);

retail_lazy_tapi!(
    #[doc = "Original: `sub_58E27A` @ `0x0058E27A` — lazy 4-argument TAPI32 `tapiRequestMakeCallW` via cache global `dword_5CAEDC`."]
    sub_58e27a,
    RETAIL_TAPI_REQUEST_CACHED_ERROR
);

// ---------------------------------------------------------------------------
// MMX fixed-point stereo conversion kernels: 0x005829F0 and 0x00582B10
// ---------------------------------------------------------------------------
//
// The original bodies are MMX intrinsics. The helpers below name and model
// the individual instructions (PUNPCKLBW, PUNPCKLWD, PMADDWD, PSRLWI, PSRADI,
// PADDW, PACKSSDW, PACKSSWB) so the scalar port has the same signed-lane and
// saturation behaviour.

fn mmx_word(value: u64, lane: u32) -> u16 {
    ((value >> (16 * lane)) & 0xFFFF) as u16
}

fn mmx_dword(value: u64, lane: u32) -> u32 {
    ((value >> (32 * lane)) & 0xFFFF_FFFF) as u32
}

/// `PUNPCKLBW`: interleave the low four bytes of both operands into words.
fn mmx_unpack_low_bytes(a: u64, b: u64) -> u64 {
    let mut out = 0u64;
    for lane in 0..4 {
        let low = (a >> (8 * lane)) & 0xFF;
        let high = (b >> (8 * lane)) & 0xFF;
        out |= (low | (high << 8)) << (16 * lane);
    }
    out
}

/// `PUNPCKLWD`: interleave the low two words of both operands into dwords.
fn mmx_unpack_low_words(a: u64, b: u64) -> u64 {
    let mut out = 0u64;
    for lane in 0..2 {
        let low = u64::from(mmx_word(a, lane));
        let high = u64::from(mmx_word(b, lane));
        out |= (low | (high << 16)) << (32 * lane);
    }
    out
}

/// `PMADDWD`: two signed 16x16 pair products per dword lane, wrapped to 32
/// bits.
fn mmx_madd_words(a: u64, b: u64) -> u64 {
    let mut out = 0u64;
    for lane in 0..2 {
        let a0 = i32::from(mmx_word(a, 2 * lane) as i16);
        let a1 = i32::from(mmx_word(a, 2 * lane + 1) as i16);
        let b0 = i32::from(mmx_word(b, 2 * lane) as i16);
        let b1 = i32::from(mmx_word(b, 2 * lane + 1) as i16);
        let sum = a0.wrapping_mul(b0).wrapping_add(a1.wrapping_mul(b1));
        out |= u64::from(sum as u32) << (32 * lane);
    }
    out
}

/// `PSRLWI`: logical shift right of each 16-bit lane.
fn mmx_shift_words_right(a: u64, count: u32) -> u64 {
    let mut out = 0u64;
    for lane in 0..4 {
        let word = u32::from(mmx_word(a, lane)) >> count;
        out |= u64::from(word) << (16 * lane);
    }
    out
}

/// `PSRADI`: arithmetic shift right of each 32-bit lane.
fn mmx_shift_dwords_right(a: u64, count: u32) -> u64 {
    let mut out = 0u64;
    for lane in 0..2 {
        let value = mmx_dword(a, lane) as i32 >> count;
        out |= u64::from(value as u32) << (32 * lane);
    }
    out
}

/// `PADDW`: wrapping addition of four 16-bit lanes.
fn mmx_add_words(a: u64, b: u64) -> u64 {
    let mut out = 0u64;
    for lane in 0..4 {
        let sum = mmx_word(a, lane).wrapping_add(mmx_word(b, lane));
        out |= u64::from(sum) << (16 * lane);
    }
    out
}

fn saturate_i16(value: i32) -> u16 {
    value.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16 as u16
}

fn saturate_i8(value: i16) -> u8 {
    value.clamp(i16::from(i8::MIN), i16::from(i8::MAX)) as i8 as u8
}

/// `PACKSSDW`: saturate four signed dwords into four signed words.
fn mmx_pack_dwords_to_words(a: u64, b: u64) -> u64 {
    let lanes = [
        mmx_dword(a, 0) as i32,
        mmx_dword(a, 1) as i32,
        mmx_dword(b, 0) as i32,
        mmx_dword(b, 1) as i32,
    ];
    let mut out = 0u64;
    for (lane, value) in lanes.into_iter().enumerate() {
        out |= u64::from(saturate_i16(value)) << (16 * lane);
    }
    out
}

/// `PACKSSWB`: saturate eight signed words into eight signed bytes.
fn mmx_pack_words_to_bytes(a: u64, b: u64) -> u64 {
    let mut out = 0u64;
    for lane in 0..4 {
        out |= u64::from(saturate_i8(mmx_word(a, lane) as i16)) << (8 * lane);
        out |= u64::from(saturate_i8(mmx_word(b, lane) as i16)) << (8 * (4 + lane));
    }
    out
}

/// `pxor(por(psrldi(x, 16), x), 0xFFFF)` replicated to both halves of the
/// 64-bit weight register. Only the low 16 bits are complemented; bits
/// 16..32 keep the shifted term as the second weight lane.
fn mmx_weight_lanes(value: u32) -> u64 {
    let combined = (value | (value >> 16)) ^ 0xFFFF;
    let low = u64::from(combined);
    low | (low << 32)
}

/// The per-pass weight increment: the shifted term uses `a8 - 1`, the direct
/// term uses `a8` (exactly the original `psrldi(a8 - 1, 16) | a8`).
fn mmx_weight_increment(a8: u32) -> u64 {
    let combined = ((a8.wrapping_sub(1) >> 16) | a8) ^ 0xFFFF;
    let low = u64::from(combined);
    low | (low << 32)
}

fn read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    let mut raw = [0u8; 4];
    let available = bytes.len().saturating_sub(offset).min(4);
    if let Some(source) = bytes.get(offset..offset.saturating_add(available)) {
        raw[..available].copy_from_slice(source);
    }
    u32::from_le_bytes(raw)
}

fn store_dword_le(dst: &mut [u8], offset: usize, value: u32) {
    for (i, byte) in value.to_le_bytes().into_iter().enumerate() {
        if let Some(slot) = dst.get_mut(offset.saturating_add(i)) {
            *slot = byte;
        }
    }
}

/// Original: `sub_5829F0` @ `0x005829F0` — 8-bit stereo fixed-point resampler
/// kernel (`PUNPCKLBW` / `PMADDWD` / `PSRADI #23` / `PACKSSDW` / `PACKSSWB`).
///
/// `a1` is the hidden `mm0` input. `a3` is the base offset into `src`; the
/// 64-bit accumulator (`hi = *a5`, `lo = *a6`) selects the source dword at
/// `a3 + 2 * hi`, and each pass advances it by `(a7 << 32) | a8`. Each pass
/// stores a dword at `dst[2 * pass..]`, so consecutive passes overlap by two
/// bytes exactly like the original pointer. The first pass also runs when
/// `a2 <= 1` because the decompiled loop is a do-while on the post-decrement.
pub fn sub_5829f0(
    mut a1: u64,
    a2: i32,
    a3: usize,
    dst: &mut [u8],
    a5: &mut u32,
    a6: &mut u32,
    a7: u32,
    a8: u32,
    src: &[u8],
) {
    let mut weights = mmx_weight_lanes(*a6);
    let increment = mmx_weight_increment(a8);
    let mut accumulator = (u64::from(*a5) << 32) | u64::from(*a6);
    let passes = a2.max(1) as usize;
    for pass in 0..passes {
        let hi = (accumulator >> 32) as usize;
        let base = a3 + 2 * hi;
        let low_dword = read_u32_le(src, base);
        let high_dword = read_u32_le(src, base + 2);
        let unpacked = mmx_unpack_low_bytes(u64::from(low_dword), u64::from(high_dword));
        let products = mmx_madd_words(
            mmx_unpack_low_bytes(a1, unpacked),
            mmx_shift_words_right(weights, 1),
        );
        let rounded = mmx_shift_dwords_right(products, 23);
        weights = mmx_add_words(weights, increment);
        a1 = mmx_pack_words_to_bytes(mmx_pack_dwords_to_words(rounded, unpacked), unpacked);
        store_dword_le(dst, pass.saturating_mul(2), a1 as u32);
        accumulator = accumulator.wrapping_add((u64::from(a7) << 32) | u64::from(a8));
    }
    *a6 = accumulator as u32;
    *a5 = (accumulator >> 32) as u32;
}

/// Original: `sub_582B10` @ `0x00582B10` — 16-bit stereo fixed-point resampler
/// kernel (`PUNPCKLWD` / `PMADDWD` / `PSRADI #15` / `PACKSSDW`).
///
/// The accumulator selects the source dword at `a3 + 4 * hi` and blends it
/// with the following dword. The low word of each dword is the first output
/// lane, the high word the second. Only the low dword of the final
/// `PACKSSDW(rounded, a1)` store is observable, so the hidden `mm1` operand
/// `a1` never changes the output.
pub fn sub_582b10(
    a1: u64,
    a2: i32,
    a3: usize,
    dst: &mut [u16],
    a5: &mut u32,
    a6: &mut u32,
    a7: u32,
    a8: u32,
    src: &[u8],
) {
    let mut weights = mmx_weight_lanes(*a6);
    let increment = mmx_weight_increment(a8);
    let mut accumulator = (u64::from(*a5) << 32) | u64::from(*a6);
    let passes = a2.max(1) as usize;
    for pass in 0..passes {
        let hi = (accumulator >> 32) as usize;
        let base = a3 + 4 * hi;
        let first = read_u32_le(src, base);
        let second = read_u32_le(src, base + 4);
        let pairs = mmx_unpack_low_words(u64::from(first), u64::from(second));
        let products = mmx_madd_words(pairs, mmx_shift_words_right(weights, 1));
        let rounded = mmx_shift_dwords_right(products, 15);
        weights = mmx_add_words(weights, increment);
        let packed = mmx_pack_dwords_to_words(rounded, a1);
        if let Some(slot) = dst.get_mut(2 * pass) {
            *slot = packed as u16;
        }
        if let Some(slot) = dst.get_mut(2 * pass + 1) {
            *slot = (packed >> 16) as u16;
        }
        accumulator = accumulator.wrapping_add((u64::from(a7) << 32) | u64::from(a8));
    }
    *a6 = accumulator as u32;
    *a5 = (accumulator >> 32) as u32;
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! tapi_wrapper_test {
        ($test:ident, $func:ident, $error:expr, [$($arg:expr),+]) => {
            #[test]
            fn $test() {
                let expected_args = [$($arg),+];
                let mut slot = RetailTapiSlot::Unresolved;
                let lookups = std::cell::Cell::new(0u32);
                let first = $func(
                    &mut slot,
                    || {
                        lookups.set(lookups.get() + 1);
                        Ok(0x5100_0000)
                    },
                    |address, args| {
                        assert_eq!(address, 0x5100_0000);
                        assert_eq!(args, expected_args);
                        address ^ args[0] ^ args[expected_args.len() - 1]
                    },
                    expected_args,
                );
                assert_eq!(
                    first,
                    Ok(0x5100_0000 ^ expected_args[0] ^ expected_args[expected_args.len() - 1])
                );
                assert_eq!(lookups.get(), 1);
                assert_eq!(slot, RetailTapiSlot::Resolved(0x5100_0000));

                // A cached address goes straight to the procedure.
                let second = $func(
                    &mut slot,
                    || panic!("a resolved entry must not be looked up again"),
                    |address, args| address.wrapping_add(args.len() as u32),
                    expected_args,
                );
                assert_eq!(second, Ok(0x5100_0000 + expected_args.len() as u32));
                assert_eq!(lookups.get(), 1);

                // A failed lookup leaves the -1 cache sentinel behind.
                let mut failed = RetailTapiSlot::Unresolved;
                let first_failure = $func(
                    &mut failed,
                    || Err(RETAIL_FUNCTION_PTR_MISSING),
                    |_, _| unreachable!("no procedure address"),
                    expected_args,
                );
                assert_eq!(first_failure, Err(RETAIL_FUNCTION_PTR_MISSING));
                assert_eq!(failed, RetailTapiSlot::Unavailable);
                let cached_failure = $func(
                    &mut failed,
                    || panic!("a failed entry must not be looked up again"),
                    |_, _| unreachable!("no procedure address"),
                    expected_args,
                );
                assert_eq!(cached_failure, Err($error));
            }
        };
    }

    tapi_wrapper_test!(
        sub_58bdc4_lazy_tapi_dispatch,
        sub_58bdc4,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105]
    );
    tapi_wrapper_test!(
        sub_58be19_lazy_tapi_dispatch,
        sub_58be19,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105, 0x106, 0x107, 0x108]
    );
    tapi_wrapper_test!(
        sub_58be77_lazy_tapi_dispatch,
        sub_58be77,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105, 0x106, 0x107, 0x108]
    );
    tapi_wrapper_test!(
        sub_58bed5_lazy_tapi_dispatch,
        sub_58bed5,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105, 0x106, 0x107, 0x108]
    );
    tapi_wrapper_test!(
        sub_58bf82_lazy_tapi_dispatch,
        sub_58bf82,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58bfd1_lazy_tapi_dispatch,
        sub_58bfd1,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58c020_lazy_tapi_dispatch,
        sub_58c020,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104]
    );
    tapi_wrapper_test!(
        sub_58c607_lazy_tapi_dispatch,
        sub_58c607,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105]
    );
    tapi_wrapper_test!(
        sub_58c65c_lazy_tapi_dispatch,
        sub_58c65c,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105]
    );
    tapi_wrapper_test!(
        sub_58c6b1_lazy_tapi_dispatch,
        sub_58c6b1,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105]
    );
    tapi_wrapper_test!(
        sub_58c798_lazy_tapi_dispatch,
        sub_58c798,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104]
    );
    tapi_wrapper_test!(
        sub_58c831_lazy_tapi_dispatch,
        sub_58c831,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104]
    );
    tapi_wrapper_test!(
        sub_58c911_lazy_tapi_dispatch,
        sub_58c911,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58c960_lazy_tapi_dispatch,
        sub_58c960,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58c9af_lazy_tapi_dispatch,
        sub_58c9af,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58cb8d_lazy_tapi_dispatch,
        sub_58cb8d,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105, 0x106]
    );
    tapi_wrapper_test!(
        sub_58cbe5_lazy_tapi_dispatch,
        sub_58cbe5,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58cc34_lazy_tapi_dispatch,
        sub_58cc34,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58cc83_lazy_tapi_dispatch,
        sub_58cc83,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58ccd2_lazy_tapi_dispatch,
        sub_58ccd2,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105]
    );
    tapi_wrapper_test!(
        sub_58cd27_lazy_tapi_dispatch,
        sub_58cd27,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105]
    );
    tapi_wrapper_test!(
        sub_58cd7c_lazy_tapi_dispatch,
        sub_58cd7c,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105]
    );
    tapi_wrapper_test!(
        sub_58ceb2_lazy_tapi_dispatch,
        sub_58ceb2,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100]
    );
    tapi_wrapper_test!(
        sub_58cf3c_lazy_tapi_dispatch,
        sub_58cf3c,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105, 0x106]
    );
    tapi_wrapper_test!(
        sub_58cf94_lazy_tapi_dispatch,
        sub_58cf94,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105, 0x106]
    );
    tapi_wrapper_test!(
        sub_58cfec_lazy_tapi_dispatch,
        sub_58cfec,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105, 0x106]
    );
    tapi_wrapper_test!(
        sub_58d044_lazy_tapi_dispatch,
        sub_58d044,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104]
    );
    tapi_wrapper_test!(
        sub_58d096_lazy_tapi_dispatch,
        sub_58d096,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104]
    );
    tapi_wrapper_test!(
        sub_58d0e8_lazy_tapi_dispatch,
        sub_58d0e8,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104]
    );
    tapi_wrapper_test!(
        sub_58d213_lazy_tapi_dispatch,
        sub_58d213,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58d262_lazy_tapi_dispatch,
        sub_58d262,
        RETAIL_LINE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58d5f4_lazy_tapi_dispatch,
        sub_58d5f4,
        RETAIL_PHONE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104]
    );
    tapi_wrapper_test!(
        sub_58da97_lazy_tapi_dispatch,
        sub_58da97,
        RETAIL_PHONE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58db83_lazy_tapi_dispatch,
        sub_58db83,
        RETAIL_PHONE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105, 0x106]
    );
    tapi_wrapper_test!(
        sub_58dbdb_lazy_tapi_dispatch,
        sub_58dbdb,
        RETAIL_PHONE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105, 0x106]
    );
    tapi_wrapper_test!(
        sub_58dc33_lazy_tapi_dispatch,
        sub_58dc33,
        RETAIL_PHONE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105]
    );
    tapi_wrapper_test!(
        sub_58dc88_lazy_tapi_dispatch,
        sub_58dc88,
        RETAIL_PHONE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105]
    );
    tapi_wrapper_test!(
        sub_58dcdd_lazy_tapi_dispatch,
        sub_58dcdd,
        RETAIL_PHONE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104, 0x105, 0x106]
    );
    tapi_wrapper_test!(
        sub_58de65_lazy_tapi_dispatch,
        sub_58de65,
        RETAIL_PHONE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103, 0x104]
    );
    tapi_wrapper_test!(
        sub_58dfe3_lazy_tapi_dispatch,
        sub_58dfe3,
        RETAIL_PHONE_CALL_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );
    tapi_wrapper_test!(
        sub_58e27a_lazy_tapi_dispatch,
        sub_58e27a,
        RETAIL_TAPI_REQUEST_CACHED_ERROR,
        [0x100, 0x101, 0x102, 0x103]
    );

    #[test]
    fn mmx_lane_helpers_match_instruction_semantics() {
        // PUNPCKLBW: bytes a0 b0 a1 b1 ... become words a_i | b_i << 8.
        assert_eq!(
            mmx_unpack_low_bytes(0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_FF00),
            0xDD55_EE66_FF77_0088
        );
        // PUNPCKLWD: words a0 b0 a1 b1.
        assert_eq!(
            mmx_unpack_low_words(0xAAAA_BBBB_CCCC_DDDD, 0x1111_2222_3333_4444),
            0x3333_CCCC_4444_DDDD
        );
        // PMADDWD: signed pair products. -2*-3 + 4*5 = 26.
        let a = 0xFFFEu64 | (0x0004u64 << 16);
        let b = 0xFFFDu64 | (0x0005u64 << 16);
        assert_eq!(mmx_madd_words(a, b), 26);
        // PACKSSDW and PACKSSWB saturate to their signed bounds.
        let dw = 40_000u64 | (0xFFFF_63C0u64 << 32); // 40000, -40000
        let packed_words = mmx_pack_dwords_to_words(dw, 0);
        assert_eq!(packed_words & 0xFFFF, 0x7FFF);
        assert_eq!((packed_words >> 16) & 0xFFFF, 0x8000);
        assert_eq!(packed_words >> 32, 0);
        // word0=200 -> 127, word1=56, word2=-200 -> -128, word3=0.
        let packed_bytes =
            mmx_pack_words_to_bytes(200 | (56u64 << 16) | (u64::from(0xFF38u16) << 32), 0);
        assert_eq!(packed_bytes & 0xFF, 0x7F);
        assert_eq!((packed_bytes >> 8) & 0xFF, 56);
        assert_eq!((packed_bytes >> 16) & 0xFF, 0x80);
        assert_eq!((packed_bytes >> 24) & 0xFF, 0);
        // PADDW wraps within each word.
        assert_eq!(mmx_add_words(0xFFFF, 1) & 0xFFFF, 0);
        // Logical word shift vs arithmetic dword shift.
        assert_eq!(mmx_shift_words_right(0x8000, 1), 0x4000);
        assert_eq!(mmx_shift_dwords_right(0x8000_0000, 16), 0xFFFF_8000);
    }

    #[test]
    fn mmx_weight_lanes_reproduce_the_decompiled_or_and_complement() {
        // x=0 -> ~(0|0)=0xFFFF in both low lanes, integer lane 0.
        assert_eq!(mmx_weight_lanes(0), 0x0000_FFFF_0000_FFFF);
        // x=0x0001_0000 -> low lane (0|1)^0xFFFF=0xFFFE, high lane 1.
        assert_eq!(mmx_weight_lanes(0x0001_0000), 0x0001_FFFE_0001_FFFE);
        assert_eq!(mmx_weight_increment(1), 0x0000_FFFE_0000_FFFE);
        assert_eq!(mmx_weight_increment(0x0001_0000), 0x0001_FFFF_0001_FFFF);
    }

    #[test]
    fn sub_5829f0_matches_mmx_lanes_and_overlapping_stores() {
        let src: [u8; 32] = [
            10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190,
            200, 210, 220, 230, 240, 250, 1, 2, 3, 4, 5, 6, 7,
        ];
        let mut dst = [0u8; 16];
        let (mut hi, mut lo) = (2u32, 0x0000_8000u32);
        sub_5829f0(0, 3, 0, &mut dst, &mut hi, &mut lo, 1, 0x0001_0000, &src);
        // Derived from the decompiled MMX lane operations: three passes write
        // overlapping dwords.
        assert_eq!(&dst[..8], &[24, 29, 35, 40, 45, 50, 127, 128]);
        assert_eq!(lo, 0x0003_8000);
        assert_eq!(hi, 5);
    }

    #[test]
    fn sub_5829f0_honours_mm0_input_and_the_do_while_count() {
        let src: [u8; 32] = [
            10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190,
            200, 210, 220, 230, 240, 250, 1, 2, 3, 4, 5, 6, 7,
        ];
        let mut dst = [0u8; 16];
        let (mut hi, mut lo) = (0u32, 0u32);
        sub_5829f0(
            0x0102_0304_0506_0708,
            2,
            4,
            &mut dst,
            &mut hi,
            &mut lo,
            0,
            1,
            &src,
        );
        assert_eq!(&dst[..6], &[50, 60, 50, 60, 127, 127]);
        assert_eq!((lo, hi), (2, 0));

        // a2 == 0 is not a no-op: the original do-while runs exactly once.
        let mut zero_dst = [0u8; 8];
        let (mut hi, mut lo) = (0u32, 0u32);
        sub_5829f0(0, 0, 0, &mut zero_dst, &mut hi, &mut lo, 0, 1, &src);
        assert_eq!(&zero_dst[..4], &[9, 19, 127, 127]);
        assert_eq!((lo, hi), (1, 0));
    }

    #[test]
    fn sub_5829f0_negative_weights_saturate_like_packsswb() {
        let src: [u8; 32] = [
            10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190,
            200, 210, 220, 230, 240, 250, 1, 2, 3, 4, 5, 6, 7,
        ];
        let mut dst = [0u8; 16];
        let (mut hi, mut lo) = (0u32, 0x0000_FFFFu32);
        sub_5829f0(
            0x80FF_7F01_7E02_FF03,
            2,
            0,
            &mut dst,
            &mut hi,
            &mut lo,
            0,
            0x0000_8000,
            &src,
        );
        assert_eq!(&dst[..6], &[0, 0, 4, 10, 127, 127]);
        assert_eq!((lo, hi), (0x0001_FFFF, 0));
    }

    fn stereo_source() -> Vec<u8> {
        let words: [i16; 20] = [
            1000, 2000, 3000, 4000, 5000, 6000, 7000, 8000, 9000, 10000, 11000, 12000, 13000,
            14000, 15000, 16000, 17000, 18000, 19000, 20000,
        ];
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    #[test]
    fn sub_582b10_interpolates_sixteen_bit_stereo_pairs() {
        let src = stereo_source();
        let mut dst = [0u16; 16];
        let (mut hi, mut lo) = (2u32, 0u32);
        sub_582b10(0, 3, 0, &mut dst, &mut hi, &mut lo, 1, 0x0001_0000, &src);
        assert_eq!(&dst[..6], &[4999, 5999, 6999, 7999, 8999, 9999]);
        assert_eq!(lo, 0x0003_0000);
        assert_eq!(hi, 5);
    }

    #[test]
    fn sub_582b10_uses_misaligned_offset_and_signed_source_words() {
        let src = stereo_source();
        let mut dst = [0u16; 16];
        let (mut hi, mut lo) = (0u32, 0x0000_8000u32);
        sub_582b10(0, 2, 2, &mut dst, &mut hi, &mut lo, 0, 0x0001_0000, &src);
        assert_eq!(&dst[..4], &[999, 1499, 999, 1499]);
        assert_eq!((lo, hi), (0x0002_8000, 0));

        // Midpoint weight (0x8000) with a zero increment: one pass.
        let mut dst = [0u16; 8];
        let (mut hi, mut lo) = (0u32, 0x0000_8000u32);
        sub_582b10(0, 1, 0, &mut dst, &mut hi, &mut lo, 0, 0, &src);
        assert_eq!(&dst[..2], &[499, 999]);
        assert_eq!((lo, hi), (0x0000_8000, 0));

        // Negative source words keep the arithmetic shift sign.
        let words: [i16; 10] = [
            -1000, -2000, 3000, -4000, -5000, 6000, 7000, -8000, 9000, 10000,
        ];
        let neg: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let mut dst = [0u16; 8];
        let (mut hi, mut lo) = (0u32, 0x0000_4000u32);
        sub_582b10(0, 2, 0, &mut dst, &mut hi, &mut lo, 0, 0x0000_8000, &neg);
        assert_eq!(&dst[..4], &[64786, 64036, 65286, 65036]);
        assert_eq!((lo, hi), (0x0001_4000, 0));
    }

    #[test]
    fn sub_582b10_ignores_the_hidden_mm1_operand_and_runs_once_when_a2_is_zero() {
        let src = stereo_source();
        let mut with_zero = [0u16; 8];
        let (mut hi, mut lo) = (0u32, 0u32);
        sub_582b10(0, 0, 0, &mut with_zero, &mut hi, &mut lo, 0, 0, &src);
        let mut with_ones = [0u16; 8];
        let (mut hi, mut lo) = (0u32, 0u32);
        sub_582b10(
            0xFFFF_FFFF_FFFF_FFFF,
            0,
            0,
            &mut with_ones,
            &mut hi,
            &mut lo,
            0,
            0,
            &src,
        );
        assert_eq!(&with_zero[..2], &[999, 1999]);
        assert_eq!(with_zero, with_ones);
        assert_eq!((lo, hi), (0, 0));
    }
}
