//! Thirteenth small batch: object/table pointer helpers and small copy/index ops.

/// `sub_487690`: copy 76 bytes, set dword_7274F4=value; return 3.
pub fn sub_487690(dst: &mut [u8; 76], src: &[u8; 76], d4: &mut u32, value: u32) -> i32 {
    dst.copy_from_slice(src);
    *d4 = value;
    3
}
/// `sub_487880`: reset index if needed; copy 0x114 bytes from table[69*d20].
pub fn sub_487880(dst: &mut [u8; 0x114], table: &[u8], d727524: u32, d7c3d20: &mut u32) {
    if d727524 <= *d7c3d20 {
        *d7c3d20 = 0;
    }
    let start = 69 * *d7c3d20 as usize * 4;
    dst.copy_from_slice(&table[start..start + 0x114]);
}
/// `sub_487990`: pointer offset `4 * (69*a1 - 165181)`.
pub fn sub_487990(a1: usize) -> isize {
    (69 * a1 as isize - 165_181) * 4
}
/// `sub_48FE80`: field44=&unk_5B80B0; return 0.
pub fn sub_48fe80(field44: &mut u32) -> i32 {
    *field44 = 0x005B_80B0;
    0
}
/// `sub_490FD0`: word26==100 -> None, else Some(4*(70*(x>>16)+70*(y>>16))).
pub fn sub_490fd0(word26: u16, field22: u32, field24: u32) -> Option<usize> {
    if word26 == 100 {
        None
    } else {
        Some(4 * (70 * (field22 >> 16) as usize + 70 * (field24 >> 16) as usize))
    }
}
/// `sub_491030`: word26==100 -> -1, else (field22>>16)+(field24>>16).
pub fn sub_491030(word26: u16, field22: u32, field24: u32) -> i32 {
    if word26 == 100 {
        -1
    } else {
        ((field22 >> 16) + (field24 >> 16)) as i32
    }
}
/// `sub_4917C0`: base + 48*(signed halfword a1+2 as word >>16).
pub fn sub_4917c0(base: usize, lowbyte_pair: u32) -> usize {
    base + 48 * ((lowbyte_pair as i32) >> 16) as usize
}
/// `sub_492430`: pointer present -> field20 else 0.
pub fn sub_492430(ptr: u32, field20: u32) -> u32 {
    if ptr != 0 {
        field20
    } else {
        0
    }
}
/// `sub_492450`: ptr present -> table[70*(field24>>16)+70*(field22>>16)] else 0.
pub fn sub_492450(ptr: u32, field22: u32, field24: u32, table: &[u32]) -> u32 {
    if ptr == 0 {
        return 0;
    }
    let i = 70 * (field24 >> 16) as usize + 70 * (field22 >> 16) as usize;
    table[i]
}
/// `sub_492520`: dword_729438=result; return result.
pub fn sub_492520(g: &mut u32, result: u32) -> u32 {
    *g = result;
    result
}
/// `sub_49AD20`: return *(u32*)(dword_72B3EC+4).
pub fn sub_49ad20(value: u32) -> u32 {
    value
}
/// `sub_497D90`: advance wheel index; wrap to0 when next entry byte is0; return2.
pub fn sub_497d90(index: &mut u32, words: &[u16]) -> i32 {
    let mut v0 = *index + 1;
    if words[*index as usize] == 0 {
        v0 = 0;
    }
    *index = v0;
    2
}
/// `sub_521740`: conditionally returns table[0]+48 or +2.
pub fn sub_521740(d7c4d24: u32, d82651c: u32, table0: u32) -> u32 {
    if d7c4d24 != 0 && d82651c != 0 {
        0
    } else if d82651c == 2 {
        table0 + 48
    } else {
        table0 + 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_offsets_and_conditional_table_helpers_match_decompile() {
        let mut d = [0u8; 76];
        let mut src = [0u8; 76];
        src[0] = 0x5A;
        let mut d4 = 0u32;
        assert_eq!(sub_487690(&mut d, &src, &mut d4, 0x77), 3);
        assert_eq!(d[0], 0x5A);
        assert_eq!(d4, 0x77);

        let mut table = vec![0u8; 276 * 3];
        for i in 276..552 {
            table[i] = 0x5A;
        }
        let mut dst = [0u8; 0x114];
        let mut idx = 1u32;
        sub_487880(&mut dst, &table, 0, &mut idx);
        assert_eq!(idx, 0);
        assert!(dst.iter().all(|&b| b == 0));
        assert_eq!(sub_487880(&mut dst, &table, 0, &mut idx), ());
        let mut idx = 1u32;
        let mut dst2 = [0u8; 0x114];
        let table2 = vec![0x5Au8; 276 * 2];
        sub_487880(&mut dst2, &table2, 5, &mut idx);
        assert_eq!(idx, 1);
        assert!(dst2.iter().all(|&b| b == 0x5A));
        assert_eq!(sub_487990(2394), 20);
        let mut f = 0u32;
        assert_eq!(sub_48fe80(&mut f), 0);
        assert_eq!(f, 0x005B_80B0);
        assert_eq!(sub_490fd0(100, 0x20000, 0x30000), None);
        assert_eq!(sub_490fd0(0, 0x20000, 0x30000), Some(4 * (70 * 2 + 70 * 3)));
        assert_eq!(sub_491030(100, 0x20000, 0x30000), -1);
        assert_eq!(sub_491030(0, 0x20000, 0x30000), 5);
        assert_eq!(sub_4917c0(1000, 0x20000), 1000 + 96);
        assert_eq!(sub_492430(0, 7), 0);
        assert_eq!(sub_492430(1, 7), 7);
        let mut t = vec![0u32; 70 * 6];
        t[70 * 3 + 70 * 2] = 0x1234;
        assert_eq!(sub_492450(1, 0x20000, 0x30000, &t), 0x1234);
        assert_eq!(sub_492450(0, 0x20000, 0x30000, &t), 0);
        let mut g = 0u32;
        assert_eq!(sub_492520(&mut g, 7), 7);
        assert_eq!(g, 7);
        assert_eq!(sub_49ad20(0xABC), 0xABC);
        let mut wi = 0u32;
        let words = [1u16, 1, 0];
        assert_eq!(sub_497d90(&mut wi, &words), 2);
        assert_eq!(wi, 1);
        assert_eq!(sub_497d90(&mut wi, &words), 2);
        assert_eq!(wi, 2);
        assert_eq!(sub_497d90(&mut wi, &words), 2);
        assert_eq!(wi, 0);
        assert_eq!(sub_521740(1, 1, 10), 0);
        assert_eq!(sub_521740(0, 2, 10), 58);
        assert_eq!(sub_521740(0, 0, 10), 12);
    }
}
