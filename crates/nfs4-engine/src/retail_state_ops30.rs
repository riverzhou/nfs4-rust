//! Thirtieth small batch: string-table lookups, packet copy gates and flag clear.

/// `sub_514C20`: if field150>>16 != a2-(field148>>16) return1; copy 0x54C bytes; 0.
pub fn sub_514c20(f150: u32, f148: u32, a2: u32, src: &[u8; 0x54C], dst: &mut [u8; 0x54C]) -> i32 {
    if (f150 >> 16) as i32 != a2 as i32 - (f148 >> 16) as i32 {
        return 1;
    }
    dst.copy_from_slice(src);
    0
}
/// `sub_515200`: same gate, copy 0x340 bytes.
pub fn sub_515200(f150: u32, f148: u32, a2: u32, src: &[u8; 0x340], dst: &mut [u8; 0x340]) -> i32 {
    if (f150 >> 16) as i32 != a2 as i32 - (f148 >> 16) as i32 {
        return 1;
    }
    dst.copy_from_slice(src);
    0
}
/// `sub_515D70`: same gate, copy 0x340 bytes.
pub fn sub_515d70(f150: u32, f148: u32, a2: u32, src: &[u8; 0x340], dst: &mut [u8; 0x340]) -> i32 {
    if (f150 >> 16) as i32 != a2 as i32 - (f148 >> 16) as i32 {
        return 1;
    }
    dst.copy_from_slice(src);
    0
}
/// `sub_4FBF40`: if word_8264C2==0 return0; else clear it and return1.
pub fn sub_4fbf40(word: &mut u16) -> i32 {
    if *word == 0 {
        return 0;
    }
    *word = 0;
    1
}
/// `sub_48E490`: case-insensitive table lookup stride3; value or -1.
pub fn sub_48e490(needle: &str, values: &[u32], names: &[&str]) -> i32 {
    let mut i = 0usize;
    while values[3 * i] != 0 {
        if needle.eq_ignore_ascii_case(names[3 * i]) {
            return values[3 * i] as i32;
        }
        i += 1;
    }
    -1
}
/// `sub_48E500`: stride4 name/value match requiring value==a2 or1; returns index.
pub fn sub_48e500(needle: &str, a2: u32, values: &[u32], names: &[&str]) -> i32 {
    let mut i = 0usize;
    while values[4 * i] != 0 {
        let v = values[4 * i];
        if needle.eq_ignore_ascii_case(names[4 * i]) && (v == a2 || v == 1) {
            return i as i32;
        }
        i += 1;
    }
    -1
}
/// `sub_48E600`: stride3 value lookup, returns name pointer (None if absent).
pub fn sub_48e600<'a>(a1: u32, values: &[u32], names: &[&'a str]) -> Option<&'a str> {
    let mut i = 0usize;
    while values[3 * i] != 0 {
        if values[3 * i] == a1 {
            return Some(names[3 * i]);
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_gates_copies_and_flag_clear_match_decompile() {
        let src = [0x5Au8; 0x54C];
        let mut dst = [0u8; 0x54C];
        // field150>>16 = 10; field148>>16=2; a2=12 => equal, copy.
        assert_eq!(sub_514c20(10 << 16, 2 << 16, 12, &src, &mut dst), 0);
        assert_eq!(dst[0], 0x5A);
        dst[0] = 0;
        assert_eq!(sub_514c20(10 << 16, 2 << 16, 13, &src, &mut dst), 1);
        assert_eq!(dst[0], 0);
        let src = [0x33u8; 0x340];
        let mut dst = [0u8; 0x340];
        assert_eq!(sub_515200(10 << 16, 2 << 16, 12, &src, &mut dst), 0);
        assert_eq!(dst[0], 0x33);
        dst[0] = 0;
        assert_eq!(sub_515200(10 << 16, 2 << 16, 13, &src, &mut dst), 1);
        dst[0] = 0;
        assert_eq!(sub_515d70(10 << 16, 2 << 16, 12, &src, &mut dst), 0);
        assert_eq!(dst[0], 0x33);
        let mut w = 0u16;
        assert_eq!(sub_4fbf40(&mut w), 0);
        w = 1;
        assert_eq!(sub_4fbf40(&mut w), 1);
        assert_eq!(w, 0);
        assert_eq!(sub_4fbf40(&mut w), 0);
    }

    #[test]
    fn string_table_lookups_match_decompile() {
        let mut vals = vec![0u32; 3 * 3];
        vals[0] = 11;
        vals[3] = 22;
        vals[6] = 0;
        let mut names = vec![""; 7];
        names[0] = "alpha";
        names[3] = "beta";
        names[6] = "gamma";
        assert_eq!(sub_48e490("beta", &vals, &names), 22);
        assert_eq!(sub_48e490("BETA", &vals, &names), 22);
        assert_eq!(sub_48e490("delta", &vals, &names), -1);
        let mut vals4 = vec![0u32; 4 * 4];
        vals4[0] = 2;
        vals4[4] = 3;
        vals4[8] = 1;
        let names4 = ["one", "", "", "", "two", "", "", "", "three", "", ""];
        assert_eq!(sub_48e500("two", 9, &vals4, &names4), -1);
        assert_eq!(sub_48e500("two", 3, &vals4, &names4), 1);
        assert_eq!(sub_48e500("three", 9, &vals4, &names4), 2);
        assert_eq!(sub_48e500("three", 4, &vals4, &names4), 2);
        let vals3 = [11u32, 0, 0, 22, 0, 0, 0];
        assert_eq!(sub_48e600(22, &vals3, &names), Some("beta"));
        assert_eq!(sub_48e600(33, &vals3, &names), None);
    }
}
