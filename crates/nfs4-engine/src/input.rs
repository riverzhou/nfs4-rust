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
    if keyboard_scan.get(scan).copied().unwrap_or(0) == 0 {
        0
    } else {
        *key_event_pending = false;
        255
    }
}

/// `sub_54CE50`: return the raw pressed flag for a keyboard scan code.
pub fn keyboard_scan_value(keyboard_scan: &[u8; 128], scan: usize) -> u8 {
    keyboard_scan.get(scan).copied().unwrap_or(0)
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

/// `sub_466C40`: menu-binding evaluator. In the active pairfinal menu table
/// only zero, button (0x102) and keyboard-scan entries occur. Keyboard entries
/// also accept the polled stick bits (`dword_682B80`) for arrows/cursor keys.
pub fn evaluate_menu_binding(
    binding: u32,
    axis_states: &[i32],
    button_states: &[u8],
    keyboard_scan: &[u8; 128],
    stick_bits: u32,
) -> Option<u8> {
    match binding & 0xFF {
        BINDING_KEYBOARD => {
            let scan = ((binding.wrapping_shl(8)) >> 16) as usize;
            let key_hit = keyboard_scan.get(scan).copied().unwrap_or(0) != 0;
            let stick_hit = stick_bits != 0
                && ((scan == 75 && stick_bits & 0x04 != 0)
                    || (scan == 77 && stick_bits & 0x08 != 0)
                    || (scan == 72 && stick_bits & 0x01 != 0)
                    || (scan == 80 && stick_bits & 0x02 != 0)
                    || (scan == 28 && stick_bits & 0x10 != 0));
            Some(if key_hit || stick_hit { 255 } else { 0 })
        }
        BINDING_AXIS => Some(if eval_axis_value(binding, axis_states) > 128 {
            255
        } else {
            0
        }),
        BINDING_BUTTON => Some(eval_button_value(binding, button_states)),
        _ => None,
    }
}

/// `sub_4DF090` tail: scan 32 menu bindings and build the 32-bit mask. The
/// mask is shifted right every iteration, so binding 0 ends in bit 0 and
/// binding 31 starts at bit 31.
pub fn decode_menu_mask(
    menu_bindings: &[u32; 32],
    axis_states: &[i32],
    button_states: &[u8],
    keyboard_scan: &[u8; 128],
    stick_bits: u32,
) -> Option<u32> {
    let mut mask = 0u32;
    for &binding in menu_bindings {
        mask >>= 1;
        if binding & 0xFF != 0
            && evaluate_menu_binding(
                binding,
                axis_states,
                button_states,
                keyboard_scan,
                stick_bits,
            )? != 0
        {
            mask |= 0x8000_0000;
        }
    }
    Some(mask)
}

/// `sub_4DF090` tail ring index: `(low_byte(cursor) + 1) & 31` before the
/// global cursor dword is incremented.
pub const fn menu_ring_index(cursor: u32) -> u32 {
    ((cursor as u8).wrapping_add(1) & 0x1F) as u32
}

/// Store a menu mask into the 32-entry ring at `menu_ring_index(cursor)` and
/// increment the cursor. Pairfinal cursor 0x123 → index 4, cursor 0x124.
pub fn store_menu_mask(ring: &mut [u32; 32], cursor: &mut u32, mask: u32) -> u32 {
    let index = menu_ring_index(*cursor);
    ring[index as usize] = mask;
    *cursor = cursor.wrapping_add(1);
    index
}

/// `sub_4DF4B0`: when the decoded shift-selector nibble is 3, zero falls back
/// to first gear; selector 4 maps first gear back to zero and clamps >1 to 1.
/// All other values pass through unchanged.
pub fn gear_request_fallback(current: u8, shift_selector: u8) -> u8 {
    match shift_selector & 0x0F {
        3 if current == 0 => 1,
        4 if current == 1 => 0,
        4 if current > 1 => 1,
        _ => current,
    }
}

/// `sub_4DF460`: selector 3 steps upward while below `limit - 1`; selector 4
/// steps downward while above zero; otherwise unchanged.
pub fn gear_request_step(current: u8, limit: u8, shift_selector: u8) -> u8 {
    match shift_selector & 0x0F {
        3 if limit > 0 && current < limit - 1 => current + 1,
        4 if current != 0 => current - 1,
        _ => current,
    }
}

/// Pure request-side effects of `sub_460A90` on a Racer (fields at +1100,
/// +1101, +1120, +1109, +1110, +1114/+1115 and +1132..+1134).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RequestedControls {
    pub throttle_request: u8,
    pub brake_request: u8,
    pub requested_steering: i32,
    pub handbrake: bool,
    pub action_bit5: bool,
    pub gear6_flag: bool,
    pub gear1_flag: bool,
    pub gear7_flag: bool,
    pub gear8_flag: bool,
    pub gear9_flag: bool,
    pub gear2_selected: bool,
    /// `sub_460A90` increments the +1524 cycle counter only for gear nibble 5.
    pub gear5_cycle_after: Option<u8>,
}

