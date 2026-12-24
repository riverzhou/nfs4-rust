//! Hundred-and-forty-third small batch: WSA refcount decrement gate.

/// `sub_559380`: old=counter; if old==0 return false(0); counter=old-1;
/// if old!=1 return true; else return WSACleanup()==0 (cleanup_success param).
pub fn sub_559380(counter: &mut u32, cleanup_success: bool) -> bool {
    let old = *counter;
    if old == 0 {
        return false;
    }
    *counter = old - 1;
    if old != 1 {
        return true;
    }
    cleanup_success
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wsa_refcount_decrement_gate_matches_decompile() {
        let mut c = 0u32;
        assert!(!sub_559380(&mut c, true));
        assert_eq!(c, 0);
        let mut c = 2u32;
        assert!(sub_559380(&mut c, false));
        assert_eq!(c, 1);
        let mut c = 1u32;
        assert!(sub_559380(&mut c, true));
        assert_eq!(c, 0);
        let mut c = 1u32;
        assert!(!sub_559380(&mut c, false));
        assert_eq!(c, 0);
    }
}
