//! Pure helper slice of retail 4.50 `sub_4FEB60` input smoothing.
//!
//! The full function also handles gears, events, handbrake and audio hooks; the
//! helpers here cover the verified throttle/brake/steering branches and the
//! final float outputs. Constants are read from the pairfinal module image:
//! `flt_59BBF8=0.003921568859368563`, `flt_59BBFC=0.0078125`, throttle step 16
//! at racer+1100→+1104. Steering uses the per-car step at `racer+1140` +0x1F4
//! (same-sign follow) and +0x1F8 (return-to-zero); callers pass those values.

/// Exact pairfinal bits `0x3b808081`.
pub const THROTTLE_SCALE: f32 = 0.003_921_568_859_368_563;
/// Exact pairfinal bits `0x3c000000` (1/128).
pub const STEERING_SCALE: f32 = 0.007_812_5;
/// `v57 = 16` for the throttle request→input approach in `sub_4FEB60`.
pub const THROTTLE_STEP: u8 = 16;

/// Byte approach used by the throttle branch of `sub_4FEB60`: move `current`
/// toward `target` by at most `step`, never overshooting.
pub fn approach_u8(current: u8, target: u8, step: u8) -> u8 {
    if target >= current {
        current.saturating_add((target - current).min(step))
    } else {
        current.saturating_sub((current - target).min(step))
    }
}

/// Integer steering approach from `sub_4FEB60`:
/// * same sign (or current zero): step by `step_follow` toward target, no
///   overshoot;
/// * target and current have opposite signs or target is zero: first use
///   `step_return` toward zero. The decompiled branch uses +0x1F8 for this path.
pub fn approach_steering(current: i32, target: i32, step_follow: i32, step_return: i32) -> i32 {
    let same_sign_path = (target < 0 || current >= 0) && (target > 0 || current <= 0);
    let step = if same_sign_path {
        step_follow
    } else {
        step_return
    };
    if same_sign_path {
        if target >= current {
            current.saturating_add((target - current).min(step))
        } else {
            current.saturating_sub((current - target).min(step))
        }
    } else if current > 0 {
        current - current.min(step)
    } else if current < 0 {
        current + (-current).min(step)
    } else {
        0
    }
}

/// `sub_4FEB60` output at racer+1352: `abs(smoothed_steering + 1) / 128`.
pub fn steering_magnitude(smoothed_steering: i32) -> f32 {
    (smoothed_steering + 1).abs() as f32 * STEERING_SCALE
}

/// `sub_4FEB60` output at racer+1360: `min(1, throttle_input * flt_59BBF8)`.
pub fn throttle_amount(throttle_input: u8) -> f32 {
    (f32::from(throttle_input) * THROTTLE_SCALE).min(1.0)
}

/// `sub_4FEB60` output at racer+1356: `min(1, brake_input * flt_59BBF8)`.
pub fn brake_amount(brake_input: u8) -> f32 {
    (f32::from(brake_input) * THROTTLE_SCALE).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_scales_match_pairfinal_and_gstate_values() {
        assert_eq!(steering_magnitude(0).to_bits(), 0x3c00_0000);
        assert_eq!(steering_magnitude(-1), 0.0);
        assert_eq!(steering_magnitude(127), 1.0);
        assert_eq!(throttle_amount(0), 0.0);
        assert_eq!(throttle_amount(255), 1.0);
        assert_eq!(brake_amount(0), 0.0);
        assert_eq!(brake_amount(255), 1.0);
        assert_eq!(THROTTLE_SCALE.to_bits(), 0x3b80_8081);
        assert_eq!(STEERING_SCALE.to_bits(), 0x3c00_0000);
    }

    #[test]
    fn throttle_request_reaches_255_in_sixteen_ticks_without_overshoot() {
        let mut v = 0u8;
        for _ in 0..16 {
            v = approach_u8(v, 255, THROTTLE_STEP);
        }
        assert_eq!(v, 255);
        assert_eq!(approach_u8(0, 5, 16), 5);
        assert_eq!(approach_u8(250, 240, 16), 240);
        assert_eq!(approach_u8(10, 20, 0), 10);
    }

    #[test]
    fn steering_follow_and_return_branches_match_decompile() {
        // Same-sign follow uses step_follow and never overshoots.
        assert_eq!(approach_steering(0, 10, 16, 4), 10);
        assert_eq!(approach_steering(5, 10, 3, 4), 8);
        assert_eq!(approach_steering(-5, -10, 3, 4), -8);
        // Target zero or opposite sign first returns toward zero using step_return.
        assert_eq!(approach_steering(10, 0, 3, 4), 6);
        assert_eq!(approach_steering(10, -10, 3, 4), 6);
        assert_eq!(approach_steering(-10, 10, 3, 4), -6);
        assert_eq!(approach_steering(2, -10, 3, 4), 0);
        assert_eq!(approach_steering(-2, 10, 3, 4), 0);
        assert_eq!(approach_steering(0, 0, 16, 4), 0);
    }
}
