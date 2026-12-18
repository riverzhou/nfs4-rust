//! Retail 4.50 driver-input evaluators, aligned to decompiled functions.
//!
//! Provenance (IDA image base 0x00400000):
//! * `sub_466B00` — axis binding → u8 0..255 (`eval_axis_value`)
//! * `sub_466A70` — button binding → 0/255 (`eval_button_value`)
//! * `sub_466C00` — keyboard scan binding → 0/255, clears the pending-key latch
//! * `sub_4DF090` — active 15-entry binding table → 4-byte decoded input
//! * `sub_4DE9B0` — binding threshold selector formula (`binding_threshold`)
//!
//! The pairfinal dump has the active bindings at 0x81AAC0 (15 dwords for the
//! single-player case), DIJOYSTATE axis copies at 0x682BD4 (block stride 33
//! dwords), button bytes at 0x682BB4 (block stride 132), keyboard scan bytes
//! at 0x5C3AD0, and the decoded result at 0x81AC38. `input.json` exports all
//! of those values. The first call in `sub_4DF090` (`sub_4668E0`) only polls
//! devices into those arrays, so this module consumes already-polled state.

/// Decoded 4 bytes written by `sub_4DF090` at `0x81AC38 + 4*player`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DecodedInput {
    /// Signed steering, already `(right-left) >> 1`.
    pub steer: i8,
    /// Throttle request 0..255.
    pub throttle: u8,
    /// Brake request 0..255.
    pub brake: u8,
    /// Low nibble: selected gear 1..9; bit 4: handbrake; bit 5: secondary action.
    pub flags: u8,
}

impl DecodedInput {
    pub const fn to_bytes(self) -> [u8; 4] {
        [self.steer as u8, self.throttle, self.brake, self.flags]
    }
}

/// Binding kind in the low byte: 1 axis, 2 button, 3 POV, 4 keyboard, 5 menu.
pub const BINDING_AXIS: u32 = 1;
pub const BINDING_BUTTON: u32 = 2;
pub const BINDING_POV: u32 = 3;
pub const BINDING_KEYBOARD: u32 = 4;
pub const BINDING_MENU: u32 = 5;

/// `sub_466B00`: axis binding → 0..255.
///
/// `binding` packs device `>>28`, axis in bits 24..27, low threshold in
/// bits 8..15 and high threshold in bits 16..23. `axis_states` is the
/// contiguous `dword_682BD4` array (33 dwords per device, eight live axes
/// copied at `state+80`); the raw axis is shifted right by 8.
pub fn eval_axis_value(binding: u32, axis_states: &[i32]) -> u8 {
    let device = (binding >> 28) as usize;
    let axis = ((binding >> 24) & 0xF) as usize;
    let Some(&raw_state) = axis_states.get(device * 33 + axis) else {
        return 0;
    };
    let state = raw_state >> 8;
    let low = ((binding >> 8) & 0xFF) as i32;
    let high = ((binding >> 16) & 0xFF) as i32;

    if high < low {
        if state < high {
            return 0;
        }
        if state > low {
            return 255;
        }
        if high != 0 {
            return (2 * (state - high)) as u8;
        }
        return state as u8;
    }
    if high <= low {
        return 0;
    }
    if state < low {
        return 255;
    }
    if state > high {
        return 0;
    }
    if high == 255 {
        return (255 - state) as u8;
    }
    (2 * (high - state)) as u8
}

/// `sub_466A70`: a pressed DirectInput button evaluates to 255, otherwise 0.
///
/// `button_states` is the contiguous `byte_682BB4` array (132 bytes per
/// device); for the active pairfinal table the native index reduces to
/// `button = (binding >> 8) & 0xFF`.
pub fn eval_button_value(binding: u32, button_states: &[u8]) -> u8 {
    let device = (binding >> 28) as usize;
    let button = (binding.wrapping_shl(4) >> 12) as usize;
    match button_states.get(device * 132 + button) {
        Some(0) | None => 0,
        Some(_) => 255,
    }
}

