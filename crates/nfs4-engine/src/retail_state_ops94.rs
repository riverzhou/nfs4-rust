//! Ninety-fourth small batch: unaligned byte-buffer color update and wrapper.

/// `sub_565724`: if buf[3]!=0, average signed bytes5/4 into byte8, then
/// byte8 = (signed(byte8)*signed(byte3))>>7; invoke callback at +3548 with
/// (base+3524, signed(byte8), signed(byte8)). Else byte8=0. Returns callback
/// result when invoked else base pointer.
pub fn sub_565724(
    buf: &mut [u8],
    base_addr: i32,
    callback_result: i32,
    cb_args: &mut [i32; 3],
) -> i32 {
    if buf[3] != 0 {
        let avg = ((buf[5] as i8 as i32) + (buf[4] as i8 as i32)) >> 1;
        buf[8] = avg as u8;
        let prod = (buf[8] as i8 as i32) * (buf[3] as i8 as i32);
        let v = prod >> 7;
        buf[8] = v as u8;
        let arg = buf[8] as i8 as i32;
        cb_args[0] = base_addr.wrapping_add(3524);
        cb_args[1] = arg;
        cb_args[2] = arg;
        callback_result
    } else {
        buf[8] = 0;
        base_addr
    }
}
/// `sub_55B760`: store a1 as global dword_5C597C and invoke dword_9E7FD8 on
/// field16 (callback result supplied); returns that result.
pub fn sub_55b760(a1: u32, field16: u32, saved: &mut u32, callback_result: i32) -> i32 {
    let _ = field16;
    *saved = a1;
    callback_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unaligned_color_update_and_wrapper_match_decompile() {
        let mut b = [0u8; 16];
        let mut args = [9i32; 3];
        assert_eq!(sub_565724(&mut b, 1000, 77, &mut args), 1000);
        assert_eq!(b[8], 0);
        assert_eq!(args, [9, 9, 9]);
        b[3] = 2;
        b[4] = 100;
        b[5] = 100;
        assert_eq!(sub_565724(&mut b, 1000, 77, &mut args), 77);
        assert_eq!(b[8], 1);
        assert_eq!(args, [4524, 1, 1]);
        b[3] = 2;
        b[4] = 156;
        b[5] = 156;
        assert_eq!(sub_565724(&mut b, 1000, 77, &mut args), 77);
        assert_eq!(b[8], 254);
        assert_eq!(args, [4524, -2, -2]);
        let mut saved = 0u32;
        assert_eq!(sub_55b760(123, 456, &mut saved, 789), 789);
        assert_eq!(saved, 123);
    }
}
