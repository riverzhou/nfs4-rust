//! Hundred-and-thirty-third small batch: explicit scalar initialization of a 43-dword struct.

/// `sub_452480`: memset side effects (a3/v4/v5) omitted; writes specified fields
/// a1[37]=a1[38]=a1[12]=a1[16]=0; a1[14]=a1[15]=-1; a1[39..43]=0;
/// a1[0]=a2; a1[1]=a4; return a4.
pub fn sub_452480(a1: &mut [u32; 43], a2: u32, a4: u32) -> u32 {
    a1[37] = 0;
    a1[38] = 0;
    a1[12] = 0;
    a1[14] = u32::MAX;
    a1[16] = 0;
    a1[15] = u32::MAX;
    a1[39] = 0;
    a1[40] = 0;
    a1[41] = 0;
    a1[42] = 0;
    a1[0] = a2;
    a1[1] = a4;
    a4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_struct_initialization_matches_decompile() {
        let mut a = [9u32; 43];
        assert_eq!(sub_452480(&mut a, 111, 222), 222);
        for &i in &[12usize, 16, 37, 38, 39, 40, 41, 42] {
            assert_eq!(a[i], 0);
        }
        assert_eq!(a[14], u32::MAX);
        assert_eq!(a[15], u32::MAX);
        assert_eq!((a[0], a[1]), (111, 222));
        assert_eq!(a[2], 9);
        assert_eq!(a[13], 9);
    }
}
