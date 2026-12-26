//! Indexed / true-colour FSH texture archives (`SHPI`).
//!
//! Layout verified against all 321 archives shipped with NFS4 (see
//! `docs/ASSET_FORMATS.md` §4):
//!
//! ```text
//! +0x00  "SHPI", i32 fileSize, i32 numEntries, "GIMX"
//! +0x10  { char name[4]; i32 offset; } * numEntries
//! entry: { i32 code; i16 width; i16 height; i16 misc[4]; }
//!        payload (width*height*bpp/8)
//!        optional attachments chained by (code >> 8)
//! ```
//!
//! Only formats `0x78` (RGB565), `0x7B` (indexed 8-bit + ARGB1555 palette),
//! `0x7D` (BGRA8888), `0x7E` (ARGB1555) and `0x7F` (BGR888) occur in NFS4.
//! There are no mipmaps and no DXT data in this title.

use std::collections::HashMap;

use crate::AssetError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FshImage {
    pub index: usize,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub format: u8,
    /// Tightly packed RGBA8, row major, top-down.
    pub rgba: Vec<u8>,
}

impl FshImage {
    /// Format id written by [`FshImage::encode`]: ARGB8888 (`0x7D`), stored
    /// on disk as B,G,R,A.  It is the only NFS4 bitmap format that carries
    /// arbitrary 8-bit RGBA without loss; palettes are 1555/565 and RGB565
    /// and RGB888 have no alpha at all.
    pub const ENCODE_FORMAT: u8 = 0x7D;

    /// Encode this image as a single-entry original FSH (`SHPI`) archive.
    ///
    /// Layout: 16-byte `SHPI` header, one 8-byte directory entry (header
    /// offset 24), one 16-byte entry header (`code = 0x7D`) and
    /// `width * height * 4` texels in B,G,R,A order.  There are no
    /// attachments: no palette, no mip levels, no text chunk.
    ///
    /// The alpha byte is copied verbatim (no 1-bit or 4-bit quantisation),
    /// so `parse(&image.encode())` yields the same pixels for *every*
    /// RGBA8 input (including fully transparent texels with non-black RGB).
    /// For an image whose `format` is already `0x7D`, whose `index` is 0 and
    /// whose `name` is exactly four bytes, the decoded image is `== self`:
    ///
    /// ```ignore
    /// let img = FshImage {
    ///     index: 0, name: "T3ED".into(), width: 1, height: 1,
    ///     format: FshImage::ENCODE_FORMAT, rgba: vec![1, 2, 3, 4],
    /// };
    /// let back = fsh::parse(&img.encode().unwrap()).unwrap();
    /// assert_eq!(back.image(0).unwrap(), &img);
    /// ```
    ///
    /// For any other input the pixels, width, height and name still survive
    /// exactly, but `format` reads back as `0x7D` and `index` as 0.
    ///
    /// Errors when `rgba.len() != width * height * 4`, when a dimension is
    /// outside the parser's `1..=4096` range, or when `name` is not exactly
    /// four bytes (the directory field is a fixed 4-byte array and is never
    /// NUL terminated).
    pub fn encode(&self) -> Result<Vec<u8>, AssetError> {
        if self.width == 0 || self.height == 0 || self.width > 4096 || self.height > 4096 {
            return Err(AssetError::BadValue("FSH dimensions"));
        }
        let pixel_bytes = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|n| n.checked_mul(4))
            .ok_or(AssetError::BadValue("FSH dimensions"))?;
        if self.rgba.len() != pixel_bytes {
            return Err(AssetError::BadValue("FSH RGBA length"));
        }
        if self.name.len() != 4 {
            return Err(AssetError::BadValue("FSH entry name must be 4 bytes"));
        }

