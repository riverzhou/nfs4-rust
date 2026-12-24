//! Seventeenth small batch: record fields, slot allocator, time phases and key codes.

pub fn sub_45ed90(result: &mut [u32; 59]) {
    result[6] = 200;
    result[7] = 64;
    result[50] = 440;
    result[51] = 380;
    result[53] = 200;
    result[54] = 64;
    result[56] = 207;
    result[55] = 415;
    result[57] = 29;
    result[58] = 29;
}
/// `sub_463C10`: choose two layout presets by dword_682108+88 == 1.
pub fn sub_463c10(g682108_88: u32, a1: &mut [u32; 23]) -> i32 {
    if g682108_88 == 1 {
        a1[19] = 0;
        a1[20] = 0;
        a1[21] = 640;
        a1[22] = 480;
    } else {
        a1[19] = 50;
        a1[20] = 0;
        a1[21] = 1;
        a1[22] = 1;
    }
    0
}
/// `sub_463DB0`: allocate first empty slot i<10 in three stride-3 tables.
pub fn sub_463db0(
    a1: u32,
    a2: u32,
    active: &mut [u32; 30],
    field10: &mut [u32; 30],
    field14: &mut [u32; 30],
) -> i32 {
    for i in 0..10 {
        if active[3 * i] == 0 {
            active[3 * i] = 1;
            field10[3 * i] = a1;
            field14[3 * i] = a2;
            return 0;
        }
    }
    -1
}
/// `sub_475870`: reverse all four bytes of the dword in place; return result.
pub fn sub_475870(a: u32) -> u32 {
    a.swap_bytes()
}
/// `sub_476E60`: count of byte_68BFD8[4*i] != 0xFF among 200 entries.
pub fn sub_476e60(bytes: &[i8; 800]) -> i32 {
    let mut v2 = 0;
    for i in 0..200 {
        if bytes[4 * i] != -1 {
            v2 += 1;
        }
    }
    v2
}
/// `sub_479F10`: fill 16 slot entries conditionally.
pub fn sub_479f10(
    d7c471c: u32,
    word68c450: &mut [u16; 16],
    word5b37ec: &mut [u16; 16],
    d5b380c: &mut [u32; 16],
) -> i32 {
    for i in 0..16usize {
        if i >= d7c471c as usize {
            word5b37ec[i] = 0;
        } else {
            word68c450[i] = i as u16 + 2465;
            word5b37ec[i] = 1;
            d5b380c[i] = -15_041_429i32 as u32;
        }
    }
    15
}
/// `sub_47C200`: non-null, non-empty, at least one non-space byte.
pub fn sub_47c200(a1: Option<&str>) -> i32 {
    let Some(s) = a1 else { return 0 };
    if s.is_empty() {
        return 0;
    }
    i32::from(s.bytes().any(|b| b != 32))
}
/// `sub_481F00`: key-code classifier gated by byte_726D08.
pub fn sub_481f00(byte726d08: u8, a1: u16) -> i32 {
    if byte726d08 != 0 {
        if a1 < 0x1B {
            return i32::from(a1 == 13);
        } else if a1 <= 0x1B {
            return 3;
        } else if a1 == 32 {
            return 2;
        }
    }
    0
}
/// Results (dword state, word/byte return) of sub_482030 / sub_482070.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DrawInitState {
    pub d726bfc: u32,
    pub d726c00: u32,
    pub d726c14: u32,
    pub byte726c10: u8,
    pub d726c9c0: u32,
    pub d726c04: u32,
    pub d726c0c: u32,
    pub d726c08: u32,
}
/// `sub_482030`: init path with mode 6; returns (1<<8)|(u8)a2.
pub fn sub_482030(a1: u32, a2: u32, st: &mut DrawInitState) -> i16 {
    st.d726bfc = a1;
    st.d726c00 = a2;
    st.d726c9c0 = 0;
    st.d726c14 = 6;
    st.byte726c10 = 1;
    ((1u16 << 8) | (a2 as u16 & 0xFF)) as i16
}
/// `sub_482070`: init path with mode 7; returns (1<<8)|(u8)a3.
pub fn sub_482070(a1: u32, a2: u32, a3: u32, st: &mut DrawInitState) -> i16 {
    st.d726c04 = a1;
    st.d726c0c = a2;
    st.d726c08 = a3;
    st.d726c9c0 = 0;
    st.d726c14 = 7;
    st.byte726c10 = 1;
    ((1u16 << 8) | (a3 as u16 & 0xFF)) as i16
}
/// `sub_4831A0` / `sub_4AB5B0`: phase advance by8 mod512 when now>=next;
/// next=now+5-(now-next0)%5; return result.
pub fn phase_advance(now: u32, next: &mut u32, phase: &mut u32) -> u32 {
    if now >= *next {
        *phase = (phase.wrapping_add(8)) % 512;
        let result = now
            .wrapping_add(5)
            .wrapping_sub(now.wrapping_sub(*next) % 5);
        *next = result;
        result
    } else {
        now
    }
}
pub fn sub_4831a0(now: u32, next: &mut u32, phase: &mut u32) -> u32 {
    phase_advance(now, next, phase)
}
pub fn sub_4ab5b0(now: u32, next: &mut u32, phase: &mut u32) -> u32 {
    phase_advance(now, next, phase)
}
/// `sub_4B7CF0`: when now!=field220, field212=clamp(field212+16,0..255); return==255.
pub fn sub_4b7cf0(now: u32, field212: &mut i32, field220: &mut u32) -> bool {
    if now != *field220 {
        let mut v1 = *field212 + 16;
        if v1 >= 0 {
            if v1 > 255 {
                v1 = 255;
            }
        } else {
            v1 = 0;
        }
        *field212 = v1;
        *field220 = now;
    }
    *field212 == 255
}
/// `sub_4B7D70`: same with field212-16.
pub fn sub_4b7d70(now: u32, field212: &mut i32, field220: &mut u32) -> bool {
    if now != *field220 {
        let mut v1 = *field212 - 16;
        if v1 >= 0 {
            if v1 > 255 {
                v1 = 255;
            }
        } else {
            v1 = 0;
        }
        *field212 = v1;
        *field220 = now;
    }
    *field212 == 255
}
/// `sub_4A4470`: count i in 0..=2 where low7 of both arrays ==0x7F.
pub fn sub_4a4470(a: &[u32; 3], b: &[u32; 3]) -> i32 {
    let mut v2 = 0;
    for i in 0..=2 {
        if a[i] & 0x7F == 0x7F && b[i] & 0x7F == 0x7F {
            v2 += 1;
        }
    }
    v2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_layouts_and_slot_alloc_match_decompile() {
        let mut r = [0u32; 59];
        sub_45ed90(&mut r);
        assert_eq!(
            (r[6], r[7], r[50], r[51], r[53], r[54], r[55], r[56], r[57], r[58]),
            (200, 64, 440, 380, 200, 64, 415, 207, 29, 29)
        );
        let mut a = [0u32; 23];
        assert_eq!(sub_463c10(1, &mut a), 0);
        assert_eq!((a[19], a[20], a[21], a[22]), (0, 0, 640, 480));
        assert_eq!(sub_463c10(0, &mut a), 0);
        assert_eq!((a[19], a[20], a[21], a[22]), (50, 0, 1, 1));
        let mut act = [1u32; 30];
        act[6] = 0;
        let (mut f10, mut f14) = ([0u32; 30], [0u32; 30]);
        assert_eq!(sub_463db0(7, 8, &mut act, &mut f10, &mut f14), 0);
        assert_eq!((act[6], f10[6], f14[6]), (1, 7, 8));
        for i in 0..10 {
            act[3 * i] = 1;
        }
        assert_eq!(sub_463db0(7, 8, &mut act, &mut f10, &mut f14), -1);
        assert_eq!(sub_475870(0x1122_3344), 0x4433_2211);
        let mut bytes = [-1i8; 800];
        bytes[0] = 0;
        bytes[4] = 1;
        assert_eq!(sub_476e60(&bytes), 2);
        let (mut w450, mut w7ec, mut d80c) = ([0u16; 16], [0u16; 16], [0u32; 16]);
        assert_eq!(sub_479f10(3, &mut w450, &mut w7ec, &mut d80c), 15);
        assert_eq!((w450[0], w7ec[0], d80c[0]), (2465, 1, 0xFF1A_7C6B));
        assert_eq!((w450[2], w7ec[2]), (2467, 1));
        assert_eq!((w450[3], w7ec[3]), (0, 0));
        assert_eq!((w450[4], w7ec[4]), (0, 0));
    }

    #[test]
    fn strings_keys_draw_inits_time_phases_and_clamps_match_decompile() {
        assert_eq!(sub_47c200(None), 0);
        assert_eq!(sub_47c200(Some("")), 0);
        assert_eq!(sub_47c200(Some("   ")), 0);
        assert_eq!(sub_47c200(Some("  x ")), 1);
        assert_eq!(sub_481f00(1, 13), 1);
        assert_eq!(sub_481f00(1, 26), 0);
        assert_eq!(sub_481f00(1, 27), 3);
        assert_eq!(sub_481f00(1, 32), 2);
        assert_eq!(sub_481f00(1, 33), 0);
        assert_eq!(sub_481f00(0, 13), 0);
        let mut st = DrawInitState::default();
        assert_eq!(sub_482030(0x1111, 0x22, &mut st), 0x122);
        assert_eq!(
            (st.d726bfc, st.d726c00, st.d726c14, st.byte726c10),
            (0x1111, 0x22, 6, 1)
        );
        let mut st = DrawInitState::default();
        assert_eq!(sub_482070(0x3333, 0x4444, 0x55, &mut st), 0x155);
        assert_eq!(
            (st.d726c04, st.d726c0c, st.d726c08, st.d726c14),
            (0x3333, 0x4444, 0x55, 7)
        );
        let mut next = 100u32;
        let mut phase = 0u32;
        assert_eq!(sub_4831a0(99, &mut next, &mut phase), 99);
        assert_eq!((next, phase), (100, 0));
        assert_eq!(sub_4831a0(100, &mut next, &mut phase), 105);
        assert_eq!((next, phase), (105, 8));
        assert_eq!(sub_4ab5b0(107, &mut next, &mut phase), 110);
        assert_eq!((next, phase), (110, 16));
        let mut f212 = 240i32;
        let mut f220 = 50u32;
        assert!(sub_4b7cf0(51, &mut f212, &mut f220));
        assert_eq!((f212, f220), (255, 51));
        assert!(!sub_4b7d70(52, &mut f212, &mut f220));
        assert_eq!((f212, f220), (239, 52));
        let mut f212 = -20i32;
        let mut f220 = 52u32;
        assert!(!sub_4b7cf0(53, &mut f212, &mut f220));
        assert_eq!(f212, 0);
        assert_eq!(sub_4a4470(&[0x7F, 0, 0x17F], &[0x7F, 0x7F, 0x7F]), 2);
    }
}
