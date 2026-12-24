//! Round 73: complete instruction-level model for `sub_4C9C30`
//! (`0x004C9C30..0x004CA0FD`, 1229 bytes, 315 instructions).
//!
//! The routine is one long straight-line frame update with six parts:
//!
//! * `0x004C9C44..0x004C9CE3`: when `dword_7C8A78 != 0`, six sine/cosine
//!   angle offsets scaled by `dbl_59957B = 3000.0` and stored to
//!   `flt_7C8A7C..90`.
//! * `0x004C9CE9..0x004C9DCB`: reciprocal/clamp/zero-default/wrap fixups and
//!   two trig-scaled values (`flt_7C859C/A0`) derived from
//!   `dword_7C85DC/D8`.
//! * `0x004C9DD1..0x004C9E2C`: the three 32-bit prefix accumulators, then
//!   `sub_546CB0` (inverse Y rotation) followed by `sub_547270` (left-multiply
//!   inverse X rotation); row 2 of the resulting matrix is copied to
//!   `dword_5BA2FC..304` (`light.sun_x/y/z`). The machine code passes the
//!   full f32 angles in `flt_7C8AAC` and `-flt_7C8AB0` on the stack; the
//!   `SLOBYTE` in the Hex-Rays listing is a prototype artefact.
//! * `0x004C9E2D..0x004C9F8D`: the eight-step 16.16 fixed-point gradient that
//!   fills the 17-entry palette and copies `palette[1]` to `dword_7C850C`
//!   (the last entry of the 16-dword ring alias).
//! * `0x004C9F82..0x004C9FD8`: the `dword_7C84A0` branch filling
//!   `dword_7C8B64`.
//! * `0x004C9FDD..0x004CA0EE`: one initial `sub_4F7340` call, the 16-step
//!   `dword_7C8ADC`/`v12` height/max loop, and the 17-step
//!   `flt_7C8B20 = v12 / v14` scale loop, with 17 + 17 further `sub_4F7340`
//!   calls. The function returns EAX = 16.
//!
//! `sub_4F7340` takes no arguments and its return value is not used here, so
//! it is a host boundary. The 8 records at `unk_7C851C` are 12 bytes each;
//! this function reads their `word[0]` (discarded stack temporary `v30`) and
//! `word[1]` at `+2` (`v12`), also supplied by the host so a host callback
//! may change them before the read. The original reads `v12[16]` without
//! ever writing it; `uninitialized_v12_16` makes that stack slot an explicit
//! input and keeps `flt_7C8B20[16]` reproducible.

use crate::retail_align_batch184::sub_547270_left_rotate_x_inverse;
use nfs4_engine::retail_math::{retail_cos_turns, retail_rotation_y_inverse, retail_sin_turns};

pub const SUB_4C9C30_START: u32 = 0x004C_9C30;
pub const SUB_4C9C30_END: u32 = 0x004C_A0FD;
pub const SUB_4C9C30_SIZE: u32 = 1229;
pub const SUB_4C9C30_INSTRUCTION_COUNT: usize = 315;
pub const SUB_4C9C30_BAND_TABLE_BASE: u32 = 0x007C_851C;
/// One initial call plus 16 (`dword_7C8ADC` loop) plus 17 (scale loop).
pub const SUB_4C9C30_F7340_CALL_COUNT: usize = 34;

/// `dbl_59957B` = 3000.0.
pub const SUB_4C9C30_ANGLE_SCALE: f64 = 3000.0;
/// `dbl_599583` = -0.25.
pub const SUB_4C9C30_ANGLE_OFFSET: f64 = -0.25;
/// `dbl_599593`, bits `0x3f66c16c16c16c16` (one ulp below rounded 1/360).
pub const SUB_4C9C30_DITHER_PER_UNIT: f64 = f64::from_bits(0x3f66_c16c_16c1_6c16);
/// `dbl_59959B`, bits `0x3eff75104d551d69` = 3e-5.
pub const SUB_4C9C30_DITHER_SCALE: f64 = f64::from_bits(0x3eff_7510_4d55_1d69);
/// `flt_59958B` = -1.0.
pub const SUB_4C9C30_WRAP_STEP: f32 = -1.0;