        // header (16) + one directory entry (8) + entry header (16)
        const ENTRY_OFFSET: u32 = 16 + 8;
        let total = ENTRY_OFFSET as usize + 16 + pixel_bytes;
        let total_u32 = u32::try_from(total).map_err(|_| AssetError::BadValue("FSH file size"))?;
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(b"SHPI");
        out.extend_from_slice(&total_u32.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(b"GIMX");
        // directory entry: 4-byte name + absolute offset of the entry header
        out.extend_from_slice(self.name.as_bytes());
        out.extend_from_slice(&ENTRY_OFFSET.to_le_bytes());
        // entry header: code (low byte = format, upper 24 bits = attachment
        // distance; zero because there is no attachment), width, height,
        // misc[4] = 0.
        out.extend_from_slice(&u32::from(Self::ENCODE_FORMAT).to_le_bytes());
        out.extend_from_slice(&(self.width as i16).to_le_bytes());
        out.extend_from_slice(&(self.height as i16).to_le_bytes());
        out.extend_from_slice(&[0u8; 8]);
        // RGBA (in-memory, top-down) -> BGRA (on disk, top-down).
        for px in self.rgba.as_chunks::<4>().0 {
            out.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
        }
        debug_assert_eq!(out.len(), total);
        Ok(out)
    }
}

#[derive(Debug, Clone, Default)]
pub struct FshArchive {
    /// One slot per directory entry; `None` when the entry is not a bitmap we
    /// can decode (text attachment, unknown format, ...). Indices must be kept
    /// stable because track polygons reference them.
    pub images: Vec<Option<FshImage>>,
    pub names: Vec<String>,
}

impl FshArchive {
    pub fn len(&self) -> usize {
        self.images.len()
    }

    pub fn is_empty(&self) -> bool {
        self.images.is_empty()
    }

    pub fn image(&self, index: usize) -> Option<&FshImage> {
        self.images.get(index).and_then(|i| i.as_ref())
    }

    pub fn decoded_count(&self) -> usize {
        self.images.iter().filter(|i| i.is_some()).count()
    }
}

fn u32_at(b: &[u8], off: usize) -> Result<u32, AssetError> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or(AssetError::Truncated)
}

fn i16_at(b: &[u8], off: usize) -> Result<i16, AssetError> {
    b.get(off..off + 2)
        .map(|s| i16::from_le_bytes([s[0], s[1]]))
        .ok_or(AssetError::Truncated)
}

pub fn parse(bytes: &[u8]) -> Result<FshArchive, AssetError> {
    if bytes.len() < 16 || &bytes[0..4] != b"SHPI" {
        return Err(AssetError::BadMagic("SHPI"));
    }
    let count = u32_at(bytes, 8)? as usize;
    if count > 16_384 {
        return Err(AssetError::BadValue("FSH entry count"));
    }
    // Entries are offset-addressed views into one blob: many directory slots
    // can alias the same entry.  Decode each entry only once per offset and
    // keep a cumulative decoded-byte budget so a tiny crafted archive cannot
    // fan out into gigabytes of RGBA allocations.
    const MAX_DECODED_BYTES: usize = 512 * 1024 * 1024;
    let mut images: Vec<Option<FshImage>> = Vec::with_capacity(count);
    let mut names = Vec::with_capacity(count);
    // Cache the first slot index (Some) or a decode failure (None), not a
    // clone of the image: the live output Vec is the only RGBA copy for
    // unique offsets, so the 512 MiB budget bounds actual peak memory.
    let mut cache: HashMap<usize, Option<usize>> = HashMap::with_capacity(count);
    let mut decoded_bytes = 0usize;
    for i in 0..count {
        let dir = 16 + i * 8;
        let name_raw = bytes.get(dir..dir + 4).ok_or(AssetError::Truncated)?;
        let name = String::from_utf8_lossy(name_raw).to_string();
        let offset = u32_at(bytes, dir + 4)? as usize;
        names.push(name.clone());
        if let Some(existing) = cache.get(&offset) {
            match *existing {
                Some(src_slot) => {
                    let Some(mut image) = images[src_slot].as_ref().cloned() else {
                        images.push(None);
                        continue;
                    };
                    image.index = i;
                    image.name = name;
                    decoded_bytes = decoded_bytes
                        .checked_add(image.rgba.len())
                        .ok_or(AssetError::BadValue("FSH decoded size"))?;
                    if decoded_bytes > MAX_DECODED_BYTES {
                        return Err(AssetError::BadValue("FSH decoded size"));
                    }
                    images.push(Some(image));
                }
                None => images.push(None),
            }
            continue;
        }
        match decode_entry(bytes, i, name, offset) {
            Ok(image) => {
                decoded_bytes = decoded_bytes
                    .checked_add(image.rgba.len())
                    .ok_or(AssetError::BadValue("FSH decoded size"))?;
                if decoded_bytes > MAX_DECODED_BYTES {
                    return Err(AssetError::BadValue("FSH decoded size"));
                }
                let slot = images.len();
                images.push(Some(image));
                cache.insert(offset, Some(slot));
            }
            Err(_) => {
                cache.insert(offset, None);
                images.push(None);
            }
        }
    }
    Ok(FshArchive { images, names })
}

