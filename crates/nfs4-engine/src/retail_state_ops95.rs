//! Ninety-fifth small batch: window defaults and derived size cache.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window580780 {
    pub d5c3930: u32,
    pub d5c3928: u32,
    pub d5c3948: i32,
    pub d5c392c: u32,
    pub d5c394c: i32,
}
/// `sub_580780`: default a1/a2/a3 to 640/480/16 when 0; store sizes and
/// differences vs previous globals. If old flag==0 return tail callback result,
/// else return old dword_5C3944 value.
#[allow(clippy::too_many_arguments)]
pub fn sub_580780(
    mut a1: u32,
    mut a2: u32,
    mut a3: u32,
    g5c3940: i32,
    g5c3944: i32,
    g5c3908: u32,
    tail_result: i32,
    out: &mut Window580780,
) -> i32 {
    if a1 == 0 {
        a1 = 640;
    }
    if a2 == 0 {
        a2 = 480;
    }
    if a3 == 0 {
        a3 = 16;
    }
    out.d5c3930 = a3;
    out.d5c3928 = a1;
    out.d5c3948 = (a1 as i32).wrapping_sub(g5c3940);
    out.d5c392c = a2;
    out.d5c394c = (a2 as i32).wrapping_sub(g5c3944);
    if g5c3908 == 0 {
        tail_result
    } else {
        g5c3944
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_defaults_and_size_cache_match_decompile() {
        let mut st = Window580780 {
            d5c3930: 0,
            d5c3928: 0,
            d5c3948: 0,
            d5c392c: 0,
            d5c394c: 0,
        };
        assert_eq!(sub_580780(0, 0, 0, 100, 50, 1, 999, &mut st), 50);
        assert_eq!(
            st,
            Window580780 {
                d5c3930: 16,
                d5c3928: 640,
                d5c3948: 540,
                d5c392c: 480,
                d5c394c: 430
            }
        );
        let mut st = Window580780 {
            d5c3930: 0,
            d5c3928: 0,
            d5c3948: 0,
            d5c392c: 0,
            d5c394c: 0,
        };
        assert_eq!(sub_580780(800, 600, 32, 100, 50, 0, 999, &mut st), 999);
        assert_eq!(
            st,
            Window580780 {
                d5c3930: 32,
                d5c3928: 800,
                d5c3948: 700,
                d5c392c: 600,
                d5c394c: 550
            }
        );
    }
}