/// `sub_460A90` request mapping (without the dynamic gear fallback/step call,
/// external event handlers or `sub_40C5F0`). `throttle_lookup` is the 256-byte
/// table at 0x81A9C0 (identity in pairfinal); `cycle_counter` is racer+1524.
pub fn requested_controls(
    decoded: DecodedInput,
    throttle_lookup: &[u8; 256],
    cycle_counter: u32,
) -> RequestedControls {
    let flags = decoded.flags;
    let gear = flags & 0x0F;
    RequestedControls {
        throttle_request: throttle_lookup[decoded.throttle as usize],
        brake_request: decoded.brake,
        requested_steering: i32::from(decoded.steer),
        handbrake: flags & 0x10 != 0,
        action_bit5: flags & 0x20 != 0,
        gear6_flag: gear == 6,
        gear1_flag: gear == 1,
        gear7_flag: gear == 7,
        gear8_flag: gear == 8,
        gear9_flag: gear == 9,
        gear2_selected: gear == 2,
        gear5_cycle_after: (gear == 5).then(|| ((cycle_counter + 1) % 3) as u8),
    }
}

/// Side effect of `sub_466A20`: append a DirectInput device id to the
/// two-entry list (`byte_6833C8`) if not already present. The original returns
/// an id when found or a slot pointer when appended; its only caller ignores
/// that return value and uses this list solely through subsequent scans.
pub fn register_device_id(device_ids: &mut Vec<u32>, device: u32) {
    if !device_ids.contains(&device) {
        device_ids.push(device);
    }
}

/// `sub_4DF780(slot, raw)`: write one active binding slot; if its low-byte
/// kind is neither 0 nor keyboard(4), register `raw >> 28` as a device id.
/// pairfinal's active table only has device 0 bindings plus keyboard kind 4,
/// so writing all 15 entries leaves the device list `[0]` (sentinel `-1` is
/// represented by the Vec end).
pub fn store_active_binding(
    active: &mut [u32; 15],
    slot: usize,
    raw: u32,
    device_ids: &mut Vec<u32>,
) {
    active[slot] = raw;
    let kind = raw & 0xFF;
    if kind != 0 && kind != BINDING_KEYBOARD {
        register_device_id(device_ids, raw >> 28);
    }
}

/// Model of the per-player 128-entry input ring at `byte_8554D0` / used flags
/// `dword_8564D0` / writer cursor `dword_8574D4` (single-player mode-0 empty
/// slot branch of `sub_5211F0`, plus the cache clear done by `sub_521520`).
/// Only the writer/reader mechanics are modeled; replay/network branches and
/// global frame counters remain outside this helper (partial `sub_5211F0`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriverInputRing {
    pub ring: [[u32; 128]; 2],
    pub used: [[bool; 128]; 2],
    pub write_index: [u32; 2],
}

impl DriverInputRing {
    pub fn new(write_index: [u32; 2]) -> Self {
        Self {
            ring: [[0; 128]; 2],
            used: [[false; 128]; 2],
            write_index,
        }
    }

    /// `sub_5211F0` mode-0 empty-slot path: store 4 bytes at
    /// `write_index & 0x7f`, mark used and advance the cursor.
    pub fn record(&mut self, player: usize, value: u32) -> bool {
        if player >= 2 {
            return false;
        }
        let index = (self.write_index[player] & 0x7F) as usize;
        if self.used[player][index] {
            return false;
        }
        self.ring[player][index] = value;
        self.used[player][index] = true;
        self.write_index[player] = self.write_index[player].wrapping_add(1);
        true
    }

