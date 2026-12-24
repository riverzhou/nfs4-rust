//! Hundred-and-twenty-fourth small batch: object-table field reinitialization.

/// `sub_405630`: after clearing two buffers (omitted), loop i<count over table
/// objects: obj[652]=0,obj[656]=0,obj[664]=base+12*i; return count.
/// Each fields row models [field652,field656,field664].
pub fn sub_405630(count: usize, base: u32, fields: &mut [[u32; 3]]) -> usize {
    for i in 0..count {
        fields[i][0] = 0;
        fields[i][1] = 0;
        fields[i][2] = base.wrapping_add(12u32.wrapping_mul(i as u32));
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_table_field_reinit_matches_decompile() {
        let mut f = [[9u32; 3]; 3];
        assert_eq!(sub_405630(2, 1000, &mut f), 2);
        assert_eq!(f[0], [0, 0, 1000]);
        assert_eq!(f[1], [0, 0, 1012]);
        assert_eq!(f[2], [9, 9, 9]);
    }
}
