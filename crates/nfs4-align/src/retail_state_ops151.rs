//! Hundred-and-fifty-first small batch: 8 geometry/state/OS-result wrappers.

/// `sub_41D860`: d=current_angle(stored212) wrap: angle_diff(sub_4F3C90)-stored;
/// if >512 subtract1024; if <-512 add1024.
pub fn sub_41d860(current_angle: i32, stored_field212: i32) -> i32 {
    let mut v2 = current_angle.wrapping_sub(stored_field212);
    if v2 > 512 {
        v2 -= 1024;
    }
    if v2 < -512 {
        v2 += 1024;
    }
    v2
}
/// `sub_40CA40`: scan i<count: if obj field504 has bit0 or bit0x20 and
/// sub_40C9E0 matches → return object handle, else0.
pub fn sub_40ca40(fields504: &[u8], matches: &[bool], objs: &[u32], count: usize) -> u32 {
    for i in 0..count {
        if (fields504[i] & 1 != 0 || fields504[i] & 0x20 != 0) && matches[i] {
            return objs[i];
        }
    }
    0
}
/// `sub_491A00`: scan from start while active[i]!=0, invoke cb_present[i] (record
/// index); finally call sub_4917A0 → clear byte_729454.
pub fn sub_491a00(
    start: i16,
    active: &[bool],
    cb_present: &[bool],
    called: &mut Vec<i32>,
    byte_729454: &mut u8,
) {
    let mut i = i32::from(start);
    while active[i as usize] {
        if cb_present[i as usize] {
            called.push(i);
        }
        i += 1;
    }
    *byte_729454 = 0;
}
/// `sub_56FE70`: WSAStartup result nonzero→0; else maxudp nonzero→maxudp else0x2000.
pub fn sub_56fe70(wsa_result: i32, maxudp: u16) -> u16 {
    if wsa_result != 0 {
        0
    } else if maxudp != 0 {
        maxudp
    } else {
        0x2000
    }
}
/// `sub_4CD600`: v4=float(sub_547600); v3=float(v4*0.25*0.0003333333333333333);
/// calls sub_5471E0(v3) (result ignored); field4=v3*100f32+100f32; return a1.
pub fn sub_4cd600(v4: f32, field4: &mut f32) -> f32 {
    let v3 = (f64::from(v4)
        * f64::from_bits(0x3FD0_0000_0000_0000)
        * f64::from_bits(0x3F35_D867_C3EC_E2A5)) as f32;
    let _ = nfs4_engine::retail_math::retail_cos_turns(v3);
    let v = v3 * f32::from_bits(0x42C8_0000) + f32::from_bits(0x42C8_0000);
    *field4 = v;
    v
}
/// `sub_45B1A0`: v5,v6 are float sub_547600 results; v7 third double result.
/// v3=v6*0.5*v6*field32; v2=0.5*v5*v5; return f32(v7*v2+v3).
pub fn sub_45b1a0(v5: f32, v6: f32, v7: f64, field32: f32) -> f32 {
    let half = f64::from_bits(0x3FE0_0000_0000_0000);
    let v3 = f64::from(v6) * half * f64::from(v6) * f64::from(field32);
    let v2 = half * f64::from(v5) * f64::from(v5);
    (v7 * v2 + v3) as f32
}
/// `sub_560530`: attrs==−1→errno_nt; (a2&2)!=0 and attrs&1→errno_dos; else0.
pub fn sub_560530(attrs: i32, a2: u8, errno_nt: i32, errno_dos: i32) -> i32 {
    if attrs == -1 {
        return errno_nt;
    }
    if (a2 & 2) != 0 && (attrs & 1) != 0 {
        return errno_dos;
    }
    0
}
/// `sub_5467A0`: v1=dword5C397C or100; timeout=1000*a1/v1; return
/// (timeout, supplied SleepEx result) — original only returns SleepEx result.
pub fn sub_5467a0(a1: i32, dword_5c397c: i32, sleep_result: i32) -> (i32, i32) {
    let v1 = if dword_5c397c == 0 { 100 } else { dword_5c397c };
    (1000i32.wrapping_mul(a1) / v1, sleep_result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angle_wrap_and_object_selection_match_decompile() {
        assert_eq!(sub_41d860(100, 20), 80);
        assert_eq!(sub_41d860(600, 0), -424);
        assert_eq!(sub_41d860(-600, 0), 424);
        let fields = [1u8, 0, 0x20, 0x20];
        let matches = [false, true, true, false];
        let objs = [11u32, 22, 33, 44];
        assert_eq!(sub_40ca40(&fields, &matches, &objs, 4), 33);
        assert_eq!(sub_40ca40(&fields, &matches, &objs, 2), 0);
        let active = [false, true, true, false];
        let cbp = [true, false, true, true];
        let mut called = Vec::new();
        let mut flag = 7u8;
        sub_491a00(1, &active, &cbp, &mut called, &mut flag);
        assert_eq!(called, [2]);
        assert_eq!(flag, 0);
        let mut called = Vec::new();
        let mut flag = 7u8;
        sub_491a00(0, &active, &cbp, &mut called, &mut flag);
        assert!(called.is_empty());
        assert_eq!(flag, 0);
    }

    #[test]
    fn float_formulas_and_os_status_gates_match_decompile() {
        assert_eq!(sub_56fe70(5, 1234), 0);
        assert_eq!(sub_56fe70(0, 1234), 1234);
        assert_eq!(sub_56fe70(0, 0), 0x2000);
        let mut f4 = 0f32;
        let r = sub_4cd600(0.0, &mut f4);
        assert_eq!((r, f4), (100.0, 100.0));
        let mut f4 = 0f32;
        let r = sub_4cd600(1200.0, &mut f4);
        assert!((r - 110.0).abs() < 1e-3);
        assert_eq!(r, f4);
        assert_eq!(sub_45b1a0(2.0, 3.0, 4.0, 5.0), 30.5);
        assert_eq!(sub_560530(-1, 0, 22, 33), 22);
        assert_eq!(sub_560530(3, 2, 22, 33), 33);
        assert_eq!(sub_560530(2, 2, 22, 33), 0);
        assert_eq!(sub_560530(1, 2, 22, 33), 33);
        assert_eq!(sub_5467a0(2, 100, 7), (20, 7));
        assert_eq!(sub_5467a0(2, 0, 5), (20, 5));
    }
}