fn decode_entry(
    bytes: &[u8],
    index: usize,
    name: String,
    offset: usize,
) -> Result<FshImage, AssetError> {
    let code = u32_at(bytes, offset)?;
    let format = (code & 0xFF) as u8;
    if format & 0x80 != 0 {
        return Err(AssetError::Unsupported("compressed FSH entry"));
    }
    let width = i16_at(bytes, offset + 4)? as i32;
    let height = i16_at(bytes, offset + 6)? as i32;
    if width <= 0 || height <= 0 || width > 4096 || height > 4096 {
        return Err(AssetError::BadValue("FSH dimensions"));
    }
    let (w, h) = (width as usize, height as usize);
    let bpp = match format {
        0x78 => 16,
        0x7B => 8,
        0x7D => 32,
        0x7E => 16,
        0x7F => 24,
        _ => return Err(AssetError::Unsupported("FSH pixel format")),
    };
    let pixel_bytes = w * h * bpp / 8;
    let start = offset + 16;
    let pixels = bytes
        .get(start..start + pixel_bytes)
        .ok_or(AssetError::Truncated)?;

    let mut raw = Vec::with_capacity(pixel_bytes);
    let mut palette: Option<Vec<[u8; 4]>> = None;
    if format == 0x7B {
        let next = (code >> 8) as usize;
        if next == 0 {
            return Err(AssetError::BadValue("indexed FSH without palette"));
        }
        let pal = offset.checked_add(next).ok_or(AssetError::Truncated)?;
        let pal_code = u32_at(bytes, pal)?;
        let pal_format = (pal_code & 0xFF) as u8;
        let pal_count = i16_at(bytes, pal + 4)?.max(0) as usize;
        if pal_count == 0 || pal_count > 256 {
            return Err(AssetError::BadValue("FSH palette size"));
        }
        let pal_bytes = bytes
            .get(pal + 16..pal + 16 + pal_count * 2)
            .ok_or(AssetError::Truncated)?;
        let mut colours = Vec::with_capacity(256);
        for c in pal_bytes.as_chunks::<2>().0 {
            let v = u16::from_le_bytes([c[0], c[1]]);
            colours.push(match pal_format {
                0x2D | 0x23 => {
                    let a = if v & 0x8000 != 0 { 255 } else { 0 };
                    [
                        expand5((v >> 10) & 0x1F),
                        expand5((v >> 5) & 0x1F),
                        expand5(v & 0x1F),
                        a,
                    ]
                }
                0x29 => [
                    expand5((v >> 11) & 0x1F),
                    expand6((v >> 5) & 0x3F),
                    expand5(v & 0x1F),
                    255,
                ],
                _ => return Err(AssetError::Unsupported("FSH palette format")),
            });
        }
        palette = Some(colours);
        raw = pixels.to_vec();
    }

    let mut rgba = Vec::with_capacity(w * h * 4);
    match format {
        0x78 => {
            for px in pixels.as_chunks::<2>().0 {
                let v = u16::from_le_bytes([px[0], px[1]]);
                rgba.extend_from_slice(&[
                    expand5((v >> 11) & 0x1F),
                    expand6((v >> 5) & 0x3F),
                    expand5(v & 0x1F),
                    255,
                ]);
            }
        }
        0x7E => {
            for px in pixels.as_chunks::<2>().0 {
                let v = u16::from_le_bytes([px[0], px[1]]);
                let a = if v & 0x8000 != 0 { 255 } else { 0 };
                rgba.extend_from_slice(&[
                    expand5((v >> 10) & 0x1F),
                    expand5((v >> 5) & 0x1F),
                    expand5(v & 0x1F),
                    a,
                ]);
            }
        }
        0x7D => {
            for px in pixels.as_chunks::<4>().0 {
                // on-disk B,G,R,A
                rgba.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
            }
        }
        0x7F => {
            for px in pixels.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
            }
        }
        0x7B => {
            let pal = palette.as_ref().unwrap();
            for &idx in &raw {
                let c = pal.get(idx as usize).copied().unwrap_or([255, 0, 255, 255]);
                rgba.extend_from_slice(&c);
            }
        }
        _ => unreachable!(),
    }

    Ok(FshImage {
        index,
        name,
        width: w as u32,
        height: h as u32,
        format,
        rgba,
    })
}