/// `sub_466C00`: keyboard scan code in byte 1 → 255, clearing the latch
/// (`byte_5C3B07`) on a hit. The latch is represented by `key_event_pending`.
pub fn eval_keyboard_value(
    binding: u32,
    keyboard_scan: &[u8; 128],
    key_event_pending: &mut bool,
) -> u8 {
    let scan = ((binding >> 8) & 0xFF) as usize;
    if keyboard_scan[scan] == 0 {
        0
    } else {
        *key_event_pending = false;
        255
    }
}

/// The active 15-entry retail table only uses axis, button and keyboard
/// bindings; POV (`sub_466AB0`) and menu (`sub_466A20`) evaluators are not
/// ported yet, so they return `None` instead of being silently treated as 0.
pub fn evaluate_driver_binding(
    binding: u32,
    axis_states: &[i32],
    button_states: &[u8],
    keyboard_scan: &[u8; 128],
    key_event_pending: &mut bool,
) -> Option<u8> {
    match binding & 0xFF {
        BINDING_AXIS => Some(eval_axis_value(binding, axis_states)),
        BINDING_BUTTON => Some(eval_button_value(binding, button_states)),
        BINDING_KEYBOARD => Some(eval_keyboard_value(
            binding,
            keyboard_scan,
            key_event_pending,
        )),
        _ => None,
    }
}

/// `sub_4DF090` driver-input part: consume 15 active bindings and produce the
/// 4-byte decoded result. This mirrors slots 0/1 → steer, 2 → throttle,
/// 3 → brake, 4/5 → flags bits 0x10/0x20, 6..14 → selected gear 1..9.
/// The later 32-menu-binding scan in the original function is intentionally
/// not part of this pure driver decoder.
pub fn decode_driver_input(
    active: &[u32; 15],
    axis_states: &[i32],
    button_states: &[u8],
    keyboard_scan: &[u8; 128],
    key_event_pending: &mut bool,
) -> Option<DecodedInput> {
    let mut v = [0u8; 15];
    for (i, value) in v.iter_mut().enumerate() {
        *value = evaluate_driver_binding(
            active[i],
            axis_states,
            button_states,
            keyboard_scan,
            key_event_pending,
        )?;
    }
    let steer = ((i32::from(v[1]) - i32::from(v[0])) >> 1) as i8;
    let mut flags = 0u8;
    if active[4] & 0xFF != 0 && v[4] != 0 {
        flags |= 0x10;
    }
    if active[5] & 0xFF != 0 && v[5] != 0 {
        flags |= 0x20;
    }
    let mut gear = 0u8;
    for slot in 6..15 {
        if active[slot] & 0xFF != 0 && v[slot] != 0 {
            gear = (slot - 5) as u8; // slots 6..14 → 1..9, last hit wins
        }
    }
    Some(DecodedInput {
        steer,
        throttle: v[2],
        brake: v[3],
        flags: flags | gear,
    })
}

/// `sub_4DE9B0`: selected threshold slot (0..9) → byte-offset-like value
/// `((selector == 0 ? 9 : selector - 1) << 8) + 516`. pairfinal selectors
/// [1,2,3] produce [516,772,1028] at 0x81AB40/44/48.
pub const fn binding_threshold(selector: u32) -> u32 {
    let index = if selector == 0 { 9 } else { selector - 1 };
    (index << 8) + 516
}

