//! Seventh small-batch alignment: predicates, one-shot flags and state helpers.

pub fn sub_401770(value: u32) -> bool {
    value == 2
}

/// `sub_407B80`: set byte at loaded pointer+1 to 0 and return that pointer.
pub fn sub_407b80(byte1: &mut u8) {
    *byte1 = 0;
}

/// `sub_4092A0` / `sub_409550`: one-shot flag: 0 -> set 1, return 1; else 0.
pub fn try_once(flag1: &mut u8) -> i32 {
    if *flag1 != 0 {
        return 0;
    }
    *flag1 = 1;
    1
}

/// `sub_41CC80`: clamp (a1+1) into 0..15 (u8 overflow branch) then 1<<(15-v).
pub fn sub_41cc80(a1: i32) -> i32 {
    let mut v = 8 - (7 - a1);
    if v < 0 {
        v = 0;
    }
    if v >= 16 {
        v = 15;
    }
    1 << (15 - v)
}

/// `sub_41E990`: first i<256 whose stride-6 active slot is zero, else -1.
pub fn sub_41e990(values: &[u32]) -> i32 {
    for i in 0..256 {
        if values.get(6 * i).copied().unwrap_or(0) == 0 {
            return i as i32;
        }
    }
    -1
}

/// `sub_42E8A0`: dword_5CF348[a1].
pub fn sub_42e8a0(table: &[u32], a1: usize) -> u32 {
    table[a1]
}

/// `sub_4420D0` / `sub_442100` / `sub_4441F0`: set 661A08=1/2/0, return 5/5/0.
pub fn sub_4420d0(d661a08: &mut u32) -> i32 {
    *d661a08 = 1;
    5
}
pub fn sub_442100(d661a08: &mut u32) -> i32 {
    *d661a08 = 2;
    5
}
pub fn sub_4441f0(d661a08: &mut u32) -> i32 {
    *d661a08 = 0;
    0
}

/// `sub_442760`: d4!=0 ? d30 : d4.
pub fn sub_442760(d8287d4: u32, d7c3d30: u32) -> u32 {
    if d8287d4 != 0 {
        d7c3d30
    } else {
        d8287d4
    }
}

/// `sub_442E10`: three globals = value-5; return 0.
pub fn sub_442e10(value: u32, a: &mut u32, b: &mut u32, c: &mut u32) -> i32 {
    *a = value.wrapping_sub(5);
    *b = value.wrapping_sub(5);
    *c = value.wrapping_sub(5);
    0
}

/// `sub_44E070`: a5*a47 + a6*a48 + a7*a49 in f32.
pub fn sub_44e070(a5: f32, a47: f32, a6: f32, a48: f32, a7: f32, a49: f32) -> f32 {
    a7 * a49 + (a6 * a48 + a5 * a47)
}

/// `sub_44EFA0`: optional change of dword_5B05A0; return input byte.
pub fn sub_44efa0(byte8: u8, byte6: u8, bytef2: u8, g: &mut u32) -> u8 {
    *g = 1_036_831_949;
    if byte8 & (byte6 & bytef2) != 0 {
        *g = 981_668_463;
    }
    byte8
}

/// `sub_452880`: clear/reset eight dword_67617x state words.
pub fn sub_452880(values: &mut [u32; 8]) {
    values[0] = 0;
    values[1] = u32::MAX;
    values[2] = u32::MAX;
    values[3] = u32::MAX;
    values[4] = u32::MAX;
    values[5] = u32::MAX;
    values[6] = u32::MAX;
    values[7] = 0;
}

/// `sub_452F80`: compare two ints -> 0/1/-1.
pub fn sub_452f80(a: i32, b: i32) -> i32 {
    if a == b {
        0
    } else if a <= b {
        1
    } else {
        -1
    }
}

/// `sub_45F2B0`: toggle word_681714 between 0/1, set dword_681718=1,
/// return whether the old word was 0.
pub fn sub_45f2b0(word: &mut u16, dword: &mut u32) -> bool {
    let result = *word == 0;
    *word = u16::from(*word == 0);
    *dword = 1;
    result
}

/// `sub_4636E0`: a1!=0 sets *a2=1, d88=0 and returns 3; otherwise 0.
pub fn sub_4636e0(a1: u32, a2: &mut u32, d88: &mut u32) -> i32 {
    if a1 == 0 {
        return 0;
    }
    *a2 = 1;
    *d88 = 0;
    3
}

/// `sub_463720`: a1!=0 sets *a2=1, d88=4; returns 0.
pub fn sub_463720(a1: u32, a2: &mut u32, d88: &mut u32) -> i32 {
    if a1 != 0 {
        *a2 = 1;
        *d88 = 4;
    }
    0
}

/// `sub_464410`: copy table value into dword_72B830 and dword_68BFD4.
pub fn sub_464410(value: u32, g830: &mut u32, gbfd4: &mut u32) -> i32 {
    *g830 = value;
    *gbfd4 = value;
    0
}

/// `sub_465CF0`: a1[19]=50, a1[20]=0, a1[21]=1, a1[22]=1; return 0.
pub fn sub_465cf0(a1: &mut [u32; 23]) -> i32 {
    a1[19] = 50;
    a1[20] = 0;
    a1[21] = 1;
    a1[22] = 1;
    0
}

/// `sub_466AB0`: compare ((a1<<12)>>20) with preloaded table value; 255/0.
pub fn sub_466ab0(a1: u32, table_value: u32) -> i32 {
    let lhs = (a1 << 12) >> 20;
    if lhs == table_value {
        255
    } else {
        0
    }
}

/// `sub_466DF0` / `sub_466E00`: constant object pointers.
pub fn sub_466df0() -> usize {
    0x0068_6168
}
pub fn sub_466e00() -> usize {
    0x0068_6068
}

