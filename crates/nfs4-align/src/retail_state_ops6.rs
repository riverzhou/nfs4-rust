//! Sixth small-batch alignment: remaining stubs/wrappers in the 0x568..0x57BE area.

pub fn nullsub_11() {}
pub fn sub_5684f1() {}
pub fn sub_57b67b() {}

/// `sub_56E170`: return dword at caller pointer.
pub fn sub_56e170(value: u32) -> u32 {
    value
}

/// `sub_56C9B0`: return byte at *a1 and post-increment the stored byte.
pub fn sub_56c9b0(byte: &mut u8) -> u8 {
    let old = *byte;
    *byte = byte.wrapping_add(1);
    old
}

/// `sub_568FF0`: copy two 56-byte blocks (dword_5C4470 and unk_5C44A8).
pub fn sub_568ff0(dst: &mut [u8; 112], src: &[u8; 112]) {
    dst.copy_from_slice(src);
}

/// `sub_57A300/57A6A4/57AA58/57AE30/57BAD4/57BED0`: *a4=a3; return a3.
pub fn write_a4_return_a3(a4: &mut u32, a3: u32) -> u32 {
    *a4 = a3;
    a3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_empty_stubs_and_postinc_getter_match_decompile() {
        nullsub_11();
        sub_5684f1();
        sub_57b67b();
        assert_eq!(sub_56e170(0x1234_5678), 0x1234_5678);
        let mut b = 0xFFu8;
        assert_eq!(sub_56c9b0(&mut b), 0xFF);
        assert_eq!(b, 0);
        assert_eq!(sub_56c9b0(&mut b), 0);
        assert_eq!(b, 1);
    }

    #[test]
    fn two_block_copy_and_write_a4_wrappers_match_decompile() {
        let src = [0x5Au8; 112];
        let mut dst = [0u8; 112];
        sub_568ff0(&mut dst, &src);
        assert_eq!(dst, src);
        for name in 0..6 {
            let mut out = 0u32;
            let v = 0x1000 + name;
            assert_eq!(write_a4_return_a3(&mut out, v), v);
            assert_eq!(out, v);
        }
    }
}
