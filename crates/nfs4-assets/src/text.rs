//! Localised string tables (`DATA/TEXT/TEXT.<LANG>`).
//!
//! Layout verified for all eight shipped languages:
//!
//! ```text
//! +0x00  u32 offset[0]      == byte length of the offset table
//! +0x04  u32 offset[1..]    absolute byte offset of each NUL-terminated string
//! ...    strings
//! ```
//!
//! `offset[0] == 9452` -> 2363 strings in every NFS4 language file.

use std::collections::HashMap;

use crate::AssetError;

#[derive(Debug, Clone, Default)]
pub struct Localization {
    pub strings: Vec<String>,
}

pub fn parse(bytes: &[u8]) -> Result<Localization, AssetError> {
    if bytes.len() < 8 {
        return Err(AssetError::Truncated);
    }
    let table_len = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    if table_len == 0 || !table_len.is_multiple_of(4) || table_len > bytes.len() {
        return Err(AssetError::BadValue("TEXT offset table length"));
    }
    let count = table_len / 4;
    if count > 1_000_000 {
        return Err(AssetError::BadValue("TEXT string count"));
    }
    let mut offsets = Vec::with_capacity(count);
    for i in 0..count {
        let o = 4 * i;
        offsets.push(u32::from_le_bytes(bytes[o..o + 4].try_into().unwrap()) as usize);
    }
    if offsets[0] != table_len {
        return Err(AssetError::BadValue("TEXT offset[0] != table length"));
    }
    // Memoise NUL-position scans per offset (duplicate offsets are common in
    // malformed tables) and bound the cumulative decoded string bytes so a
    // tiny input cannot fan out into gigabytes of output.
    const MAX_TOTAL_STRING_BYTES: usize = 256 * 1024 * 1024;
    let mut ends: HashMap<usize, usize> = HashMap::with_capacity(count);
    let mut strings = Vec::with_capacity(count);
    let mut total_bytes = 0usize;
    for &start in &offsets {
        if start >= bytes.len() {
            return Err(AssetError::BadValue("TEXT string offset"));
        }
        let end = match ends.get(&start) {
            Some(&end) => end,
            None => {
                let end = bytes[start..]
                    .iter()
                    .position(|&b| b == 0)
                    .map(|n| start + n)
                    .ok_or(AssetError::Truncated)?;
                ends.insert(start, end);
                end
            }
        };
        let raw = &bytes[start..end];
        // Compute the exact UTF-8 decoded size before allocating the String.
        let decoded_len: usize = raw
            .iter()
            .map(|&b| if b < 0x80 { 1 } else { 2 })
            .sum();
        total_bytes = total_bytes
            .checked_add(decoded_len)
            .ok_or(AssetError::BadValue("TEXT string bytes"))?;
        if total_bytes > MAX_TOTAL_STRING_BYTES {
            return Err(AssetError::BadValue("TEXT string bytes"));
        }
        strings.push(decode_latin1(raw));
    }
    Ok(Localization { strings })
}

impl Localization {
    pub fn get(&self, index: usize) -> Option<&str> {
        self.strings.get(index).map(String::as_str)
    }
}

/// Decode the shipped TEXT.<LANG> files as Latin-1 (Western accents are in
/// 0xA0..0xFF; the 0x80..0x9F control range is not used by these strings).
pub fn decode_latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_table() {
        // table_len = 8, offset[0]=8, offset[1]=8 -> one empty string.
        let mut b = Vec::new();
        b.extend_from_slice(&8u32.to_le_bytes());
        b.extend_from_slice(&8u32.to_le_bytes());
        b.push(0);
        let t = parse(&b).unwrap();
        assert_eq!(t.strings.len(), 2);
        assert_eq!(t.strings[0], "");
    }
}
