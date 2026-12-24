//! Hundred-and-eleventh small batch: three float-pair run-length symbol decoders.

/// `sub_57BD00`: add 12582912.0 to each pair's first float; emit symbols until
/// the low20 bits enter (0x7FFF,0xF8000), then 0/0xFF. Returns consumed float index.
pub fn sub_57bd00(a1: usize, arr: &mut [f32], out: &mut [u8]) -> usize {
    let end = 2 * a1;
    let mut i = 0usize;
    let mut o = 0usize;
    while i < end {
        loop {
            arr[i] = (f64::from(arr[i]) + 12_582_912.0) as f32;
            let v6 = arr[i].to_bits() & 0x000F_FFFF;
            i += 2;
            if v6 > 0x7FFF && v6 < 0xF8000 {
                out[o] = if v6 >= 0x80000 { 0 } else { 0xFF };
                o += 1;
                break;
            }
            out[o] = (((v6 >> 8) & 0xFF) as u8).wrapping_add(0x80);
            o += 1;
            if i >= end {
                return i;
            }
        }
    }
    i
}
/// `sub_57C1C0`: same add filter but outputs u16 mantissas (0x8000/0x7FFF at break).
pub fn sub_57c1c0(a1: usize, arr: &mut [f32], out: &mut [u16]) -> usize {
    let end = 2 * a1;
    let mut i = 0usize;
    let mut o = 0usize;
    while i < end {
        loop {
            arr[i] = (f64::from(arr[i]) + 12_582_912.0) as f32;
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
/// `sub_57C0D0`: first float = (a+b)/512 + 12582912; low20-bit filter with
/// lower thresholds 0x7F/0xFFF80; symbols v6+0x80 or break 0/0xFF.
pub fn sub_57c0d0(a1: usize, arr: &mut [f32], out: &mut [u8]) -> usize {
    let end = 2 * a1;
    let mut i = 0usize;
    let mut o = 0usize;
    while i < end {
        loop {
            let sum = f64::from(arr[i]) + f64::from(arr[i + 1]);
            arr[i] = (sum * 0.001953125 + 12_582_912.0) as f32;
            let v6 = arr[i].to_bits() & 0x000F_FFFF;
            i += 2;
            if v6 > 0x7F && v6 < 0xFFF80 {
                out[o] = if v6 >= 0x80000 { 0 } else { 0xFF };
                o += 1;
                break;
            }
            out[o] = ((v6 & 0xFF) as u8).wrapping_add(0x80);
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
    fn float_pair_symbol_decoders_match_decompile() {
        let mut arr = [0.0f32, 0.0, 1.0, 0.0, 32768.0, 0.0, -1.0, 0.0];
        let mut out = [0u8; 8];
        assert_eq!(sub_57bd00(4, &mut arr, &mut out), 8);
        assert_eq!(&out[..4], &[128, 128, 255, 127]);
        assert_eq!(arr[0], 12_582_912.0);
        assert_eq!(arr[6], 12_582_911.0);
        let mut arr = [0.0f32, 0.0, 1.0, 0.0, 32768.0, 0.0, -1.0, 0.0];
        let mut out = [0u16; 8];
        assert_eq!(sub_57c1c0(4, &mut arr, &mut out), 8);
        assert_eq!(&out[..4], &[0, 1, 0x7FFF, 0xFFFF]);
        let mut arr = [0.0f32, 0.0, 512.0, 0.0, 1024.0, 0.0, 65536.0, 0.0];
        let mut out = [0u8; 8];
        assert_eq!(sub_57c0d0(4, &mut arr, &mut out), 8);
        assert_eq!(&out[..4], &[128, 129, 130, 255]);
        assert_eq!(arr[6], 12_583_040.0);
    }
}