/// The two `u16` fields read from a 12-byte record at `unk_7C851C`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4c9c30BandRecord {
    /// `*(u16 *)(ptr + 0)`, copied to stack temporary `v30` and never used.
    pub word0: u16,
    /// `*(u16 *)(ptr + 2)`, copied to `v12[j]` and used for the max/scale.
    pub height: u16,
}

/// External state read by `sub_4C9C30`.
pub trait Sub4c9c30Host {
    /// `sub_4F7340` (0x004F7340), cdecl with no arguments and no used return
    /// value. Called once before the band loop, once per 0..16 iteration, and
    /// once per 0..=16 scale iteration.
    fn sub_4f7340(&mut self);

    /// Reads the record at `unk_7C851C + 12 * index`; called once for each
    /// of the 16 band-loop iterations after its `sub_4F7340` call.
    fn band_record(&mut self, index: u8) -> Sub4c9c30BandRecord;
}

/// Globals read and written by `sub_4C9C30`. Field names are the retail
/// symbol names lower-cased; every field mirrors one memory location.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub4c9c30State {
    pub dword_7c8a78: u32,
    pub flt_7c8aa4: f32,
    pub flt_7c8aa8: f32,
    pub flt_7c8a7c: f32,
    pub flt_7c8a80: f32,
    pub flt_7c8a84: f32,
    pub flt_7c8a88: f32,
    pub flt_7c8a8c: f32,
    pub flt_7c8a90: f32,
    pub dword_7c8594: i32,
    pub flt_7c8598: f32,
    pub dword_7c8584: i32,
    pub dword_7c858c: i32,
    pub flt_7c85d0: f32,
    pub flt_7c85d4: f32,
    pub flt_7c857c: f32,
    pub dword_7c85dc: i32,
    pub dword_7c85d8: i32,
    pub flt_7c859c: f32,
    pub flt_7c85a0: f32,
    pub dword_8b1bbc: u32,
    pub dword_8b1bc0: u32,
    pub dword_8b1bc4: u32,
    pub dword_8b1bc8: u32,
    pub flt_7c8aac: f32,
    pub flt_7c8ab0: f32,
    /// `byte_7C84C0..C6`, including the unused `byte_7C84C3`.
    pub byte_7c84c0_c6: [u8; 7],
    /// `dword_7C84C8[0..17]`; entry 0 is the preloaded `hrzSkyTopColor`.
    pub sky_palette: [u32; 17],
    /// `dword_7C850C`, written with `palette[1]` after the gradient.
    pub dword_7c850c: u32,
    pub dword_7c84a0: u32,
    pub dword_7c8b64: u32,
    pub dword_7c84a4: u32,
    pub dword_7c8adc: [u32; 16],
    pub flt_7c8b20: [f32; 17],
    pub light_sun_x: f32,
    pub light_sun_y: f32,
    pub light_sun_z: f32,
}

impl Default for Sub4c9c30State {
    fn default() -> Self {
        Self {
            dword_7c8a78: 0,
            flt_7c8aa4: 0.0,
            flt_7c8aa8: 0.0,
            flt_7c8a7c: 0.0,
            flt_7c8a80: 0.0,
            flt_7c8a84: 0.0,
            flt_7c8a88: 0.0,
            flt_7c8a8c: 0.0,
            flt_7c8a90: 0.0,
            dword_7c8594: 0,
            flt_7c8598: 0.0,
            dword_7c8584: 0,
            dword_7c858c: 0,
            flt_7c85d0: 0.0,
            flt_7c85d4: 0.0,
            flt_7c857c: 0.0,
            dword_7c85dc: 0,
            dword_7c85d8: 0,
            flt_7c859c: 0.0,
            flt_7c85a0: 0.0,
            dword_8b1bbc: 0,
            dword_8b1bc0: 0,
            dword_8b1bc4: 0,
            dword_8b1bc8: 0,
            flt_7c8aac: 0.0,
            flt_7c8ab0: 0.0,
            byte_7c84c0_c6: [0; 7],
            sky_palette: [0; 17],
            dword_7c850c: 0,
            dword_7c84a0: 0,
            dword_7c8b64: 0,
            dword_7c84a4: 0,
            dword_7c8adc: [0; 16],
            flt_7c8b20: [0.0; 17],
            light_sun_x: 0.0,
            light_sun_y: 0.0,
            light_sun_z: 0.0,
        }
    }
}

