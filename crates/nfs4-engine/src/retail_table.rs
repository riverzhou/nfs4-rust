//! Accessors over the retail table layout used by `sub_54C348` / `sub_54C355`.
//!
//! Input struct `a1` (in-memory pointer):
//!   +0x08  u32 count
//!   +0x10 + 8*i  u32 field16[i]
//!   +0x14 + 8*i  u32 field20[i]   (relative offset from a1)
//!
//! `sub_54C348(a1, i)` returns `a1 + field20[i]` (or null when i>=count).
//! `sub_54C355(a1, i, out)` writes `field16[i]` to *out (or 0 when out of
//! bounds) and returns that field value.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexedOffsetTable {
    pub count: u32,
    /// `(field16, field20)` pairs, one per index (stride 8 bytes in memory).
    pub entries: Vec<(u32, u32)>,
}

impl IndexedOffsetTable {
    /// `sub_54C348`: `Some(base + field20[index])`, or `None` when out of range.
    pub fn resolve_relative(&self, base: usize, index: u32) -> Option<usize> {
        if index >= self.count {
            return None;
        }
        self.entries
            .get(index as usize)
            .map(|&(_, off20)| base.wrapping_add(off20 as usize))
    }

    /// `sub_54C355`: writes `*out = field16[index]` (or 0 out of bounds) and
    /// returns that same u32 when the entry exists.
    pub fn read_field16(&self, index: u32, out: &mut u32) -> Option<u32> {
        if index >= self.count {
            *out = 0;
            return None;
        }
        let value = self.entries.get(index as usize).map(|e| e.0).unwrap_or(0);
        *out = value;
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> IndexedOffsetTable {
        IndexedOffsetTable {
            count: 3,
            entries: vec![(0x10, 0x100), (0x20, 0x200), (0x30, 0x300)],
        }
    }

    #[test]
    fn resolve_relative_matches_sub_54c348_in_bounds() {
        let t = table();
        assert_eq!(t.resolve_relative(0x1000, 0), Some(0x1100));
        assert_eq!(t.resolve_relative(0x1000, 1), Some(0x1200));
        assert_eq!(t.resolve_relative(0x1000, 2), Some(0x1300));
        assert_eq!(t.resolve_relative(0x1000, 3), None);
        assert_eq!(t.resolve_relative(0x1000, u32::MAX), None);
    }

    #[test]
    fn read_field16_matches_sub_54c355_and_zeroes_out_on_bounds() {
        let t = table();
        let mut out = 99;
        assert_eq!(t.read_field16(1, &mut out), Some(0x20));
        assert_eq!(out, 0x20);
        assert_eq!(t.read_field16(3, &mut out), None);
        assert_eq!(out, 0);
    }
}
