//! Hundred-and-twelfth small batch: averaged float-pair symbol decoder.

/// `sub_565D00`: first float = (a+b)*0.5 + 12582912.0; low20 bits v6; emit u16
/// until v6 in (0x7FFF,0xF8000), then 0x8000 if≥0x80000 else0x7FFF.
/// Returns consumed float index (original pointer result).
pub fn sub_565d00(a1: usize, arr: &mut [f32], out: &mut [u16]) -> usize {
    let end = 2 * a1;
    let mut i = 0usize;
    let mut o = 0usize;
    while i < end {
        loop {
            let sum = f64::from(arr[i]) + f64::from(arr[i + 1]);
            arr[i] = (sum * 0.5 + 12_582_912.0) as f32;
            let v6 = arr[i].to_bits() & 0x000F_FFFF;
            i += 2;
            if v6 > 0x7FFF && v6 < 0xF8000 {
                out[o] = if v6 >= 0x80000 { 0x8000 } else { 0x7FFF };
                o += 1;
                break;
            }
            out[o] = v6 as u16;
            o += 1;
            if i >= end {
                return i;
            }
        }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averaged_float_pair_symbols_match_decompile() {
        let mut arr = [
            0.0f32, 0.0, 2.0, 0.0, 65536.0, 0.0, 131072.0, 0.0, 1048576.0, 0.0,
        ];
        let mut out = [0u16; 8];
        assert_eq!(sub_565d00(5, &mut arr, &mut out), 10);
        assert_eq!(&out[..5], &[0, 1, 0x7FFF, 0x7FFF, 0x8000]);
        assert_eq!(arr[0], 12_582_912.0);
    }
}
