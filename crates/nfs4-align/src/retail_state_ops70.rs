//! Seventieth small batch: three palette-indexed RGB packing/combining kernels.

/// Six lookup tables used by sub_56070C/7DF/8A6.
pub struct ColorTables<'a> {
    pub ta: &'a [u32; 256],
    pub tb: &'a [u32; 256],
    pub tc: &'a [u32; 256],
    pub t540: &'a [u32; 512],
    pub t9c8: &'a [u32; 512],
    pub t9ee: &'a [u32; 512],
}
fn split(c: &ColorTables<'_>, v: u32) -> (u32, u32) {
    let v5 = c.ta[(v & 0xFF) as usize];
    let v6 = c.tb[((v >> 24) & 0xFF) as usize];
    let v7 = c.tc[((v >> 8) & 0xFF) as usize];
    let v8 = v7
        .wrapping_add(v5)
        .wrapping_add(c.tb[((v >> 16) & 0xFF) as usize]);
    let s1 = v5.wrapping_add(v6).wrapping_add(v7);
    let low = c.t540[(s1 & 0x1FF) as usize]
        .wrapping_add(c.t9c8[((s1 & 0xFF800) >> 11) as usize])
        .wrapping_add(c.t9ee[(s1 >> 23) as usize]);
    let high = c.t9c8[((v8 & 0xFF800) >> 11) as usize]
        .wrapping_add(c.t540[(v8 & 0x1FF) as usize])
        .wrapping_add(c.t9ee[(v8 >> 23) as usize]);
    (low, high)
}
/// `sub_56070C`: combine low16 of first sum with high16 of second.
pub fn sub_56070c(c: &ColorTables<'_>, src: &[u32], out: &mut [u32]) -> u32 {
    let mut result = 0u32;
    for (i, &v) in src.iter().enumerate() {
        let (low, high) = split(c, v);
        result = (low as u16 as u32) | (high & 0xFFFF_0000);
        out[i] = result;
    }
    result
}
/// `sub_5607DF`: write first sum and second sum as two dwords per input.
pub fn sub_5607df(c: &ColorTables<'_>, src: &[u32], out: &mut [u32]) -> u32 {
    let mut result = 0u32;
    for (i, &v) in src.iter().enumerate() {
        let (low, high) = split(c, v);
        out[2 * i] = low;
        result = high;
        out[2 * i + 1] = result;
    }
    result
}
/// `sub_5608A6`: average two inputs per-byte (7-bit mask), look up and write
/// two channel sums (no mask).
pub fn sub_5608a6(c: &ColorTables<'_>, a: &[u32], b: &[u32], out: &mut [u32]) -> u32 {
    let mut result = 0u32;
    for i in 0..a.len() {
        let v6 = b[i].wrapping_add(a[i]);
        let v7 = (v6 >> 1) & 0x7F7F_7F7F;
        let v8 = (v7 >> 16) & 0xFFFF;
        let v9 = c.tc[((v7 >> 8) & 0xFF) as usize].wrapping_add(c.ta[(v7 & 0xFF) as usize]);
        let v10 = v9.wrapping_add(c.tb[((v7 >> 24) & 0xFF) as usize]);
        let v11 = v9.wrapping_add(c.tb[(v8 & 0xFF) as usize]);
        out[2 * i] = c.t9c8[((v10 >> 11) & 0x1FF) as usize]
            .wrapping_add(c.t9ee[(v10 >> 23) as usize])
            .wrapping_add(c.t540[(v10 & 0x1FF) as usize]);
        result = c.t540[(v11 & 0x1FF) as usize]
            .wrapping_add(c.t9ee[(v11 >> 23) as usize])
            .wrapping_add(c.t9c8[((v11 >> 11) & 0x1FF) as usize]);
        out[2 * i + 1] = result;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> (
        [u32; 256],
        [u32; 256],
        [u32; 256],
        [u32; 512],
        [u32; 512],
        [u32; 512],
    ) {
        let (mut ta, mut tb, mut tc) = ([0u32; 256], [0u32; 256], [0u32; 256]);
        ta[1] = 1000;
        tb[4] = 2000;
        tc[2] = 3000;
        tb[3] = 4000;
        let (mut t540, mut t9c8, mut t9ee) = ([0u32; 512], [0u32; 512], [0u32; 512]);
        t540[368] = 1;
        t9c8[2] = 2;
        t9ee[0] = 4;
        t540[320] = 0x10000;
        t9c8[3] = 16;
        (ta, tb, tc, t540, t9c8, t9ee)
    }

    #[test]
    fn palette_indexed_color_kernels_match_decompile() {
        let (ta, tb, tc, t540, t9c8, t9ee) = tables();
        let c = ColorTables {
            ta: &ta,
            tb: &tb,
            tc: &tc,
            t540: &t540,
            t9c8: &t9c8,
            t9ee: &t9ee,
        };
        let src = [0x0403_0201u32];
        let mut out = [0u32; 1];
        assert_eq!(sub_56070c(&c, &src, &mut out), 0x0001_0007);
        let mut out2 = [0u32; 2];
        assert_eq!(sub_5607df(&c, &src, &mut out2), 0x0001_0014);
        assert_eq!(out2, [7, 0x0001_0014]);
        let mut out3 = [0u32; 2];
        assert_eq!(sub_5608a6(&c, &src, &src, &mut out3), 0x0001_0014);
        assert_eq!(out3, [7, 0x0001_0014]);
    }
}
