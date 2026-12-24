//! Forty-ninth small batch: fixed-point lookup tables and saturated word sums.

/// `sub_57C3F0`: fill 13×16 f32 table: (i32(v2)>>16)>>i for v2=j*0x10000000.
pub fn sub_57c3f0(out: &mut [f32; 209]) -> i32 {
    for i in 0..13 {
        for j in 0..16 {
            let v2 = (j as i64 * 0x1000_0000i64) as i32;
            let v4 = (v2 >> 16) >> i;
            let idx = i * 16 + j + 1;
            out[idx] = v4 as f32;
        }
    }
    832
}
/// `sub_57C43C`: same table as int with <<8.
pub fn sub_57c43c(out: &mut [i32; 209]) -> i32 {
    for i in 0..13 {
        for j in 0..16 {
            let v2 = if j < 8 {
                j as i32 * 0x1000_0000
            } else {
                (j as u32 * 0x1000_0000) as i32
            };
            let v4 = ((v2 >> 16) >> i) << 8;
            out[i * 16 + j + 1] = v4;
        }
    }
    832
}
/// `sub_57CC40`: char-code→pixel value class dispatch with alignment rounding.
pub fn sub_57cc40(code: u8, high: i32, table: &[u8; 128]) -> i32 {
    if code == 123 {
        return high;
    }
    let mut v2 = i32::from(table[(code & 0x7F) as usize]);
    if v2 == 15 {
        v2 = 16;
    }
    let v3 = high.wrapping_mul(v2);
    let v4 = if code & 0xF0 == 0x40 {
        v3.wrapping_add(15) & !0xF
    } else {
        v3.wrapping_add(7) & !0x7
    };
    v4 >> 3
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct List49 {
    pub head: u32,
    pub tail: u32,
    pub count: u32,
    pub dirty: u32,
}
/// `sub_4E58F0`: unlink node index a2 (prev/next stored in nodes[a2]).
pub fn sub_4e58f0(container: &mut List49, a2: u32, nodes: &mut [[u32; 2]]) {
    let idx = a2 as usize;
    let prev = nodes[idx][0];
    let next = nodes[idx][1];
    if container.head == a2 {
        container.head = next;
    }
    if container.tail == a2 {
        container.tail = prev;
    }
    if next != 0 {
        nodes[next as usize][0] = prev;
    }
    if prev != 0 {
        nodes[prev as usize][1] = next;
    }
    container.count -= 1;
    container.dirty = 1;
}
/// `sub_57B290`: a1 adjacent signed-16 pairs with saturation → u16 outputs.
pub fn sub_57b290(a1: usize, src: &[u16], out: &mut [u16]) {
    for k in 0..a1 {
        let sum = i32::from(src[2 * k] as i16) + i32::from(src[2 * k + 1] as i16);
        out[k] = sum.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16 as u16;
    }
}
/// `sub_57B0B0`: saturated 16-bit pair sums, xor0x8000 then high byte.
pub fn sub_57b0b0(a1: usize, src: &[u16], out: &mut [u8]) {
    for k in 0..a1 {
        let sum = i32::from(src[2 * k] as i16) + i32::from(src[2 * k + 1] as i16);
        let sat = sum.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16 as u16;
        out[k] = (((sat ^ 0x8000) >> 8) & 0xFF) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_point_tables_match_decompile() {
        let mut f = [0.0f32; 209];
        assert_eq!(sub_57c3f0(&mut f), 832);
        assert_eq!(f[1], 0.0);
        assert_eq!(f[2], 4096.0);
        assert_eq!(f[16], -4096.0);
        assert_eq!(f[17], 0.0);
        assert_eq!(f[18], 2048.0);
        assert_eq!(f[208], -1.0);
        let mut d = [0i32; 209];
        assert_eq!(sub_57c43c(&mut d), 832);
        assert_eq!(d[2], 4096 << 8);
        assert_eq!(d[16], (-4096) << 8);
        assert_eq!(d[18], 2048 << 8);
        assert_eq!(d[208], -256);
        let mut table = [15u8; 128];
        assert_eq!(sub_57cc40(0x40, 2, &table), 4);
        assert_eq!(sub_57cc40(0x10, 2, &table), 4);
        assert_eq!(sub_57cc40(123, -5, &table), -5);
        table[66] = 3;
        assert_eq!(sub_57cc40(0x42, 5, &table), 2);
    }

    #[test]
    fn list_unlink_and_saturated_sums_match_decompile() {
        let mut c = List49 {
            head: 1,
            tail: 3,
            count: 3,
            dirty: 0,
        };
        let mut nodes = vec![[0u32; 2]; 4];
        nodes[1] = [0, 2];
        nodes[2] = [1, 3];
        nodes[3] = [2, 0];
        sub_4e58f0(&mut c, 2, &mut nodes);
        assert_eq!(c.count, 2);
        assert_eq!(c.dirty, 1);
        assert_eq!((nodes[1][1], nodes[3][0]), (3, 1));
        let mut c = List49 {
            head: 1,
            tail: 3,
            count: 3,
            dirty: 0,
        };
        let mut nodes = vec![[0u32; 2]; 4];
        nodes[1] = [0, 2];
        nodes[2] = [1, 3];
        nodes[3] = [2, 0];
        sub_4e58f0(&mut c, 1, &mut nodes);
        assert_eq!((c.head, c.tail), (2, 3));
        assert_eq!(nodes[2][0], 0);
        let src = [
            30000u16,
            30000,
            (-30000i16) as u16,
            (-30000i16) as u16,
            1,
            2,
        ];
        let mut out = [0u16; 3];
        sub_57b290(3, &src, &mut out);
        assert_eq!(out, [32767, 0x8000, 3]);
        let mut b = [0u8; 3];
        sub_57b0b0(3, &src, &mut b);
        assert_eq!(b, [0xFF, 0x00, 0x80]);
    }
}
