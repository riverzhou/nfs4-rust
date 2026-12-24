//! Ninety-eighth small batch: three COM call-kind wrappers and circuit parsing.

fn call_kind(kind: u32, a2: u32, callback_result: i32, args: &mut [u32; 3]) -> i32 {
    args[0] = kind;
    args[2] = a2;
    callback_result
}
/// `sub_551080`: v4[0]=4, v4[2]=a2, v3=0; call vtable+48 and return v3.
pub fn sub_551080(a2: u32, callback_result: i32, args: &mut [u32; 3]) -> i32 {
    call_kind(4, a2, callback_result, args)
}
/// `sub_5510B0`: same with request kind2.
pub fn sub_5510b0(a2: u32, callback_result: i32, args: &mut [u32; 3]) -> i32 {
    call_kind(2, a2, callback_result, args)
}
/// `sub_5510E0`: same with request kind0x20000.
pub fn sub_5510e0(a2: u32, callback_result: i32, args: &mut [u32; 3]) -> i32 {
    call_kind(0x20000, a2, callback_result, args)
}
/// `sub_475E90`: sscanf(field24,"CIRCUIT%d",&v2); store v2 to dword_68AB04; ret5.
pub fn sub_475e90(s: &str, dword_68ab04: &mut i32) -> i32 {
    if let Some(rest) = s.strip_prefix("CIRCUIT") {
        if let Ok(v) = rest.trim_start().parse::<i32>() {
            *dword_68ab04 = v;
        }
    }
    5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn com_kind_wrappers_and_circuit_parse_match_decompile() {
        let mut args = [9u32; 3];
        assert_eq!(sub_551080(55, 77, &mut args), 77);
        assert_eq!(args, [4, 9, 55]);
        let mut args = [9u32; 3];
        assert_eq!(sub_5510b0(55, 77, &mut args), 77);
        assert_eq!(args, [2, 9, 55]);
        let mut args = [9u32; 3];
        assert_eq!(sub_5510e0(55, 77, &mut args), 77);
        assert_eq!(args, [0x20000, 9, 55]);
        let mut v = 0i32;
        assert_eq!(sub_475e90("CIRCUIT12", &mut v), 5);
        assert_eq!(v, 12);
        assert_eq!(sub_475e90("CIRCUIT-7", &mut v), 5);
        assert_eq!(v, -7);
        assert_eq!(sub_475e90("NOPE", &mut v), 5);
        assert_eq!(v, -7);
    }
}
