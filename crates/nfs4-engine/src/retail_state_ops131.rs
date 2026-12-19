//! Hundred-and-thirty-first small batch: consume-and-clear linked state field36.

/// `sub_4E5560`: if a1 null or *a1==0 return0. Otherwise v2=*a1; optional
/// critical section omitted; v3=*(v2+36); *(v2+36)=0; return v3.
pub fn sub_4e5560(obj: &mut Option<u32>, field36: &mut u32) -> u32 {
    if obj.is_none() {
        return 0;
    }
    let v3 = *field36;
    *field36 = 0;
    v3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consume_and_clear_state_field_matches_decompile() {
        let mut obj = None;
        let mut f = 9u32;
        assert_eq!(sub_4e5560(&mut obj, &mut f), 0);
        assert_eq!(f, 9);
        let mut obj = Some(5u32);
        let mut f = 77u32;
        assert_eq!(sub_4e5560(&mut obj, &mut f), 77);
        assert_eq!(f, 0);
        let mut f = 0u32;
        assert_eq!(sub_4e5560(&mut obj, &mut f), 0);
        assert_eq!(f, 0);
    }
}
