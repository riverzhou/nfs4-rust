//! Hundred-and-forty-seventh small batch: 13 dump-constant float/state and integer helpers.

/// `sub_4534F0`: v2=float(sub_451C30); v2<0.33→0; v2<0.67→1; else2.
pub fn sub_4534f0(v2: f32) -> i32 {
    let v = f64::from(v2);
    if v < f64::from_bits(0x3FD5_1EB8_51EB_851F) {
        0
    } else if v < f64::from_bits(0x3FE5_70A3_D70A_3D71) {
        1
    } else {
        2
    }
}
/// `sub_4217C0`: v2=sub_5474D8 derived u32; rem=v2%divisor stored to 5CEBB8,
/// 5CEBBC=0; return quotient.
pub fn sub_4217c0(
    v2: u32,
    dword_7c4cec: u32,
    dword_5cebb8: &mut u32,
    dword_5cebbc: &mut u32,
) -> u32 {
    let v4 = v2 % dword_7c4cec;
    *dword_5cebb8 = v4;
    *dword_5cebbc = 0;
    v2 / dword_7c4cec
}
/// `sub_486CE0`: v=double(sub_4BC7E0); global=return=trunc(v*100.0).
pub fn sub_486ce0(v: f64, dword_7c470c: &mut i32) -> i32 {
    let r = (v * 100.0f64) as i32;
    *dword_7c470c = r;
    r
}
/// `sub_486D10`: same with output dword_7C4708.
pub fn sub_486d10(v: f64, dword_7c4708: &mut i32) -> i32 {
    let r = (v * 100.0f64) as i32;
    *dword_7c4708 = r;
    r
}
/// `sub_486D40`: same with output dword_7C4710.
pub fn sub_486d40(v: f64, dword_7c4710: &mut i32) -> i32 {
    let r = (v * 100.0f64) as i32;
    *dword_7c4710 = r;
    r
}
/// `sub_470430`: if enabled(dword_729284==0): v=f64(float sub_4BC7E0)*127.0,
/// global=trunc(v).
pub fn sub_470430(enabled: bool, v3: f32, dword_7c3cf0: &mut i32) {
    if enabled {
        *dword_7c3cf0 = (f64::from(v3) * 127.0) as i32;
    }
}
/// `sub_470470`: same always, output dword_7C3CFC.
pub fn sub_470470(v3: f32, dword_7c3cfc: &mut i32) {
    *dword_7c3cfc = (f64::from(v3) * 127.0) as i32;
}
/// `sub_470560`: same always, output dword_7C3D08.
pub fn sub_470560(v3: f32, dword_7c3d08: &mut i32) {
    *dword_7c3d08 = (f64::from(v3) * 127.0) as i32;
}
/// `sub_487B20`: v1=float(v+0.75); if bits(v1)!=*d760 update d760 and d4f4.
pub fn sub_487b20(v: f64, dword_7c3d60: &mut u32, dword_7274f4: &mut u32) {
    let bits = ((v + 0.75f64) as f32).to_bits();
    if bits != *dword_7c3d60 {
        *dword_7c3d60 = bits;
        *dword_7274f4 = bits;
    }
}
/// `sub_48D8B0`: selector=dword_7C4BEC; if1 choose first else second; write
/// float(v*3.0+1.0) at field18; returns true for first choice.
pub fn sub_48d8b0(dword_7c4bec: i32, v: f64, field18: &mut f32) -> bool {
    let first = dword_7c4bec == 1;
    *field18 = (v * 3.0 + 1.0) as f32;
    first
}
/// `sub_5464B0`: wait result v5; if 0<=v5<a1 return handles[v5], else0.
pub fn sub_5464b0(a1: i32, handles: &[u32], wait_result: i32) -> u32 {
    if wait_result >= 0 && wait_result < a1 {
        handles[wait_result as usize]
    } else {
        0
    }
}
/// `sub_4A6160`: copy fields6/7/49/48 into20/19/22/21, add callback v4 to21, return0.
pub fn sub_4a6160(a1: &mut [u32; 50], v4: i32) -> i32 {
    a1[20] = a1[6];
    a1[19] = a1[7];
    a1[22] = a1[49];
    a1[21] = a1[48].wrapping_add(v4 as u32);
    0
}
/// `sub_4A8020`: callback outputs v5,v4; copy6→20,7→19; set21=v5,22=v4; return0.
pub fn sub_4a8020(a1: &mut [u32; 23], v5: u32, v4: u32) -> i32 {
    a1[20] = a1[6];
    a1[19] = a1[7];
    a1[21] = v5;
    a1[22] = v4;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_and_fraction_helpers_match_decompile() {
        assert_eq!(sub_4534f0(0.32), 0);
        assert_eq!(sub_4534f0(0.33), 1);
        assert_eq!(sub_4534f0(0.66), 1);
        assert_eq!(sub_4534f0(0.67), 2);
        let (mut rem, mut hi) = (9u32, 9u32);
        assert_eq!(sub_4217c0(100, 7, &mut rem, &mut hi), 14);
        assert_eq!((rem, hi), (2, 0));
        let (mut g1, mut g2, mut g3) = (0i32, 0i32, 0i32);
        assert_eq!(sub_486ce0(2.5, &mut g1), 250);
        assert_eq!(sub_486d10(-1.25, &mut g2), -125);
        assert_eq!(sub_486d40(0.07, &mut g3), 7);
        assert_eq!((g1, g2, g3), (250, -125, 7));
    }

    #[test]
    fn gated_scaled_state_and_field_copies_match_decompile() {
        let mut g = 9i32;
        sub_470430(false, 2.5, &mut g);
        assert_eq!(g, 9);
        sub_470430(true, 2.5, &mut g);
        assert_eq!(g, 317);
        let mut g = 0i32;
        sub_470470(-2.5, &mut g);
        assert_eq!(g, -317);
        sub_470560(1.0, &mut g);
        assert_eq!(g, 127);
        let (mut d760, mut d4f4) = (0u32, 0u32);
        sub_487b20(1.0, &mut d760, &mut d4f4);
        assert_eq!((d760, d4f4), (1.75f32.to_bits(), 1.75f32.to_bits()));
        d4f4 = 9;
        sub_487b20(1.0, &mut d760, &mut d4f4);
        assert_eq!(d4f4, 9);
        let mut f18 = 0f32;
        assert!(sub_48d8b0(1, 2.0, &mut f18));
        assert_eq!(f18, 7.0);
        assert!(!sub_48d8b0(0, 2.0, &mut f18));
        assert_eq!(f18, 7.0);
        assert_eq!(sub_5464b0(3, &[11, 22, 33], 1), 22);
        assert_eq!(sub_5464b0(3, &[11, 22, 33], 3), 0);
        assert_eq!(sub_5464b0(3, &[11, 22, 33], -1), 0);
        let mut arr = [9u32; 50];
        arr[6] = 6;
        arr[7] = 7;
        arr[48] = 48;
        arr[49] = 49;
        assert_eq!(sub_4a6160(&mut arr, 5), 0);
        assert_eq!((arr[19], arr[20], arr[21], arr[22]), (7, 6, 53, 49));
        assert_eq!(arr[0], 9);
        let mut b = [9u32; 23];
        b[6] = 6;
        b[7] = 7;
        assert_eq!(sub_4a8020(&mut b, 55, 66), 0);
        assert_eq!((b[19], b[20], b[21], b[22]), (7, 6, 55, 66));
        assert_eq!(b[0], 9);
    }
}
