//! Hundred-and-forty-second small batch: record word26 gate and table pointer identity.

#[derive(Debug, Clone, Copy)]
pub struct Record490 {
    pub w24: i16,
    pub w26: i16,
}
/// `sub_490F50`: select record by signed16 selector from a1+4; returns true iff
/// record.w26 != 100 and a1_addr == table_base + 280*(signext(w26)+signext(w24)).
pub fn sub_490f50(a1_addr: u32, selector: i16, records: &[Record490], table_base: u32) -> bool {
    let r = records[selector as usize];
    if r.w26 == 100 {
        return false;
    }
    let sum = i32::from(r.w26) + i32::from(r.w24);
    a1_addr == table_base.wrapping_add(280u32.wrapping_mul(sum as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word26_gate_and_table_pointer_identity_match_decompile() {
        let rs = [
            Record490 { w24: 2, w26: 3 },
            Record490 { w24: 1, w26: 100 },
            Record490 { w24: -2, w26: 1 },
        ];
        assert!(sub_490f50(1400, 0, &rs, 0));
        assert!(!sub_490f50(1404, 0, &rs, 0));
        assert!(!sub_490f50(28100, 1, &rs, 28000));
        assert!(!sub_490f50(28000, 1, &rs, 28000));
        assert!(sub_490f50(28000u32.wrapping_sub(280), 2, &rs, 28000));
    }
}