#[inline]
fn expand5(v: u16) -> u8 {
    // Round 704: the GPU expands a 5-bit UNORM channel by bit replication
    // ((v << 3) | (v >> 2)).  The same-run RDC texture images (FLG1 image
    // 1036; plate atlas image 7259 mip0) match replication texel-exact.  The
    // stage-1 "journal GPU shadow" PNGs are round-decoded snapshots
    // (round(v*255/31), R327); they differ for v = 3, 7, 24, 28 and are not
    // the value the retail GPU sampled.
    let v = (v as u32) & 0x1F;
    ((v << 3) | (v >> 2)) as u8
}

#[inline]
fn expand6(v: u16) -> u8 {
    let v = v as u8 & 0x3F;
    (v << 2) | (v >> 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_fsh() {
        assert!(parse(b"not a fsh file").is_err());
    }

    #[test]
    fn gpu_unorm5_expansion_is_bit_replication() {
        for q in 0..32u16 {
            assert_eq!(expand5(q) as u16, (q << 3) | (q >> 2));
        }
        // the four values where the round-decoded journal snapshots differ
        assert_eq!(expand5(3), 24);
        assert_eq!(expand5(7), 57);
        assert_eq!(expand5(24), 198);
        assert_eq!(expand5(28), 231);
    }

    /// Deterministic RGBA8 test pattern covering every byte value, all alpha
    /// classes (0 / 1..254 / 255), and non-zero RGB under alpha 0.
    fn sample_image(width: u32, height: u32, name: &str) -> FshImage {
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                rgba.push((i.wrapping_mul(37) as u8) ^ (x as u8));
                rgba.push((i.wrapping_mul(91) as u8).wrapping_add(y as u8));
                rgba.push((i.wrapping_mul(151) as u8) ^ (height as u8));
                rgba.push(match i % 7 {
                    0 => 0,
                    1 => 255,
                    2 => 63,
                    3 => 128,
                    4 => 1,
                    5 => 254,
                    _ => i as u8,
                });
            }
        }
        FshImage {
            index: 0,
            name: name.to_string(),
            width,
            height,
            format: FshImage::ENCODE_FORMAT,
            rgba,
        }
    }

    #[test]
    fn encode_roundtrips_argb8888_exactly() {
        for (w, h, name) in [
            (1, 1, "T000"),
            (3, 5, "T3ED"),
            (64, 64, "T45F"),
            (256, 256, "T0D4"),
        ] {
            let image = sample_image(w, h, name);
            let bytes = image.encode().unwrap();
            assert_eq!(bytes.len(), 40 + (w * h * 4) as usize);
            let archive = parse(&bytes).unwrap();
            assert_eq!(archive.len(), 1);
            assert_eq!(archive.names, vec![name.to_string()]);
            let decoded = archive.image(0).unwrap();
            assert_eq!(decoded, &image, "round-trip mismatch for {name} {w}x{h}");
        }
    }

    #[test]
    fn encode_preserves_every_alpha_byte_and_transparent_rgb() {
        // Row 0: all 256 alpha values with distinct RGB; row 1: alpha 0 with
        // non-black RGB (palette/1-bit/4-bit encoders would destroy these).
        let mut rgba = Vec::with_capacity(256 * 2 * 4);
        for a in 0..=255u8 {
            rgba.extend_from_slice(&[a.wrapping_mul(13), 200 - a / 2, 77, a]);
        }
        for i in 0..=255u8 {
            rgba.extend_from_slice(&[i, i.wrapping_mul(5), 255 - i, 0]);
        }
        let image = FshImage {
            index: 0,
            name: "TALP".to_string(),
            width: 256,
            height: 2,
            format: FshImage::ENCODE_FORMAT,
            rgba,
        };
        let decoded = parse(&image.encode().unwrap())
            .unwrap()
            .image(0)
            .unwrap()
            .clone();
        assert_eq!(decoded, image);
        for a in 0..=255u8 {
            assert_eq!(decoded.rgba[(a as usize) * 4 + 3], a);
        }
    }

    #[test]
    fn encode_layout_is_single_entry_shpi_with_bgra_texels() {
        let image = FshImage {
            index: 0,
            name: "T3ED".to_string(),
            width: 2,
            height: 1,
            format: FshImage::ENCODE_FORMAT,
            rgba: vec![1, 2, 3, 4, 255, 254, 253, 252],
        };
        let b = image.encode().unwrap();
        assert_eq!(&b[0..4], b"SHPI");
        assert_eq!(
            u32::from_le_bytes(b[4..8].try_into().unwrap()),
            b.len() as u32
        );
        assert_eq!(u32::from_le_bytes(b[8..12].try_into().unwrap()), 1);
        assert_eq!(&b[12..16], b"GIMX");
        assert_eq!(&b[16..20], b"T3ED");
        assert_eq!(u32::from_le_bytes(b[20..24].try_into().unwrap()), 24);
        // entry header: code = format 0x7D, no attachment offset
        assert_eq!(u32::from_le_bytes(b[24..28].try_into().unwrap()), 0x7D);
        assert_eq!(i16::from_le_bytes(b[28..30].try_into().unwrap()), 2);
        assert_eq!(i16::from_le_bytes(b[30..32].try_into().unwrap()), 1);
        assert_eq!(&b[32..40], &[0u8; 8]);
        // R,G,B,A -> B,G,R,A, alpha last and untouched
        assert_eq!(&b[40..48], &[3, 2, 1, 4, 253, 254, 255, 252]);
        assert_eq!(b.len(), 48);
    }

    #[test]
    fn encode_rejects_inputs_the_directory_cannot_round_trip() {
        let mut image = sample_image(2, 2, "T001");
        image.rgba.pop();
        assert!(image.encode().is_err());

        let mut image = sample_image(2, 2, "T001");
        image.width = 0;
        image.rgba.clear();
        assert!(image.encode().is_err());

        let mut image = sample_image(2, 2, "T001");
        image.width = 4097;
        assert!(image.encode().is_err());

        let mut image = sample_image(2, 2, "T001");
        image.name = "TOOLONG".to_string();
        assert!(image.encode().is_err());

        let mut image = sample_image(2, 2, "T001");
        image.name = "T01".to_string();
        assert!(image.encode().is_err());
    }

    #[test]
    fn encode_of_retail_format_image_keeps_pixels_but_uses_lossless_format() {
        // A decoded RGB565 image has format 0x78; the writer always emits the
        // lossless 0x7D carriers, so pixels survive byte-exact while `format`
        // reads back as 0x7D.
        let src = FshImage {
            index: 0,
            name: "OLD1".to_string(),
            width: 2,
            height: 1,
            format: 0x78,
            rgba: vec![0, 0, 255, 255, 255, 0, 0, 255],
        };
        let decoded = parse(&src.encode().unwrap())
            .unwrap()
            .image(0)
            .unwrap()
            .clone();
        assert_eq!(decoded.rgba, src.rgba);
        assert_eq!(decoded.format, FshImage::ENCODE_FORMAT);
        assert_eq!(decoded.width, 2);
        assert_eq!(decoded.height, 1);
        assert_eq!(decoded.name, "OLD1");
    }
}
