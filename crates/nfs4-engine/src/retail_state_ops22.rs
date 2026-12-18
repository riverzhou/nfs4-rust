//! Twenty-second small batch: parameter clamps, flags, setup and scaling gates.

/// `sub_40A140`: clamp v2 into [d7c4d1c, d7c4d20].
pub fn sub_40a140(v2: i32, d7c4d1c: i32, d7c4d20: i32) -> i32 {
    if v2 < d7c4d1c {
        d7c4d1c
    } else if v2 <= d7c4d20 {
        v2
    } else {
        d7c4d20
    }
}
/// `sub_40D650`: flag311!=0 -> (v2+1)*0.5 else v2.
pub fn sub_40d650(v2: f32, flag311: u32) -> f32 {
    if flag311 != 0 {
        (v2 + 1.0) * 0.5
    } else {
        v2
    }
}
/// `sub_4108E0`: same scaling on a table value.
pub fn sub_4108e0(v2: f32, flag311: u32) -> f32 {
    if flag311 != 0 {
        (v2 + 1.0) * 0.5
    } else {
        v2
    }
}
/// `sub_433890`: 0 if a1==1 or f64²<a2; 2 if f60²>=a2; else1.
pub fn sub_433890(a1: u32, f64v: f32, f60: f32, a2: f32) -> i32 {
    if a1 == 1 {
        return 0;
    }
    if f64v * f64v < a2 {
        return 0;
    }
    if f60 * f60 >= a2 {
        return 2;
    }
    1
}
/// `sub_437E80`: result=20*a1; if flag==1 table[result+1]=value; pointer index.
/// Return result*4.
pub fn sub_437e80(a1: usize, flag828fe8: u32, value: u32, table: &mut [u32]) -> u32 {
    let result = 20 * a1;
    if flag828fe8 == 1 {
        table[result + 1] = value;
    }
    (result * 4) as u32
}
/// `sub_43C5D0`: if 7C4BEC==1 lane=a1&1 else0; return fields[lane]+332.
pub fn sub_43c5d0(a1: u8, d7c4bec: u32, fields: &[u32; 2]) -> u32 {
    let lane = if d7c4bec == 1 { usize::from(a1 & 1) } else { 0 };
    fields[lane]
}
/// `sub_45ED40`: init record words/pointers and two globals.
pub fn sub_45ed40(record: &mut [u32; 34], word681714: &mut u16, d681718: &mut u32) {
    record[3] = 573 | (64 << 16);
    record[31] = 0x0068_1714;
    record[33] = 0x0068_1718;
    *word681714 = 1;
    *d681718 = 1;
}
/// `sub_49AA10`: read u32 table at byte offset 8044*a1+152836*(a2%3)+g+10112.
pub fn sub_49aa10(a1: usize, a2: usize, g72b3e4: usize, table: &[u32]) -> u32 {
    let off = 8044 * a1 + 152_836 * (a2 % 3) + g72b3e4 + 10112;
    table[off / 4]
}
/// `sub_53BE50`: toggle *a2 as BOOL, return the new value.
pub fn sub_53be50(a2: &mut bool) -> bool {
    let result = !*a2;
    *a2 = result;
    result
}
/// `sub_52C6C0`: 0→2, 1→4, otherwise8.
pub fn sub_52c6c0(a1: u32) -> i32 {
    if a1 == 0 {
        2
    } else if a1 == 1 {
        4
    } else {
        8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_flag_gate_scaling_and_setup_match_decompile() {
        assert_eq!(sub_40a140(5, 10, 20), 10);
        assert_eq!(sub_40a140(15, 10, 20), 15);
        assert_eq!(sub_40a140(25, 10, 20), 20);
        assert_eq!(sub_40d650(2.0, 0), 2.0);
        assert_eq!(sub_40d650(2.0, 1), 1.5);
        assert_eq!(sub_4108e0(0.5, 1), 0.75);
        assert_eq!(sub_4108e0(0.5, 0), 0.5);
        assert_eq!(sub_433890(1, 0.0, 0.0, 1.0), 0);
        assert_eq!(sub_433890(0, 1.0, 0.5, 4.0), 0); // 1<4
        assert_eq!(sub_433890(0, 3.0, 0.5, 4.0), 1);
        assert_eq!(sub_433890(0, 3.0, 2.0, 4.0), 2);
        let mut table = vec![0u32; 60];
        assert_eq!(sub_437e80(2, 1, 0x1234, &mut table), 160);
        assert_eq!(table[41], 0x1234);
        assert_eq!(sub_437e80(1, 0, 0x55, &mut table), 80);
        assert_eq!(table[21], 0);
        let fields = [10u32, 20];
        assert_eq!(sub_43c5d0(3, 1, &fields), 20);
        assert_eq!(sub_43c5d0(3, 0, &fields), 10);
        let mut rec = [0u32; 34];
        let mut w = 0u16;
        let mut d = 0u32;
        sub_45ed40(&mut rec, &mut w, &mut d);
        assert_eq!(rec[3], 573 | (64 << 16));
        assert_eq!((rec[31], rec[33]), (0x0068_1714, 0x0068_1718));
        assert_eq!((w, d), (1, 1));
    }

    #[test]
    fn table_offset_toggle_and_mapping_match_decompile() {
        let mut table = vec![0u32; 50000];
        let off = 8044 * 2 + 152_836 + 10112;
        table[off / 4] = 0xABCD;
        assert_eq!(sub_49aa10(2, 4, 0, &table), 0xABCD);
        assert_eq!(sub_49aa10(1, 0, 0, &table), 0);
        let mut b = false;
        assert!(sub_53be50(&mut b));
        assert!(b);
        assert!(!sub_53be50(&mut b));
        assert!(!b);
        assert_eq!(sub_52c6c0(0), 2);
        assert_eq!(sub_52c6c0(1), 4);
        assert_eq!(sub_52c6c0(2), 8);
    }
}