/// `sub_4C9C30` (`0x004C9C30`): full update, returning the retail EAX (16).
///
/// `uninitialized_v12_16` is the never-written `v12[16]` stack slot consumed
/// by the final `j <= 16` scale loop. It only affects `flt_7C8B20[16]`.
pub fn sub_4c9c30_upgrade<H: Sub4c9c30Host + ?Sized>(
    state: &mut Sub4c9c30State,
    host: &mut H,
    uninitialized_v12_16: u16,
) -> i32 {
    // 0x004C9C44: dword_7C8A78 gates the six angle outputs.
    if state.dword_7c8a78 != 0 {
        let a = state.flt_7c8aa4;
        let b = state.flt_7c8aa8;
        // 0x004C9C51..0x004C9CE3 (x87 fcos/fsin followed by *3000.0).
        state.flt_7c8a7c = (retail_cos_turns(a) * SUB_4C9C30_ANGLE_SCALE) as f32;
        state.flt_7c8a80 = (retail_cos_turns(b) * SUB_4C9C30_ANGLE_SCALE) as f32;
        state.flt_7c8a84 = (retail_sin_turns(a) * SUB_4C9C30_ANGLE_SCALE) as f32;
        state.flt_7c8a88 = (retail_cos_turns(a) * SUB_4C9C30_ANGLE_SCALE) as f32;
        let shifted = (f64::from(b) + SUB_4C9C30_ANGLE_OFFSET) as f32;
        state.flt_7c8a8c = (retail_cos_turns(shifted) * SUB_4C9C30_ANGLE_SCALE) as f32;
        state.flt_7c8a90 = (retail_sin_turns(a) * SUB_4C9C30_ANGLE_SCALE) as f32;
    }

    // 0x004C9CE9..0x004C9CFC: reciprocal if dword_7C8594 != 0.
    if state.dword_7c8594 != 0 {
        state.flt_7c8598 = (1.0 / f64::from(state.dword_7c8594)) as f32;
    }
    // 0x004C9D02..0x004C9D10: signed min assign.
    if state.dword_7c8584 < state.dword_7c858c {
        state.dword_7c858c = state.dword_7c8584;
    }
    // 0x004C9D16..0x004C9D38: test with 0x7fffffff catches both zero signs.
    if state.flt_7c85d0.to_bits() & 0x7fff_ffff == 0 {
        state.flt_7c85d0 = 1.0;
    }
    if state.flt_7c85d4.to_bits() & 0x7fff_ffff == 0 {
        state.flt_7c85d4 = 1.0;
    }
    // 0x004C9D42..0x004C9D7D: wrap x into [0, 1] with f32 round trips, the
    // second test being the raw signed bit-pattern compare with 0x3f800000.
    let mut wrapped = state.flt_7c857c;
    while wrapped < 0.0 {
        wrapped += 1.0;
    }
    while (wrapped.to_bits() as i32) > 0x3f80_0000 {
        wrapped += SUB_4C9C30_WRAP_STEP;
    }
    state.flt_7c857c = wrapped;

    // 0x004C9D7F..0x004C9DCB: two f32 locals feed the final cos/sin pair.
    let v16 = (f64::from(state.dword_7c85dc) * SUB_4C9C30_DITHER_PER_UNIT) as f32;
    let v15 = (f64::from(state.dword_7c85d8) * SUB_4C9C30_DITHER_SCALE) as f32;
    state.flt_7c859c = (retail_cos_turns(v16) * f64::from(v15)) as f32;
    state.flt_7c85a0 = (retail_sin_turns(v16) * f64::from(v15)) as f32;

    // 0x004C9DD1..0x004C9E00: BC0 += BBC; BC4 += the new BC0; BC8 += new BC4.
    let dword_8b1bbc = state.dword_8b1bbc;
    let dword_8b1bc0 = state.dword_8b1bc0.wrapping_add(dword_8b1bbc);
    let dword_8b1bc4 = state.dword_8b1bc4.wrapping_add(dword_8b1bc0);
    let dword_8b1bc8 = state.dword_8b1bc8.wrapping_add(dword_8b1bc4);
    state.dword_8b1bc0 = dword_8b1bc0;
    state.dword_8b1bc4 = dword_8b1bc4;
    state.dword_8b1bc8 = dword_8b1bc8;

    // 0x004C9E06..0x004C9E2C: sub_546CB0(flt_7C8AAC) builds inverse-Y
    // rotation; sub_547270(y_matrix, -flt_7C8AB0) left-multiplies inverse-X
    // rotation; the three movsd instructions copy row 2 to light.sun_*.
    let y_matrix = retail_rotation_y_inverse(state.flt_7c8aac);
    let light_matrix = sub_547270_left_rotate_x_inverse(y_matrix, -state.flt_7c8ab0);
    state.light_sun_x = light_matrix[6];
    state.light_sun_y = light_matrix[7];
    state.light_sun_z = light_matrix[8];

    // 0x004C9E2D..0x004C9F8D: 8-step 16.16 fixed-point gradient. The byte at
    // +0 of each dword is byte_7C84C0, +1 is C1 and +2 is C2 (and C4..C6).
    // Accumulators stay non-negative for u8 endpoints, so Rust's integer
    // division by 65536 matches the retail sbb/sar truncation.
    let bytes = state.byte_7c84c0_c6;
    let mut acc_high = i64::from(bytes[2]) << 16;
    let mut acc_mid = i64::from(bytes[1]) << 16;
    let mut acc_low = i64::from(bytes[0]) << 16;
    let step_high = (i64::from(bytes[6]) - i64::from(bytes[2])) << 13;
    let step_mid = (i64::from(bytes[5]) - i64::from(bytes[1])) << 13;
    let step_low = (i64::from(bytes[4]) - i64::from(bytes[0])) << 13;
    for i in 0..8usize {
        let high = (acc_high / 0x1_0000) as u8;
        let mid = (acc_mid / 0x1_0000) as u8;
        let low = (acc_low / 0x1_0000) as u8;
        let packed = (u32::from(high) << 16) | (u32::from(mid) << 8) | u32::from(low);
        state.sky_palette[1 + i] = packed;
        state.sky_palette[16 - i] = packed;
        acc_high += step_high;
        acc_mid += step_mid;
        acc_low += step_low;
    }
    state.dword_7c850c = state.sky_palette[1];

    // 0x004C9F87..0x004C9FD8: dword_7C84A0 branch for dword_7C8B64.
    if state.dword_7c84a0 != 0 {
        state.dword_7c8b64 = 0;
    } else {
        state.dword_7c8b64 = 0xff00_0000 | (state.sky_palette[0] & 0x00ff_ffff);
    }

    // 0x004C9FDD: the one pre-loop sub_4F7340 call; return value unused.
    host.sub_4f7340();
    let mut max_height: i32 = 1;
    let mut v12 = [0i32; 17];
    v12[16] = i32::from(uninitialized_v12_16);
    for j in 0..16usize {
        // 0x004CA098: one sub_4F7340 call at the top of every iteration.
        host.sub_4f7340();
        let index = if state.dword_7c84a4 != 0 && j > 7 {
            ((15 - j) % 8) as u8
        } else {
            (j % 8) as u8
        };
        state.dword_7c8adc[j] = SUB_4C9C30_BAND_TABLE_BASE.wrapping_add(12 * u32::from(index));
        let record = host.band_record(index);
        let _word0 = record.word0; // stack v30: read at 0x004CA059 and unused
        v12[j] = i32::from(record.height);
        if v12[j] > max_height {
            max_height = v12[j];
        }
    }
    for j in 0..=16usize {
        // 0x004CA0CD: one sub_4F7340 call per scale iteration (17 calls).
        host.sub_4f7340();
        state.flt_7c8b20[j] = (f64::from(v12[j]) / f64::from(max_height)) as f32;
    }
    16
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAIRFINAL_PALETTE: [u32; 17] = [
        0x00a0_a0c8,
        0x00dc_dc64,
        0x00cd_cd6e,
        0x00be_be78,
        0x00af_af82,
        0x00a0_a08c,
        0x0091_9196,
        0x0082_82a0,
        0x0073_73aa,
        0x0073_73aa,
        0x0082_82a0,
        0x0091_9196,
        0x00a0_a08c,
        0x00af_af82,
        0x00be_be78,
        0x00cd_cd6e,
        0x00dc_dc64,
    ];

    const PAIRFINAL_RING: [u32; 16] = [
        0x00cd_cd6e,
        0x00be_be78,
        0x00af_af82,
        0x00a0_a08c,
        0x0091_9196,
        0x0082_82a0,
        0x0073_73aa,
        0x0073_73aa,
        0x0082_82a0,
        0x0091_9196,
        0x00a0_a08c,
        0x00af_af82,
        0x00be_be78,
        0x00cd_cd6e,
        0x00dc_dc64,
        0x00dc_dc64,
    ];

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Event {
        F7340,
        Read(u8),
    }

    struct TestHost {
        records: [Sub4c9c30BandRecord; 8],
        events: Vec<Event>,
    }

    impl TestHost {
        fn with_heights(heights: [u16; 8]) -> Self {
            let records = std::array::from_fn(|i| Sub4c9c30BandRecord {
                word0: 0xffff,
                height: heights[i],
            });
            Self {
                records,
                events: Vec::new(),
            }
        }

        fn calls(&self) -> usize {
            self.events
                .iter()
                .filter(|event| **event == Event::F7340)
                .count()
        }
    }

    impl Sub4c9c30Host for TestHost {
        fn sub_4f7340(&mut self) {
            self.events.push(Event::F7340);
        }

        fn band_record(&mut self, index: u8) -> Sub4c9c30BandRecord {
            self.events.push(Event::Read(index));
            self.records[index as usize]
        }
    }

    fn pairfinal_color_state() -> Sub4c9c30State {
        let mut state = Sub4c9c30State::default();
        // Little-endian bytes of hrzSunColor 0x00DCDC64 and
        // hrzOppositeSunColor 0x006464B4; byte C3 is unused.
        state.byte_7c84c0_c6 = [0x64, 0xdc, 0xdc, 0x00, 0xb4, 0x64, 0x64];
        state.sky_palette[0] = 0x00a0_a0c8;
        state.flt_7c8aac = 0.77;
        state.flt_7c8ab0 = 0.15;
        state
    }

    fn assert_close(actual: f32, expected: f32, tolerance: f32) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual {actual:?}, expected {expected:?}, tolerance {tolerance:?}"
        );
    }

    #[test]
    fn retail_align_upgrade73_sub_4c9c30_pairfinal_palette_ring_and_sun() {
        let mut state = pairfinal_color_state();
        let mut host = TestHost::with_heights([1; 8]);
        let ret = sub_4c9c30_upgrade(&mut state, &mut host, 2);

        assert_eq!(ret, 16);
        assert_eq!(state.sky_palette, PAIRFINAL_PALETTE);
        assert_eq!(state.dword_7c850c, PAIRFINAL_PALETTE[1]);
        let mut ring = [0u32; 16];
        ring[..15].copy_from_slice(&state.sky_palette[2..17]);
        ring[15] = state.dword_7c850c;
        assert_eq!(ring, PAIRFINAL_RING);
        assert_eq!(state.dword_7c8b64, 0xffa0_a0c8);
        assert_close(state.light_sun_x, -0.583_150_5, 1e-5);
        assert_close(state.light_sun_y, 0.809_017_0, 1e-5);
        assert_close(state.light_sun_z, 0.073_668_79, 1e-5);
        assert!(state.flt_7c8b20[..16].iter().all(|value| *value == 1.0));
        assert_eq!(state.flt_7c8b20[16], 2.0);
        assert_eq!(host.calls(), SUB_4C9C30_F7340_CALL_COUNT);
        assert_eq!(host.events[0], Event::F7340);
        assert_eq!(host.events[1], Event::F7340);
        assert_eq!(host.events[2], Event::Read(0));
        assert_eq!(host.events.last(), Some(&Event::F7340));
    }

    #[test]
    fn retail_align_upgrade73_sub_4c9c30_branch_gates_defaults_and_wrap() {
        // Branch-skipping state: 7C8A78=0, 7C8594=0, no clamp, nonzero
        // FLT_7C85D0/D4, in-range FLT_7C857C, and both "reverse" gates = 1.
        let mut state = Sub4c9c30State::default();
        state.flt_7c8a7c = 111.0;
        state.flt_7c8a80 = 112.0;
        state.flt_7c8a84 = 113.0;
        state.flt_7c8a88 = 114.0;
        state.flt_7c8a8c = 115.0;
        state.flt_7c8a90 = 116.0;
        state.flt_7c8598 = 222.0;
        state.dword_7c8584 = 4;
        state.dword_7c858c = 4;
        state.flt_7c85d0 = 2.0;
        state.flt_7c85d4 = -3.0;
        state.flt_7c857c = 0.25;
        state.dword_7c84a0 = 1;
        state.dword_7c84a4 = 1;
        let heights = [1, 2, 3, 4, 5, 6, 7, 8];
        let mut host = TestHost::with_heights(heights);
        let ret = sub_4c9c30_upgrade(&mut state, &mut host, 0);
        assert_eq!(ret, 16);
        assert_eq!(
            [
                state.flt_7c8a7c,
                state.flt_7c8a80,
                state.flt_7c8a84,
                state.flt_7c8a88,
                state.flt_7c8a8c,
                state.flt_7c8a90
            ],
            [111.0, 112.0, 113.0, 114.0, 115.0, 116.0]
        );
        assert_eq!(state.flt_7c8598, 222.0);
        assert_eq!(state.dword_7c858c, 4);
        assert_eq!(state.flt_7c85d0, 2.0);
        assert_eq!(state.flt_7c85d4, -3.0);
        assert_eq!(state.flt_7c857c, 0.25);
        assert_eq!(state.dword_7c8b64, 0);
        let expected_index = [0u32, 1, 2, 3, 4, 5, 6, 7, 7, 6, 5, 4, 3, 2, 1, 0];
        for j in 0..16 {
            assert_eq!(
                state.dword_7c8adc[j],
                SUB_4C9C30_BAND_TABLE_BASE + 12 * expected_index[j]
            );
            assert_eq!(
                state.flt_7c8b20[j],
                (f64::from(heights[expected_index[j] as usize]) / 8.0) as f32
            );
        }
        assert_eq!(state.flt_7c8b20[16], 0.0);

        // Active fixup state: aa4=0, aa8=0.5, reciprocal, clamp, both zero
        // signs, wrap of -1.25, nonzero dither inputs and prefix carry.
        let mut state = Sub4c9c30State::default();
        state.dword_7c8a78 = 1;
        state.flt_7c8aa4 = 0.0;
        state.flt_7c8aa8 = 0.5;
        state.dword_7c8594 = 2;
        state.dword_7c8584 = -3;
        state.dword_7c858c = 5;
        state.flt_7c85d0 = 0.0;
        state.flt_7c85d4 = -0.0;
        state.flt_7c857c = -1.25;
        state.dword_7c85dc = 45;
        state.dword_7c85d8 = 20_000;
        state.dword_8b1bbc = 1;
        state.dword_8b1bc0 = 2;
        state.dword_8b1bc4 = 3;
        state.dword_8b1bc8 = 4;
        state.flt_7c8aac = 0.25;
        state.flt_7c8ab0 = 0.25;
        let mut host = TestHost::with_heights([1; 8]);
        sub_4c9c30_upgrade(&mut state, &mut host, 0);
        assert_close(state.flt_7c8a7c, 3000.0, 1e-3);
        assert_close(state.flt_7c8a80, -3000.0, 1e-3);
        assert_close(state.flt_7c8a84, 0.0, 1e-3);
        assert_close(state.flt_7c8a88, 3000.0, 1e-3);
        assert_close(
            state.flt_7c8a8c,
            (retail_cos_turns(0.25) * SUB_4C9C30_ANGLE_SCALE) as f32,
            1e-3,
        );
        assert_close(state.flt_7c8a90, 0.0, 1e-3);
        assert_eq!(state.flt_7c8598, 0.5);
        assert_eq!(state.dword_7c858c, -3);
        assert_eq!(state.flt_7c85d0, 1.0);
        assert_eq!(state.flt_7c85d4, 1.0);
        assert_eq!(state.flt_7c857c, 0.75);
        assert_close(state.flt_7c859c, 0.424_264_07, 1e-5);
        assert_close(state.flt_7c85a0, 0.424_264_07, 1e-5);
        assert_eq!(state.dword_8b1bc0, 3);
        assert_eq!(state.dword_8b1bc4, 6);
        assert_eq!(state.dword_8b1bc8, 10);
        assert_eq!(state.dword_8b1bbc, 1);
        assert_close(state.light_sun_x, 0.0, 1e-5);
        assert_close(state.light_sun_y, 1.0, 1e-5);
        assert_close(state.light_sun_z, 0.0, 1e-5);
        assert_eq!(
            state.flt_7c8b20[..17].iter().filter(|v| **v == 1.0).count(),
            16
        );

        // Wrap loop from above 1.0 and the u32 carry wraparound.
        for (input, expected) in [(-2.5f32, 0.5f32), (3.25, 0.25), (1.0, 1.0), (0.0, 0.0)] {
            let mut state = Sub4c9c30State::default();
            state.flt_7c857c = input;
            state.dword_8b1bbc = 0xffff_ffff;
            state.dword_8b1bc0 = 1;
            state.dword_8b1bc4 = 2;
            state.dword_8b1bc8 = 3;
            let mut host = TestHost::with_heights([0; 8]);
            sub_4c9c30_upgrade(&mut state, &mut host, 0);
            assert_eq!(state.flt_7c857c, expected);
            assert_eq!(state.dword_8b1bc0, 0);
            assert_eq!(state.dword_8b1bc4, 2);
            assert_eq!(state.dword_8b1bc8, 5);
            assert!(state.flt_7c8b20[..17].iter().all(|value| *value == 0.0));
        }
    }

    #[test]
    fn retail_align_upgrade73_sub_4c9c30_band_scale_and_f7340_sequence() {
        let heights = [2u16, 4, 6, 8, 10, 12, 14, 16];
        let mut state = Sub4c9c30State::default();
        state.dword_7c84a4 = 0;
        let mut host = TestHost::with_heights(heights);
        let ret = sub_4c9c30_upgrade(&mut state, &mut host, 7);
        assert_eq!(ret, 16);
        let mut expected_events = vec![Event::F7340];
        for j in 0..16usize {
            expected_events.push(Event::F7340);
            expected_events.push(Event::Read((j % 8) as u8));
            assert_eq!(
                state.dword_7c8adc[j],
                SUB_4C9C30_BAND_TABLE_BASE + 12 * (j % 8) as u32
            );
            let expected = (f64::from(heights[j % 8]) / 16.0) as f32;
            assert_eq!(state.flt_7c8b20[j], expected);
        }
        expected_events.extend(std::iter::repeat(Event::F7340).take(17));
        assert_eq!(host.events, expected_events);
        assert_eq!(host.calls(), 34);
        assert_eq!(state.flt_7c8b20[16], (7.0f64 / 16.0) as f32);
    }

    #[test]
    fn retail_align_upgrade73_sub_4c9c30_sun_rotation_axes() {
        let cases = [
            (0.0f32, 0.0f32, [0.0f32, 0.0, 1.0]),
            (0.25, 0.0, [1.0, 0.0, 0.0]),
            (0.0, 0.25, [0.0, 1.0, 0.0]),
        ];
        for (theta, rho, expected) in cases {
            let mut state = Sub4c9c30State::default();
            state.flt_7c8aac = theta;
            state.flt_7c8ab0 = rho;
            let mut host = TestHost::with_heights([1; 8]);
            sub_4c9c30_upgrade(&mut state, &mut host, 0);
            assert_close(state.light_sun_x, expected[0], 1e-5);
            assert_close(state.light_sun_y, expected[1], 1e-5);
            assert_close(state.light_sun_z, expected[2], 1e-5);
        }
    }
}
