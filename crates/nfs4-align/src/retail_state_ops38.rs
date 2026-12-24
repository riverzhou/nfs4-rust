//! Thirty-eighth small batch: record read/average, list push/pop state.

/// `sub_439520`: read record20*a2: out4[0..3]=dwords 0/4/8; word12 signed to a3;
/// flags byte19&3:1→/2, 2→*2. Return0 or−1 when a2>=count.
pub fn sub_439520(a2: usize, count: u32, records: &[u8], a3: &mut i16, a4: &mut [u32; 3]) -> i32 {
    if a2 as u32 >= count {
        return -1;
    }
    let base = 20 * a2;
    for i in 0..3 {
        let off = base + 4 * i;
        a4[i] = u32::from_le_bytes([
            records[off],
            records[off + 1],
            records[off + 2],
            records[off + 3],
        ]);
    }
    let mut w = i16::from_le_bytes([records[base + 12], records[base + 13]]);
    match records[base + 19] & 3 {
        1 => w >>= 1,
        2 => w = w.wrapping_mul(2),
        _ => {}
    }
    *a3 = w;
    0
}
/// `sub_439880`: average four RGB dwords selected by four u16 indices, alpha=FF.
pub fn sub_439880(a2: u32, field64_present: bool, indices: [u16; 4], table: &[u32]) -> u32 {
    if a2 == 0 || !field64_present {
        return 0xFF7F_7F7F;
    }
    let v4 = table[indices[0] as usize];
    let v5 = table[indices[1] as usize];
    let v6 = table[indices[2] as usize];
    let v7 = table[indices[3] as usize];
    let low = ((v7 & 0xFF) + (v5 & 0xFF) + (v4 & 0xFF) + (v6 & 0xFF)) >> 2;
    let mid = (((v6 & 0xFF00) + (v5 & 0xFF00) + (v4 & 0xFF00) + (v7 & 0xFF00)) >> 2) & 0xFF00;
    let high = (((v6 & 0xFF_0000) + (v4 & 0xFF_0000) + (v5 & 0xFF_0000) + (v7 & 0xFF_0000)) >> 2)
        & 0xFF_0000;
    (low as u8 as u32) | mid | high | 0xFF00_0000
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct State510b20 {
    pub fe0: u32,
    pub fe4: u32,
}
/// `sub_510B20`: append a1 when both args nonzero; if head exists write target=a1;
/// set fe4=a2 and return a2. Returns0 for invalid args.
pub fn sub_510b20(a1: u32, a2: u32, state: &mut State510b20, target: &mut u32) -> u32 {
    if a1 != 0 && a2 != 0 {
        if state.fe0 != 0 {
            *target = a1;
        } else {
            state.fe0 = a1;
        }
        state.fe4 = a2;
        a2
    } else {
        0
    }
}
/// `sub_510C00`: clear *fe4 if set, output [fe0,fe4]; fe4 unchanged.
pub fn sub_510c00(out: &mut [u32; 2], state: &State510b20, target: Option<&mut u32>) {
    if let Some(t) = target {
        if state.fe4 != 0 {
            *t = 0;
        }
    }
    out[0] = state.fe0;
    out[1] = state.fe4;
}
/// `sub_4EFF00`: same reset/output semantics for global pair 823C94/823C98.
pub fn sub_4eff00(out: &mut [u32; 2], g94: u32, g98: u32, target: Option<&mut u32>) {
    if let Some(t) = target {
        if g98 != 0 {
            *t = 0;
        }
    }
    out[0] = g94;
    out[1] = g98;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_read_and_color_average_match_decompile() {
        let mut recs = vec![0u8; 40];
        for i in 0..3 {
            recs[4 * i..4 * i + 4].copy_from_slice(&(11u32 * (i as u32 + 1)).to_le_bytes());
        }
        recs[12..14].copy_from_slice(&100i16.to_le_bytes());
        recs[19] = 1;
        let mut w = 0i16;
        let mut a4 = [0u32; 3];
        assert_eq!(sub_439520(0, 2, &recs, &mut w, &mut a4), 0);
        assert_eq!(a4, [11, 22, 33]);
        assert_eq!(w, 50);
        recs[19] = 2;
        assert_eq!(sub_439520(0, 2, &recs, &mut w, &mut a4), 0);
        assert_eq!(w, 200);
        assert_eq!(sub_439520(2, 2, &recs, &mut w, &mut a4), -1);
        let table = [0x0010_2030u32, 0x0030_4050, 0x0050_6070, 0x0070_8090];
        assert_eq!(sub_439880(1, true, [0, 1, 2, 3], &table), 0xFF40_5060);
        assert_eq!(sub_439880(0, true, [0, 1, 2, 3], &table), 0xFF7F_7F7F);
        assert_eq!(sub_439880(1, false, [0, 1, 2, 3], &table), 0xFF7F_7F7F);
    }

    #[test]
    fn list_push_pop_globals_match_decompile() {
        let mut st = State510b20::default();
        let mut target = 99u32;
        assert_eq!(sub_510b20(0, 2, &mut st, &mut target), 0);
        assert_eq!(sub_510b20(1, 2, &mut st, &mut target), 2);
        assert_eq!((st.fe0, st.fe4, target), (1, 2, 99));
        assert_eq!(sub_510b20(3, 4, &mut st, &mut target), 4);
        assert_eq!((st.fe0, st.fe4, target), (1, 4, 3));
        let mut out = [0u32; 2];
        let mut t = 77u32;
        sub_510c00(&mut out, &st, Some(&mut t));
        assert_eq!((out, t, st.fe4), ([1, 4], 0, 4));
        let mut out = [0u32; 2];
        let mut t = 77u32;
        sub_4eff00(&mut out, 10, 20, Some(&mut t));
        assert_eq!((out, t), ([10, 20], 0));
        let mut out = [0u32; 2];
        let mut t = 77u32;
        sub_4eff00(&mut out, 10, 0, Some(&mut t));
        assert_eq!((out, t), ([10, 0], 77));
    }
}