    /// `sub_521520`: copy ring[player][idx & 0x7f] to the per-racer cache and
    /// clear the consumed used flags for the active players.
    pub fn read_at(&mut self, index: u32, active_players: usize) -> [u32; 2] {
        let idx = (index & 0x7F) as usize;
        let mut out = [0u32; 2];
        for p in 0..active_players.min(2) {
            out[p] = self.ring[p][idx];
            self.used[p][idx] = false;
        }
        out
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

    #[test]
    fn pairfinal_menu_bindings_produce_zero_mask_and_ring_slot_4() {
        let menu = [
            0x0,
            0x104,
            0x204,
            0x304,
            0x404,
            0x0,
            0x0,
            0x5804,
            0x5704,
            0x3D04,
            0x0,
            0x4104,
            0x3F04,
            0x4004,
            0x0F04,
            0x4E04,
            0x4A04,
            0x0,
            0x4304,
            0x0,
            0x4404,
            0x4204,
            0x4200_3004,
            0x102,
            0x0,
            0x0,
            0x2C00_3304,
            0x0,
            0x2E00_3404,
            0x0,
            0x0,
            0x0,
        ];
        let axes = [32767i32; 8];
        let buttons = [0u8; 132];
        let keyboard = [0u8; 128];
        assert_eq!(
            decode_menu_mask(&menu, &axes, &buttons, &keyboard, 0),
            Some(0)
        );
        assert_eq!(menu_ring_index(0x123), 4);
        let mut ring = [0u32; 32];
        let mut cursor = 0x123;
        assert_eq!(store_menu_mask(&mut ring, &mut cursor, 0), 4);
        assert_eq!(cursor, 0x124);
        assert!(ring.iter().all(|&v| v == 0));
    }

    #[test]
    fn menu_keyboard_and_stick_bits_match_sub_466c40() {
        let axes = [32767i32; 8];
        let buttons = [0u8; 132];
        let mut keyboard = [0u8; 128];
        let k_binding = 0x0000_4B04; // keyboard scan 0x4B ('K')
        let mut menu = [0u32; 32];
        menu[0] = k_binding;
        assert_eq!(
            decode_menu_mask(&menu, &axes, &buttons, &keyboard, 0),
            Some(0)
        );
        assert_eq!(
            evaluate_menu_binding(k_binding, &axes, &buttons, &keyboard, 0x04),
            Some(255)
        );
        assert_eq!(
            decode_menu_mask(&menu, &axes, &buttons, &keyboard, 0x04),
            Some(1)
        );
        keyboard[0x4B] = 1;
        assert_eq!(
            evaluate_menu_binding(k_binding, &axes, &buttons, &keyboard, 0),
            Some(255)
        );
        // keyboard table entries can also carry high bits (e.g. 0x42003004):
        // the original scan index is bits 8..23: 0x30 here.
        let high_bits = 0x4200_3004;
        let mut kb2 = [0u8; 128];
        kb2[0x30] = 1;
        assert_eq!(
            evaluate_menu_binding(high_bits, &axes, &buttons, &kb2, 0),
            Some(255)
        );
    }

    #[test]
    fn gear_request_helpers_match_shift_selector_branches() {
        assert_eq!(gear_request_fallback(0, 3), 1);
        assert_eq!(gear_request_fallback(0, 4), 0);
        assert_eq!(gear_request_fallback(1, 4), 0);
        assert_eq!(gear_request_fallback(4, 4), 1);
        assert_eq!(gear_request_fallback(4, 0), 4);
        // `a2 - 1` is the highest normal index in selector 3 mode.
        assert_eq!(gear_request_step(2, 5, 3), 3);
        assert_eq!(gear_request_step(3, 5, 3), 4);
        assert_eq!(gear_request_step(0, 5, 3), 1);
        assert_eq!(gear_request_step(4, 5, 4), 3);
        assert_eq!(gear_request_step(0, 5, 4), 0);
        assert_eq!(gear_request_step(4, 5, 0), 4);
    }

    #[test]
    fn sub_460a90_request_mapping_covers_pairfinal_zero_and_flag_cases() {
        let identity: [u8; 256] = std::array::from_fn(|i| i as u8);
        let zero = requested_controls(DecodedInput::default(), &identity, 0);
        assert_eq!(zero.throttle_request, 0); // pairfinal 0x81A9C0 identity table
        assert_eq!(zero.brake_request, 0);
        assert_eq!(zero.requested_steering, 0);
        assert!(!zero.handbrake && !zero.action_bit5 && !zero.gear2_selected);
        assert_eq!(zero.gear5_cycle_after, None);

        let lookup = [7u8; 256];
        let d = DecodedInput {
            steer: -5,
            throttle: 42,
            brake: 9,
            flags: 0x10 | 0x20 | 6,
        };
        let r = requested_controls(d, &lookup, 0);
        assert_eq!(r.throttle_request, 7);
        assert_eq!(r.brake_request, 9);
        assert_eq!(r.requested_steering, -5);
        assert!(r.handbrake && r.action_bit5 && r.gear6_flag);
        assert!(!r.gear1_flag && !r.gear7_flag && !r.gear8_flag && !r.gear9_flag);
        let r2 = requested_controls(
            DecodedInput {
                throttle: 42,
                flags: 0x5,
                ..DecodedInput::default()
            },
            &lookup,
            2,
        );
        assert_eq!(r2.gear5_cycle_after, Some(0));
        assert!(
            requested_controls(
                DecodedInput {
                    throttle: 42,
                    flags: 0x2,
                    ..Default::default()
                },
                &lookup,
                0
            )
            .gear2_selected
        );
    }

    #[test]
    fn active_binding_store_matches_pairfinal_device_list() {
        let expected = [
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
        let mut active = [0u32; 15];
        let mut devices = vec![];
        for (slot, raw) in expected.into_iter().enumerate() {
            store_active_binding(&mut active, slot, raw, &mut devices);
        }
        assert_eq!(active, expected);
        // pairfinal device list bytes 00 ff: only device 0 before sentinel -1.
        assert_eq!(devices, [0]);

        store_active_binding(&mut active, 0, 0x5000_0002, &mut devices);
        assert_eq!(devices, [0, 5]);
        store_active_binding(&mut active, 0, 0x4000_0004, &mut devices);
        assert_eq!(devices, [0, 5]); // keyboard kind 4 never registers a device
    }

    #[test]
    fn nonzero_live_scan_0x11_sets_gear7_and_matches_inputlive2_dump() {
        // inputlive2.full.bin / inputlive2.mfs.gstate frame 1618: holding
        // scan 0x11 gives 0x81AC38 = 00 00 00 07 and cache[0] = 0x07000000.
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
        let mut keyboard = [0u8; 128];
        keyboard[0x11] = 1;
        let mut pending = true;
        let decoded =
            decode_driver_input(&active, &axes, &buttons, &keyboard, &mut pending).unwrap();
        assert_eq!(
            decoded,
            DecodedInput {
                steer: 0,
                throttle: 0,
                brake: 0,
                flags: 0x07
            }
        );
        assert_eq!(decoded.to_bytes(), [0, 0, 0, 0x07]);
        assert!(!pending);
        let identity: [u8; 256] = std::array::from_fn(|i| i as u8);
        let r = requested_controls(decoded, &identity, 0);
        assert!(r.gear7_flag);
        assert!(!r.gear1_flag && !r.gear6_flag && !r.gear8_flag && !r.gear9_flag);
    }

    #[test]
    fn keyboard_scan_query_matches_pairfinal_zero_and_inputlive2_0x11() {
        let zero = [0u8; 128];
        assert_eq!(keyboard_scan_value(&zero, 0x11), 0);
        let mut live = [0u8; 128];
        live[0x11] = 1;
        assert_eq!(keyboard_scan_value(&live, 0x11), 1);
        assert_eq!(keyboard_scan_value(&live, 0x24), 0);
    }


    #[test]
    fn out_of_range_keyboard_scan_codes_are_safe() {
        let mut scan = [0u8; 128];
        scan[5] = 1;
        assert_eq!(keyboard_scan_value(&scan, 0x80), 0);
        assert_eq!(keyboard_scan_value(&scan, usize::MAX), 0);
        let mut pending = true;
        assert_eq!(eval_keyboard_value(0x8000, &scan, &mut pending), 0);
        assert!(pending);
        assert_eq!(eval_keyboard_value(0x0500, &scan, &mut pending), 255);
        assert!(!pending);
    }

    #[test]
    fn inputlive2_ring_has_72_repeated_flags7_entries_at_9_through_80() {
        // inputlive2 full dump: write_index=337, ring[9..=80]=0x07000000,
        // used flags all 0, cache[player0]=0x07000000.
        let mut ring = DriverInputRing::new([265, 0]);
        for _ in 0..72 {
            assert!(ring.record(0, 0x0700_0000));
        }
        assert_eq!(ring.write_index[0], 337);
        for i in 9..=80 {
            assert_eq!(ring.ring[0][i], 0x0700_0000);
            assert!(ring.used[0][i]);
        }
        assert_eq!(ring.ring[0][8], 0);
        assert_eq!(ring.ring[0][81], 0);
        let mut last = 0;
        for i in 9..=80 {
            let cache = ring.read_at(i as u32, 1);
            assert_eq!(cache[0], 0x0700_0000);
            assert!(!ring.used[0][i]);
            last = cache[0];
        }
        assert_eq!(last, 0x0700_0000);
        assert!(ring.used[0].iter().all(|v| !*v));
        assert!(ring.record(0, 1));
        assert_eq!(ring.ring[0][81], 1); // next cursor wraps to index 81
    }
}
