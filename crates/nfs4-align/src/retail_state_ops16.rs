//! Sixteenth small batch: field clears, global toggles, forecast gate, color loop.

/// `sub_4056E0`: clear result[162], [166..=175], [204]; return caller object.
pub fn sub_4056e0(result: &mut [u32]) {
    result[162] = 0;
    for i in 166..=175 {
        result[i] = 0;
    }
    result[204] = 0;
}
/// `sub_4103E0`: if pointer at a1+1460 is non-null set *p=2, p[2]=853B5C+640.
pub fn sub_4103e0(ptr: Option<&mut [u32; 3]>, d853b5c: u32) {
    if let Some(p) = ptr {
        p[0] = 2;
        p[2] = d853b5c.wrapping_add(640);
    }
}
/// `sub_410B10`: set field2052=1101065801, toggle its high byte 0x80 by two gates.
pub fn sub_410b10(field2052: &mut u32, d7c4cf0: u32, byte1449: u8) {
    *field2052 = 1_101_065_801;
    if d7c4cf0 != 0 {
        *field2052 ^= 0x8000_0000;
    }
    if byte1449 & 2 != 0 {
        *field2052 ^= 0x8000_0000;
    }
}
/// `sub_417570`: abs(field2036)<0.4470300078392029 and |signed field2042>>16|<2,
/// or field684==3.
pub fn sub_417570(field2036: f32, field2042: u32, field684: u32) -> bool {
    let v4 = if field2036 <= 0.0 {
        -field2036
    } else {
        field2036
    };
    if (v4 as f64) < 0.447_030_007_839_202_9 {
        let mut v1 = (field2042 as i32) >> 16;
        if v1 <= 0 {
            v1 = -v1;
        }
        if v1 < 2 {
            return true;
        }
    }
    field684 == 3
}
/// `sub_432480`: each packed RGB dword becomes average gray replicated in RGB + alpha FF.
pub fn sub_432480(a1: usize, pixels: &mut [u32]) -> usize {
    for i in 0..a1 {
        let p = pixels[i];
        let avg = (p & 0xFF) + ((p >> 8) & 0xFF) + ((p >> 16) & 0xFF);
        let v7 = avg / 3;
        pixels[i] = v7 | (v7 << 8) | (v7 << 16) | 0xFF00_0000;
    }
    a1
}
#[derive(Debug, Default, PartialEq)]
pub struct ProjectionClampState {
    pub g38: f32,
    pub g30: f32,
    pub g34: f32,
    pub g3c: f32,
    pub d64f1b4: u32,
    pub g40: f32,
}
/// `sub_4337D0`: projection depth-range clamp; return a3.
#[allow(clippy::too_many_arguments)]
pub fn sub_4337d0(
    state: &mut ProjectionClampState,
    a1_100: f32,
    a1_104: f32,
    a1_108: f32,
    a2: f32,
    a1_120: u32,
    a1_124: u32,
    a3: i32,
) -> i32 {
    state.g38 = a1_100;
    state.g30 = a1_104 * a2;
    let mut g34 = a1_108 * a2;
    let v5 = state.g30 + 1.0;
    if g34 > v5 {
        // keep
    } else {
        g34 = v5;
    }
    state.g34 = g34;
    state.g3c = 1.0 / (g34 - state.g30);
    state.d64f1b4 = a1_120;
    state.g40 = if a1_124 != 0 { -1.0 } else { 1.0 };
    a3
}
/// `sub_4392D0`: a1==a2 or a2 in table[378*a1+370..+378].
pub fn sub_4392d0(a1: usize, a2: u32, table: &[u32]) -> bool {
    if a1 as u32 == a2 {
        return true;
    }
    for i in 0..8 {
        if table[378 * a1 + 370 + i] == a2 {
            return true;
        }
    }
    false
}
/// `sub_439350`: initialize dwords of an 80-byte record.
pub fn sub_439350(a1: u32, a2: &mut [u32; 20]) {
    a2[0] = a1;
    a2[1] = a1 >> 3;
    for i in [17usize, 5, 6, 7, 8, 15, 16, 18, 19] {
        a2[i] = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_clears_toggle_and_forecast_gate_match_decompile() {
        let mut r = vec![7u32; 205];
        sub_4056e0(&mut r);
        assert_eq!(r[162], 0);
        assert_eq!(r[166], 0);
        assert_eq!(r[175], 0);
        assert_eq!(r[176], 7);
        assert_eq!(r[204], 0);
        let mut p = [9u32; 3];
        sub_4103e0(Some(&mut p), 1000);
        assert_eq!(p, [2, 9, 1640]);
        let p = [9u32; 3];
        sub_4103e0(None, 1000);
        assert_eq!(p, [9, 9, 9]);
        let mut f = 0u32;
        sub_410b10(&mut f, 0, 0);
        assert_eq!(f, 1_101_065_801);
        let mut f = 0u32;
        sub_410b10(&mut f, 1, 0);
        assert_eq!(f, 1_101_065_801 ^ 0x8000_0000);
        let mut f = 0u32;
        sub_410b10(&mut f, 0, 2);
        assert_eq!(f, 1_101_065_801 ^ 0x8000_0000);
        let mut f = 0u32;
        sub_410b10(&mut f, 1, 2);
        assert_eq!(f, 1_101_065_801);
        assert!(sub_417570(0.1, 0, 0));
        assert!(!sub_417570(0.1, 2 << 16, 0));
        assert!(sub_417570(0.5, 0, 3));
        assert!(!sub_417570(0.5, 0, 0));
        assert!(sub_417570(0.1, ((-1i32) << 16) as u32, 0));
    }

    #[test]
    fn grayscale_loop_projection_clamp_and_struct_init_match_decompile() {
        let mut px = [0x00112233u32, 0x00FF00FF];
        assert_eq!(sub_432480(2, &mut px), 2);
        // RGB(0x33,0x22,0x11) avg=34=0x22 -> FF222222
        assert_eq!(px[0], 0xFF22_2222);
        // RGB(FF,00,FF) avg=510/3=170=0xAA -> FFAAAAAA
        assert_eq!(px[1], 0xFFAA_AAAA);
        let mut s = ProjectionClampState::default();
        assert_eq!(sub_4337d0(&mut s, 1.0, 2.0, 3.0, 4.0, 55, 0, 77), 77);
        assert_eq!(s.g38, 1.0);
        assert_eq!(s.g30, 8.0);
        assert_eq!(s.g34, 12.0); // 3*4=12 > 1+8=9
        assert_eq!(s.g3c, 1.0 / 4.0);
        assert_eq!(s.d64f1b4, 55);
        assert_eq!(s.g40, 1.0);
        let mut s = ProjectionClampState::default();
        assert_eq!(sub_4337d0(&mut s, 0.0, 2.0, 3.0, 1.0, 0, 1, 0), 0);
        assert_eq!(s.g34, 3.0); // 2*1+1=3 >= 3*1
        assert_eq!(s.g40, -1.0);
        let mut table = vec![0u32; 378 * 2];
        table[378 + 370 + 7] = 0x1234;
        assert!(sub_4392d0(1, 0x1234, &table));
        assert!(sub_4392d0(5, 5, &table));
        assert!(!sub_4392d0(1, 0x5555, &table));
        let mut rec = [9u32; 20];
        sub_439350(0x100, &mut rec);
        assert_eq!((rec[0], rec[1]), (0x100, 0x20));
        for i in [17usize, 5, 6, 7, 8, 15, 16, 18, 19] {
            assert_eq!(rec[i], 0);
        }
        assert_eq!(rec[2], 9);
    }
}