/// `sub_4E0330`: selector 1 uses the second (two-player) binding table,
/// everything else uses the first table.
pub fn select_binding_table<'a>(
    selector: u32,
    single: &'a [u32; 19],
    second: &'a [u32; 19],
) -> &'a [u32; 19] {
    if selector == 1 {
        second
    } else {
        single
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairfinal_active_bindings_decode_to_four_zero_bytes() {
        let active = [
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
        ];
        let axes = [32767i32; 8];
        let buttons = [0u8; 132];
        let keyboard = [0u8; 128];
        let mut pending = true;
        let decoded =
            decode_driver_input(&active, &axes, &buttons, &keyboard, &mut pending).unwrap();
        assert_eq!(decoded, DecodedInput::default());
        assert_eq!(decoded.to_bytes(), [0, 0, 0, 0]);
        assert!(pending);
    }

    #[test]
    fn axis_evaluator_matches_both_ranges_and_centre() {
        let mut axes = vec![0i32; 66];
        // 0x7f0001: low=0 high=127 → full scale at axis 0, zero at centre.
        axes[0] = 0;
        assert_eq!(eval_axis_value(0x007F_0001, &axes), 254);
        axes[0] = 32767;
        assert_eq!(eval_axis_value(0x007F_0001, &axes), 0);
        axes[0] = 65535;
        assert_eq!(eval_axis_value(0x007F_0001, &axes), 0);
        // 0x80ff01: low=255 high=128 → zero at centre, full scale at 255.
        axes[0] = 0;
        assert_eq!(eval_axis_value(0x0080_FF01, &axes), 0);
        axes[0] = 32767;
        assert_eq!(eval_axis_value(0x0080_FF01, &axes), 0);
        axes[0] = 65535;
        assert_eq!(eval_axis_value(0x0080_FF01, &axes), 254);
        // axis index is bits 24..27 and device is bits 28..31.
        axes[33 + 1] = 0;
        assert_eq!(eval_axis_value(0x117F_0001, &axes), 254);
    }

    #[test]
    fn button_and_keyboard_evaluators_match_dump_layout() {
        let mut buttons = [0u8; 132];
        assert_eq!(eval_button_value(0x0000_0002, &buttons), 0);
        buttons[0] = 1;
        assert_eq!(eval_button_value(0x0000_0002, &buttons), 255);
        assert_eq!(eval_button_value(0x0000_0402, &buttons), 0);
        buttons[4] = 1;
        assert_eq!(eval_button_value(0x0000_0402, &buttons), 255);

        let mut keyboard = [0u8; 128];
        let mut pending = true;
        assert_eq!(eval_keyboard_value(0x4A00_2404, &keyboard, &mut pending), 0);
        assert!(pending);
        keyboard[0x24] = 1;
        assert_eq!(
            eval_keyboard_value(0x4A00_2404, &keyboard, &mut pending),
            255
        );
        assert!(!pending);
    }

    #[test]
    fn decoded_driver_input_handles_steer_throttle_brake_and_flags() {
        let active = [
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
        ];
        let mut axes = [0i32; 8];
        axes[0] = 65535; // 0x80ff01 (slot 1) = 254; slot 0 = 0 → steer 127
        axes[1] = 0; // slot 2 (0x017f0001) = 254 → throttle
        let mut buttons = [0u8; 132];
        buttons[0] = 1; // slot 4 → handbrake bit 0x10
        buttons[4] = 1; // slot 5 → bit 0x20
        let mut keyboard = [0u8; 128];
        keyboard[0x31] = 1; // slot 6 → gear 1
        let mut pending = true;
        let d = decode_driver_input(&active, &axes, &buttons, &keyboard, &mut pending).unwrap();
        assert_eq!(d.steer, 127);
        assert_eq!(d.throttle, 254);
        assert_eq!(d.brake, 0);
        assert_eq!(d.flags, 0x20 | 0x10 | 1);
        assert!(!pending);
    }

    #[test]
    fn threshold_and_table_selection_match_dump() {
        assert_eq!(
            [
                binding_threshold(1),
                binding_threshold(2),
                binding_threshold(3)
            ],
            [516, 772, 1028]
        );
        assert_eq!(binding_threshold(0), 2820);
        let a = [11u32; 19];
        let b = [22u32; 19];
        assert_eq!(select_binding_table(0, &a, &b), &a);
        assert_eq!(select_binding_table(1, &a, &b), &b);
    }
}
