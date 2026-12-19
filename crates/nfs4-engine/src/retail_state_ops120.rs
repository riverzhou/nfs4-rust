//! Hundred-and-twentieth small batch: client rectangle dimension extraction.

/// `sub_54F880`: GetClientRect yields (left,top,right,bottom); out_w=right-left,
/// out_h=bottom-top; returns out_h.
pub fn sub_54f880(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    out_w: &mut i32,
    out_h: &mut i32,
) -> i32 {
    let w = right.wrapping_sub(left);
    let h = bottom.wrapping_sub(top);
    *out_w = w;
    *out_h = h;
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_rectangle_dimensions_match_decompile() {
        let (mut w, mut h) = (0i32, 0i32);
        assert_eq!(sub_54f880(10, 20, 110, 220, &mut w, &mut h), 200);
        assert_eq!((w, h), (100, 200));
        let (mut w, mut h) = (9i32, 9i32);
        assert_eq!(sub_54f880(-5, -7, 5, 13, &mut w, &mut h), 20);
        assert_eq!((w, h), (10, 20));
    }
}
