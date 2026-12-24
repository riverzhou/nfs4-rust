//! Hundred-and-fourth small batch: atan2 table wrapper and 36-byte table entry update.

/// `sub_547250`: atan2(a1,a2) * 0.159154958 (x87 FPATAN order confirmed by
/// disassembly: fld a2; fld a1; fxch; fpatan).
pub fn sub_547250(a1: f32, a2: f32) -> f64 {
    f64::from(a1).atan2(f64::from(a2)) * f64::from_bits(0x3FC4_5F30_8DCD_99B8)
}
/// `sub_53D690`: select bank1 if a1==1 else bank0; entry=36*a2; entry.field4
/// =a4 or0; if a3 present copy28B to entry+8 return28 else zero28B and return
/// memset destination pointer (base_addr+entry+8, supplied address).
#[allow(clippy::too_many_arguments)]
pub fn sub_53d690(
    a1: u32,
    a2: usize,
    a3: Option<&[u8; 28]>,
    a4: Option<u32>,
    bank0: &mut [u8],
    bank1: &mut [u8],
    base0: i32,
    base1: i32,
) -> i32 {
    let off = 36 * a2;
    let (bank, base) = if a1 == 1 {
        (bank1, base1)
    } else {
        (bank0, base0)
    };
    bank[off + 4..off + 8].copy_from_slice(&a4.unwrap_or(0).to_le_bytes());
    if let Some(src) = a3 {
        bank[off + 8..off + 36].copy_from_slice(src);
        28
    } else {
        bank[off + 8..off + 36].fill(0);
        base.wrapping_add(off as i32).wrapping_add(8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atan2_scale_and_table_entry_update_match_decompile() {
        assert!((sub_547250(1.0, 1.0) - 0.12500001170879804).abs() < 1e-9);
        assert!((sub_547250(1.0, 0.0) - 0.2500000234175961).abs() < 1e-9);
        assert!((sub_547250(0.0, -1.0) - 0.5000000468351922).abs() < 1e-9);
        assert!((sub_547250(-1.0, 0.0) + 0.2500000234175961).abs() < 1e-9);
        let mut b0 = vec![9u8; 72];
        let mut b1 = vec![9u8; 72];
        let payload = std::array::from_fn(|i| (i + 1) as u8);
        assert_eq!(
            sub_53d690(
                0,
                1,
                Some(&payload),
                Some(0x1234_5678),
                &mut b0,
                &mut b1,
                1000,
                2000
            ),
            28
        );
        assert_eq!(
            u32::from_le_bytes(b0[40..44].try_into().unwrap()),
            0x1234_5678
        );
        assert_eq!(&b0[44..72], &payload[..]);
        assert!(b1.iter().all(|&x| x == 9));
        let mut b0 = vec![9u8; 36];
        let mut b1 = vec![9u8; 36];
        assert_eq!(
            sub_53d690(1, 0, None, None, &mut b0, &mut b1, 1000, 2000),
            2008
        );
        assert_eq!(u32::from_le_bytes(b1[4..8].try_into().unwrap()), 0);
        assert!(b1[8..36].iter().all(|&x| x == 0));
        assert_eq!((b1[0], b1[3], b1[7]), (9, 9, 0));
        assert!(b0.iter().all(|&x| x == 9));
    }
}
