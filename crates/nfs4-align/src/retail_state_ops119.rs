//! Hundred-and-nineteenth small batch: rounded four-lane 16-bit interpolation.

/// `sub_506620`: for each of four signed16 lanes:
/// out = (((65536-a4)*a1 + 0x8000)>>16) + ((a4*a2 + 0x8000)>>16), stored u16.
/// Return value is the second term for the last lane.
pub fn sub_506620(a1: &[u8; 8], a2: &[u8; 8], a4: i32, out: &mut [u16; 4]) -> i32 {
    let mut last = 0i32;
    for k in 0..4 {
        let x1 = i64::from(i16::from_le_bytes([a1[2 * k], a1[2 * k + 1]]));
        let x2 = i64::from(i16::from_le_bytes([a2[2 * k], a2[2 * k + 1]]));
        let t1 = (i64::from(65536 - a4) * x1 + 0x8000) >> 16;
        last = ((i64::from(a4) * x2 + 0x8000) >> 16) as i32;
        out[k] = (t1 + i64::from(last)) as u16;
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(v: [i16; 4]) -> [u8; 8] {
        let mut b = [0u8; 8];
        for i in 0..4 {
            b[2 * i..2 * i + 2].copy_from_slice(&v[i].to_le_bytes());
        }
        b
    }

    #[test]
    fn rounded_four_lane_interpolation_matches_decompile() {
        let a1 = words([100, -200, 300, -400]);
        let a2 = words([1000, -2000, 3000, -4000]);
        let mut out = [0u16; 4];
        assert_eq!(sub_506620(&a1, &a2, 32768, &mut out), -2000);
        assert_eq!(out, [550, 64436, 1650, 63336]);
        let a1 = words([1, 2, 3, 4]);
        let a2 = words([1, 2, 3, 4]);
        assert_eq!(sub_506620(&a1, &a2, 0, &mut out), 0);
        assert_eq!(out, [1, 2, 3, 4]);
    }
}