/// `sub_469030`: base+256*a1.
pub fn sub_469030(base: usize, a1: usize) -> usize {
    base + 256 * a1
}

/// `sub_469130`: eight dword_5B2B* values become 0xFFFFFFFF.
pub fn sub_469130(values: &mut [u32; 8]) {
    values.fill(u32::MAX);
}

/// `sub_46F5A0`: lowbit-set both a1/a2; write to dword_5B2C48/44; return result.
pub fn sub_46f5a0(a1: u32, a2: u32, g48: &mut u32, g44: &mut u32) -> u32 {
    let r1 = a1 | 1;
    *g48 = r1;
    let result = a2 | 1;
    *g44 = result;
    result
}

pub fn sub_46fdb0() -> i32 {
    0
}
pub fn sub_46ffe0() -> i32 {
    0
}
pub fn sub_4715b0() -> i32 {
    0
}
pub fn sub_470000() -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predicates_flags_and_clamp_batch_match_decompile() {
        assert!(sub_401770(2));
        assert!(!sub_401770(1));
        let mut b = 9u8;
        sub_407b80(&mut b);
        assert_eq!(b, 0);
        let mut f = 0u8;
        assert_eq!(try_once(&mut f), 1);
        assert_eq!(f, 1);
        assert_eq!(try_once(&mut f), 0);
        assert_eq!(sub_41cc80(0), 1 << 14);
        assert_eq!(sub_41cc80(-10), 1 << 15);
        assert_eq!(sub_41cc80(20), 1 << 0);
        let mut slots = vec![1u32; 6 * 256];
        slots[6 * 5] = 0;
        assert_eq!(sub_41e990(&slots), 5);
        let slots = vec![1u32; 6 * 256];
        assert_eq!(sub_41e990(&slots), -1);
        assert_eq!(sub_42e8a0(&[10, 20, 30], 1), 20);
        let mut s = 0u32;
        assert_eq!(sub_4420d0(&mut s), 5);
        assert_eq!(s, 1);
        assert_eq!(sub_442100(&mut s), 5);
        assert_eq!(s, 2);
        assert_eq!(sub_4441f0(&mut s), 0);
        assert_eq!(s, 0);
        assert_eq!(sub_442760(0, 9), 0);
        assert_eq!(sub_442760(1, 9), 9);
        let (mut a, mut b, mut c) = (0u32, 0u32, 0u32);
        assert_eq!(sub_442e10(10, &mut a, &mut b, &mut c), 0);
        assert_eq!((a, b, c), (5, 5, 5));
        assert_eq!(sub_44efa0(0, 0xFF, 0xFF, &mut s), 0);
        assert_eq!(s, 1_036_831_949);
        assert_eq!(sub_44efa0(1, 1, 1, &mut s), 1);
        assert_eq!(s, 981_668_463);
        let mut v = [0u32; 8];
        sub_452880(&mut v);
        assert_eq!(
            v,
            [
                0,
                u32::MAX,
                u32::MAX,
                u32::MAX,
                u32::MAX,
                u32::MAX,
                u32::MAX,
                0
            ]
        );
        assert_eq!(sub_452f80(1, 1), 0);
        assert_eq!(sub_452f80(1, 2), 1);
        assert_eq!(sub_452f80(2, 1), -1);
    }

    #[test]
    fn masks_copies_table_indices_and_state_words_match_decompile() {
        assert_eq!(sub_44e070(1.0, 2.0, 3.0, 4.0, 5.0, 6.0), 44.0);
        let mut word = 0u16;
        let mut dw = 0u32;
        assert!(sub_45f2b0(&mut word, &mut dw));
        assert_eq!((word, dw), (1, 1));
        assert!(!sub_45f2b0(&mut word, &mut dw));
        assert_eq!(word, 0);
        let (mut out, mut d88) = (0u32, 9u32);
        assert_eq!(sub_4636e0(0, &mut out, &mut d88), 0);
        assert_eq!(sub_4636e0(1, &mut out, &mut d88), 3);
        assert_eq!((out, d88), (1, 0));
        out = 0;
        d88 = 9;
        assert_eq!(sub_463720(0, &mut out, &mut d88), 0);
        assert_eq!((out, d88), (0, 9));
        assert_eq!(sub_463720(1, &mut out, &mut d88), 0);
        assert_eq!((out, d88), (1, 4));
        let (mut g830, mut gbfd4) = (0u32, 0u32);
        assert_eq!(sub_464410(7, &mut g830, &mut gbfd4), 0);
        assert_eq!((g830, gbfd4), (7, 7));
        let mut a = [0u32; 23];
        assert_eq!(sub_465cf0(&mut a), 0);
        assert_eq!((a[19], a[20], a[21], a[22]), (50, 0, 1, 1));
        assert_eq!(sub_466ab0(0xAB, 0), 255);
        assert_eq!(sub_466ab0(0xAB, 1), 0);
        assert_eq!(sub_466df0(), 0x68_6168);
        assert_eq!(sub_466e00(), 0x68_6068);
        assert_eq!(sub_469030(1000, 2), 1512);
        let mut g = [0u32; 8];
        sub_469130(&mut g);
        assert_eq!(g, [u32::MAX; 8]);
        let (mut g48, mut g44) = (0u32, 0u32);
        assert_eq!(sub_46f5a0(2, 4, &mut g48, &mut g44), 5);
        assert_eq!((g48, g44), (3, 5));
        assert_eq!(sub_46fdb0(), 0);
        assert_eq!(sub_46ffe0(), 0);
        assert_eq!(sub_470000(), 0);
        assert_eq!(sub_4715b0(), 0);
    }
}
