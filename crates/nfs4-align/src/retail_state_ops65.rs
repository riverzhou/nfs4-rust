//! Sixty-fifth small batch: pool node allocation, two pool resets, and field gate.

/// `sub_40A040`: pop free node head; append at tail of obj list; fill [a2,a1,0].
pub fn sub_40a040(
    a1: u32,
    a2: u32,
    obj_head: &mut u32,
    free_head: &mut u32,
    nodes: &mut [[u32; 3]],
) -> u32 {
    let v3 = *free_head;
    let mut v6 = *obj_head;
    if v6 != 0 {
        while nodes[v6 as usize][2] != 0 {
            v6 = nodes[v6 as usize][2];
        }
        nodes[v6 as usize][2] = v3;
    } else {
        *obj_head = v3;
    }
    let v7 = v3 as usize;
    let v4 = nodes[v7][2];
    nodes[v7][0] = a2;
    nodes[v7][1] = a1;
    nodes[v7][2] = 0;
    *free_head = v4;
    v3
}
/// `sub_40A1A0`: reset two 32-entry pool chains (next=i+1 or0) and return31.
pub fn sub_40a1a0(pool1: &mut [[u32; 3]; 32], pool2: &mut [[u32; 3]; 32]) -> i32 {
    for i in 0..32usize {
        pool1[i][0] = 0;
        pool1[i][1] = 0;
        pool1[i][2] = if i >= 31 { 0 } else { (i + 1) as u32 };
    }
    for j in 0..32usize {
        pool2[j][0] = 0;
        pool2[j][2] = if j >= 31 { 0 } else { (j + 1) as u32 };
    }
    31
}
/// `sub_416FE0`: select threshold/field2052 and set bit flags / field2100.
#[allow(clippy::too_many_arguments)]
pub fn sub_416fe0(
    byte1918: u8,
    byte1449: &mut u8,
    f2036: f32,
    f2052: &mut f32,
    byte2055: &mut u8,
    field2100: &mut u32,
    field1448: u32,
    high2042: i32,
    flag7c4cf0: u32,
) {
    const THRESH: f32 = 2.23515;
    if byte1918 & 2 != 0 {
        *byte1449 |= 2;
    } else {
        *byte1449 &= !2;
    }
    let v1 = f2036.abs();
    if f64::from(v1) >= f64::from(THRESH) {
        *f2052 = f2036;
        if flag7c4cf0 != u32::from(*byte1449 & 2 == 0) && *f2052 > 0.0 {
            *field2100 = 0;
            return;
        }
    } else {
        *f2052 = THRESH;
        if flag7c4cf0 != (field1448 & 0x200) {
            *byte2055 ^= 0x80;
        }
        if high2042 <= 0 || *byte1449 & 2 == 0 {
            *field2100 = 0;
            return;
        }
    }
    *field2100 = 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_allocate_append_and_reset_match_decompile() {
        let mut nodes = vec![[0u32; 3]; 4];
        nodes[2][2] = 3;
        let (mut obj, mut free) = (0u32, 2u32);
        assert_eq!(sub_40a040(10, 11, &mut obj, &mut free, &mut nodes), 2);
        assert_eq!((obj, free), (2, 3));
        assert_eq!(nodes[2], [11, 10, 0]);
        assert_eq!(sub_40a040(12, 13, &mut obj, &mut free, &mut nodes), 3);
        assert_eq!((obj, free), (2, 0));
        assert_eq!(nodes[2], [11, 10, 3]);
        assert_eq!(nodes[3], [13, 12, 0]);
        let mut p1 = [[9u32; 3]; 32];
        let mut p2 = [[9u32; 3]; 32];
        assert_eq!(sub_40a1a0(&mut p1, &mut p2), 31);
        assert_eq!((p1[0][0], p1[0][1], p1[0][2]), (0, 0, 1));
        assert_eq!((p1[30][0], p1[30][1], p1[30][2]), (0, 0, 31));
        assert_eq!((p1[31][0], p1[31][1], p1[31][2]), (0, 0, 0));
        assert_eq!((p2[0][0], p2[0][1], p2[0][2]), (0, 9, 1));
        assert_eq!((p2[31][0], p2[31][1], p2[31][2]), (0, 9, 0));
    }

    #[test]
    fn threshold_gate_flags_match_decompile() {
        let (mut b1449, mut f2052, mut b2055, mut f2100) = (0u8, 0.0f32, 0u8, 7u32);
        sub_416fe0(
            2, &mut b1449, 3.0, &mut f2052, &mut b2055, &mut f2100, 0, 0, 1,
        );
        assert_eq!((b1449, f2052, f2100, b2055), (2, 3.0, 0, 0));
        let (mut b1449, mut f2052, mut b2055, mut f2100) = (0u8, 0.0f32, 0u8, 7u32);
        sub_416fe0(
            2, &mut b1449, 3.0, &mut f2052, &mut b2055, &mut f2100, 0, 0, 0,
        );
        assert_eq!(f2100, 1);
        let (mut b1449, mut f2052, mut b2055, mut f2100) = (2u8, 0.0f32, 0u8, 7u32);
        sub_416fe0(
            0, &mut b1449, -3.0, &mut f2052, &mut b2055, &mut f2100, 0, 0, 1,
        );
        assert_eq!((b1449, f2052, f2100), (0, -3.0, 1));
        let (mut b1449, mut f2052, mut b2055, mut f2100) = (0u8, 0.0f32, 0u8, 7u32);
        sub_416fe0(
            2, &mut b1449, 1.0, &mut f2052, &mut b2055, &mut f2100, 0x200, 1, 0,
        );
        assert_eq!((b1449, f2052, b2055, f2100), (2, 2.23515, 0x80, 1));
        let (mut b1449, mut f2052, mut b2055, mut f2100) = (2u8, 0.0f32, 0u8, 7u32);
        sub_416fe0(
            2, &mut b1449, 1.0, &mut f2052, &mut b2055, &mut f2100, 0x200, 0, 0,
        );
        assert_eq!(f2100, 0);
    }
}
