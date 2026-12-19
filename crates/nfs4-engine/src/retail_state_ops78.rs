//! Seventy-eighth small batch: keyed insertion into a count-prefixed record table.

/// `sub_52A120`: insertion into 1-based key/value slots (count at +228).
/// v4=vals[count+1]; shift while a2<=keys[i]; write key=a2,val=v4; count++;
/// returns new count (original returns object pointer).
pub fn sub_52a120(a2: u32, count: &mut u32, keys: &mut [u32], vals: &mut [u32]) -> u32 {
    let v1 = *count as usize;
    let v4 = vals[v1 + 1];
    let mut i = v1;
    while i > 0 && a2 <= keys[i] {
        keys[i + 1] = keys[i];
        vals[i + 1] = vals[i];
        i -= 1;
    }
    keys[i + 1] = a2;
    vals[i + 1] = v4;
    *count = v1 as u32 + 1;
    *count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyed_insertion_with_sentinel_value_matches_decompile() {
        let mut keys = [0u32; 8];
        let mut vals = [0u32; 8];
        let mut count = 0u32;
        vals[1] = 100;
        assert_eq!(sub_52a120(5, &mut count, &mut keys, &mut vals), 1);
        assert_eq!((count, keys[1], vals[1]), (1, 5, 100));
        vals[2] = 0;
        assert_eq!(sub_52a120(3, &mut count, &mut keys, &mut vals), 2);
        assert_eq!(
            (count, keys[1], vals[1], keys[2], vals[2]),
            (2, 3, 0, 5, 100)
        );
        vals[3] = 7;
        assert_eq!(sub_52a120(4, &mut count, &mut keys, &mut vals), 3);
        assert_eq!((keys[1], keys[2], keys[3]), (3, 4, 5));
        assert_eq!((vals[1], vals[2], vals[3]), (0, 7, 100));
    }
}
