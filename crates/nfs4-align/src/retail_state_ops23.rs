//! Twenty-third small batch: bank selectors, comparisons, popcount and clears.

/// `sub_539950`: return offset base+208*(a1&15)+52*a2 after zeroing +44/+48 dwords.
pub fn sub_539950(a1: u32, a2: usize, block: &mut [u8]) -> usize {
    let off = 208 * (a1 & 15) as usize + 52 * a2;
    block[off + 44..off + 48].fill(0);
    block[off + 48..off + 52].fill(0);
    off
}
/// `sub_53C2F0`: if a2>259→0；if flag!=0 push val to out[*idx] and ++idx；return1.
pub fn sub_53c2f0(flag: u32, val: u32, a2: i32, idx: &mut usize, out: &mut [u32]) -> i32 {
    if a2 > 259 {
        return 0;
    }
    if flag != 0 {
        out[*idx] = val;
        *idx += 1;
    }
    1
}
/// `sub_53C560`: result=*a1 word; store at a2+42; return result.
pub fn sub_53c560(val: u16, dest: &mut u16) -> u16 {
    *dest = val;
    val
}
/// `sub_53C500`: dst word64=sum of 3 u16; dst dword56/60 copy; return object ptr.
#[allow(clippy::too_many_arguments)]
pub fn sub_53c500(
    a148: u16,
    a152: u16,
    a144: u16,
    a156: u32,
    a160: u32,
    w64: &mut u16,
    d56: &mut u32,
    d60: &mut u32,
) {
    *w64 = a148.wrapping_add(a152).wrapping_add(a144);
    *d56 = a156;
    *d60 = a160;
}
/// `sub_53CF80`: strcmp order mapped to 0/1/-1.
pub fn sub_53cf80(a1: &str, a2: &str) -> i32 {
    match a1.cmp(a2) {
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Less => 1,
        std::cmp::Ordering::Greater => -1,
    }
}
/// `sub_53CFC0`: int compare mapped to 0 when equal, 1 if a<=b, else -1.
pub fn sub_53cfc0(a1: u32, a2: u32) -> i32 {
    if a1 == a2 {
        0
    } else if a1 <= a2 {
        1
    } else {
        -1
    }
}
/// Bank selection for bytes: a1==1 selects second bank offset 1800.
pub fn sub_53d4b0(a1: u32, a2: usize, a3: u8, bytes: &mut [u8]) -> u8 {
    let base = if a1 == 1 { 1800 } else { 0 };
    bytes[base + 36 * a2] = a3;
    a3
}
/// `sub_53D4F0`: read selected bank byte.
pub fn sub_53d4f0(a1: u32, a2: usize, bytes: &[u8]) -> u8 {
    let base = if a1 == 1 { 1800 } else { 0 };
    bytes[base + 36 * a2]
}
/// `sub_53D530`: pointer offset to selected bank +36*a2+4.
pub fn sub_53d530(a1: u32, a2: usize) -> usize {
    if a1 == 1 {
        1800 + 36 * a2 + 4
    } else {
        36 * a2 + 4
    }
}
/// `sub_53DC60`: memcmp 50 stride-36 records; return1 on first diff else0.
pub fn sub_53dc60(a: &[u8; 1800], b: &[u8; 1800]) -> i32 {
    for i in 0..50 {
        if a[36 * i..36 * i + 36] != b[36 * i..36 * i + 36] {
            return 1;
        }
    }
    0
}
/// `sub_545600`: if string Some and flag53&1 set: len+1+field48; else field48.
pub fn sub_545600(a1: Option<&str>, field53: u8, field48: u32) -> u32 {
    if let Some(s) = a1 {
        if field53 & 1 != 0 {
            return s.len() as u32 + 1 + field48;
        }
    }
    field48
}
/// `sub_54BDA0`: byteswap checks: high16==0xC0FB→1; ==0x42494746→2; else0.
pub fn sub_54bda0(value: u32) -> i32 {
    let swapped = value.swap_bytes();
    if swapped >> 16 == 49_403 {
        return 1;
    }
    if swapped != 1_112_098_630 {
        return 0;
    }
    2
}
/// `sub_54F6D0`: popcount loop.
pub fn sub_54f6d0(mut a1: u32) -> i32 {
    let mut i = 0;
    while a1 != 0 {
        a1 &= a1 - 1;
        i += 1;
    }
    i
}
/// `sub_552170`: clear dword_9E6D54, dword_5C445C, dword_5C4458; return 0.
pub fn sub_552170(a: &mut u32, b: &mut u32, c: &mut u32) -> i32 {
    *a = 0;
    *b = 0;
    *c = 0;
    0
}
/// `sub_55AA40`: clear five dword globals 5C685C..5C686C.
pub fn sub_55aa40(vals: &mut [u32; 5]) {
    vals.fill(0);
}
/// `sub_55C9B0`: copy three dwords to 5C3910/14/18; return third input.
pub fn sub_55c9b0(g10: &mut u32, g14: &mut u32, g18: &mut u32, d4: u32, d0: u32, dec: u32) -> u32 {
    *g10 = d4;
    *g14 = d0;
    *g18 = dec;
    dec
}
/// `sub_563C10`: result[0]=1; result[36]=0; result[27]=15.
pub fn sub_563c10(result: &mut [u32; 37]) {
    result[0] = 1;
    result[36] = 0;
    result[27] = 15;
}
/// `sub_566A7C`: strcpy loop copying bytes until NUL.
pub fn sub_566a7c(dst: &mut [u8], src: &[u8]) -> usize {
    let mut i = 0;
    loop {
        let v2 = src[i];
        dst[i] = v2;
        if v2 == 0 {
            return i;
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_selection_records_and_comparisons_match_decompile() {
        let mut block = vec![9u8; 208 * 16 + 52 * 2];
        assert_eq!(sub_539950(17, 2, &mut block), 208 + 104);
        assert!(block[208 + 104 + 44..208 + 104 + 52]
            .iter()
            .all(|&b| b == 0));
        let mut out = [0u32; 4];
        let mut idx = 0usize;
        assert_eq!(sub_53c2f0(1, 0x1234, 10, &mut idx, &mut out), 1);
        assert_eq!((out[0], idx), (0x1234, 1));
        assert_eq!(sub_53c2f0(0, 0x55, 10, &mut idx, &mut out), 1);
        assert_eq!(idx, 1);
        assert_eq!(sub_53c2f0(1, 0x55, 260, &mut idx, &mut out), 0);
        let mut w = 0u16;
        assert_eq!(sub_53c560(0x1234, &mut w), 0x1234);
        assert_eq!(w, 0x1234);
        let (mut w64, mut d56, mut d60) = (0u16, 0u32, 0u32);
        sub_53c500(0x100, 0x200, 0x300, 11, 22, &mut w64, &mut d56, &mut d60);
        assert_eq!((w64, d56, d60), (0x600, 11, 22));
        assert_eq!(sub_53cf80("a", "a"), 0);
        assert_eq!(sub_53cf80("a", "b"), 1);
        assert_eq!(sub_53cf80("b", "a"), -1);
        assert_eq!(sub_53cfc0(5, 5), 0);
        assert_eq!(sub_53cfc0(4, 5), 1);
        assert_eq!(sub_53cfc0(6, 5), -1);
        let mut bytes = vec![0u8; 3600];
        assert_eq!(sub_53d4b0(1, 2, 0xAA, &mut bytes), 0xAA);
        assert_eq!(sub_53d4f0(1, 2, &bytes), 0xAA);
        assert_eq!(sub_53d4f0(0, 2, &bytes), 0);
        assert_eq!(sub_53d530(1, 2), 1800 + 72 + 4);
        let a = [1u8; 1800];
        let mut b = [1u8; 1800];
        assert_eq!(sub_53dc60(&a, &b), 0);
        b[1799] = 2;
        assert_eq!(sub_53dc60(&a, &b), 1);
    }

    #[test]
    fn strings_byteswap_popcount_clears_and_strcpy_match_decompile() {
        assert_eq!(sub_545600(Some("abc"), 1, 48), 52);
        assert_eq!(sub_545600(Some("abc"), 0, 48), 48);
        assert_eq!(sub_545600(None, 1, 48), 48);
        assert_eq!(sub_54bda0(0xC0FB_1234u32.swap_bytes()), 1);
        assert_eq!(sub_54bda0(1_112_098_630u32.swap_bytes()), 2);
        assert_eq!(sub_54bda0(0), 0);
        assert_eq!(sub_54f6d0(0), 0);
        assert_eq!(sub_54f6d0(1), 1);
        assert_eq!(sub_54f6d0(0xF0F0), 8);
        let (mut a, mut b, mut c) = (1u32, 2u32, 3u32);
        assert_eq!(sub_552170(&mut a, &mut b, &mut c), 0);
        assert_eq!((a, b, c), (0, 0, 0));
        let mut v = [1u32; 5];
        sub_55aa40(&mut v);
        assert_eq!(v, [0; 5]);
        let (mut g10, mut g14, mut g18) = (0u32, 0u32, 0u32);
        assert_eq!(sub_55c9b0(&mut g10, &mut g14, &mut g18, 10, 20, 30), 30);
        assert_eq!((g10, g14, g18), (10, 20, 30));
        let mut rec = [9u32; 37];
        sub_563c10(&mut rec);
        assert_eq!((rec[0], rec[27], rec[36]), (1, 15, 0));
        let mut dst = [0u8; 5];
        assert_eq!(sub_566a7c(&mut dst, &[b'a', b'b', 0]), 2);
        assert_eq!(&dst[..3], b"ab\0");
    }
}
