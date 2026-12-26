//! PNG decoding (normalised to RGBA8) and the exact pixel comparison that is
//! the acceptance criterion of this tool: **every RGBA byte of every pixel
//! must be equal** (`changed_pixels == 0`).  MAE / histograms are report-only
//! diagnostics, never a pass threshold.

use std::io::Cursor;
use std::path::Path;

use anyhow::{bail, Context, Result};
use png::{BitDepth, ColorType, Decoder, Transformations};
use serde::Serialize;

use crate::sha256::sha256_hex;

#[derive(Debug, Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    /// Tightly packed RGBA8, `width * height * 4` bytes.
    pub rgba: Vec<u8>,
}

impl DecodedImage {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self> {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|n| n.checked_mul(4))
            .ok_or_else(|| anyhow::anyhow!("RGBA image size overflow for {width}x{height}"))?;
        if rgba.len() != expected {
            bail!(
                "RGBA buffer is {} bytes, expected {expected} for {width}x{height}",
                rgba.len()
            );
        }
        Ok(Self {
            width,
            height,
            rgba,
        })
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let o = (y as usize * self.width as usize + x as usize) * 4;
        [
            self.rgba[o],
            self.rgba[o + 1],
            self.rgba[o + 2],
            self.rgba[o + 3],
        ]
    }

    pub fn pixels_sha256(&self) -> String {
        sha256_hex(&self.rgba)
    }
}

pub fn decode_png(path: &Path) -> Result<DecodedImage> {
    let bytes = std::fs::read(path).with_context(|| format!("read PNG {}", path.display()))?;
    decode_png_bytes(&bytes).with_context(|| format!("decode PNG {}", path.display()))
}

pub fn decode_png_bytes(bytes: &[u8]) -> Result<DecodedImage> {
    let mut decoder = Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::EXPAND);
    let mut reader = decoder.read_info().context("read PNG header")?;
    let (width, height) = reader.info().size();
    if width == 0 || height == 0 {
        bail!("PNG has zero size");
    }
    let buf_size = reader
        .output_buffer_size()
        .context("PNG output buffer size overflow")?;
    let mut buf = vec![0u8; buf_size];
    let info = reader.next_frame(&mut buf).context("decode PNG frame")?;
    if info.bit_depth != BitDepth::Eight {
        bail!(
            "PNG bit depth {:?} unsupported (need 8-bit)",
            info.bit_depth
        );
    }
    let frame = &buf[..info.buffer_size()];
    let n = width as usize * height as usize;
    let rgba = match info.color_type {
        ColorType::Rgba => {
            if frame.len() != n * 4 {
                bail!("RGBA frame length {} != {}", frame.len(), n * 4);
            }
            frame.to_vec()
        }
        ColorType::Rgb => {
            if frame.len() != n * 3 {
                bail!("RGB frame length {} != {}", frame.len(), n * 3);
            }
            let mut out = Vec::with_capacity(n * 4);
            for px in frame.chunks(3) {
                out.extend_from_slice(px);
                out.push(255);
            }
            out
        }
        ColorType::Grayscale => {
            if frame.len() != n {
                bail!("grayscale frame length {} != {}", frame.len(), n);
            }
            let mut out = Vec::with_capacity(n * 4);
            for &g in frame {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        ColorType::GrayscaleAlpha => {
            if frame.len() != n * 2 {
                bail!("gray+alpha frame length {} != {}", frame.len(), n * 2);
            }
            let mut out = Vec::with_capacity(n * 4);
            for px in frame.chunks(2) {
                out.extend_from_slice(&[px[0], px[0], px[0], px[1]]);
            }
            out
        }
        other => bail!("unsupported PNG colour type after expansion: {other:?}"),
    };
    DecodedImage::new(width, height, rgba)
}

/// Exact pixel comparison report between an engine PNG and a gold PNG.
#[derive(Debug, Clone, Serialize)]
pub struct PixelDiff {
    pub engine_size: [u32; 2],
    pub gold_size: [u32; 2],
    pub total_pixels: u64,
    /// Acceptance criterion: all RGBA bytes of all pixels are equal.
    pub exact_equal: bool,
    pub changed_pixels: u64,
    pub changed_fraction: f64,
    pub max_channel_diff: u32,
    /// Mean absolute error over RGB channels (0..=255 scale).
    pub mae_rgb: f64,
    /// Mean absolute error over RGBA channels.
    pub mae_rgba: f64,
    /// Pixels whose max RGBA channel delta exceeds the given threshold.
    pub pixels_gt_1: u64,
    pub pixels_gt_4: u64,
    pub pixels_gt_16: u64,
    pub pixels_gt_64: u64,
    /// Channel-sample histogram: index = |a-b|, value = number of RGBA samples.
    pub channel_abs_histogram_rgba: Vec<u64>,
    /// Pixel histogram: index = max RGBA channel delta of that pixel.
    pub pixel_max_diff_histogram: Vec<u64>,
    /// Inclusive bounding box of changed pixels: [x0, y0, x1, y1].
    pub diff_bbox: Option<[u32; 4]>,
    /// Row-major first changed pixel: [x, y].
    pub first_diff: Option<[u32; 2]>,
    pub diff_rows: u64,
    pub diff_cols: u64,
    pub engine_pixels_sha256: String,
    pub gold_pixels_sha256: String,
}

pub fn compare_pixels(engine: &DecodedImage, gold: &DecodedImage) -> Result<PixelDiff> {
    if engine.width != gold.width || engine.height != gold.height {
        bail!(
            "image dimension mismatch: engine {}x{}, gold {}x{}",
            engine.width,
            engine.height,
            gold.width,
            gold.height
        );
    }
    let w = engine.width;
    let h = engine.height;
    let total = w as u64 * h as u64;
    let mut changed_pixels = 0u64;
    let mut max_diff = 0u32;
    let mut sum_rgb = 0u64;
    let mut sum_rgba = 0u64;
    let mut gt = [0u64; 4]; // >1, >4, >16, >64
    let mut chan_hist = vec![0u64; 256];
    let mut pixel_hist = vec![0u64; 256];
    let mut bbox: Option<[u32; 4]> = None;
    let mut first_diff = None;
    // Track rows/columns with O(height + width) flags instead of pushing one
    // u32 per changed pixel and sorting them (66 MB worst case at 4K).
    let mut diff_row_flags = vec![false; h as usize];
    let mut diff_col_flags = vec![false; w as usize];

    let e_stride = w as usize * 4;
    let g_stride = gold.width as usize * 4;
    for y in 0..h {
        for x in 0..w {
            let eo = y as usize * e_stride + x as usize * 4;
            let go = y as usize * g_stride + x as usize * 4;
            let mut pmax = 0u32;
            let mut any = false;
            for c in 0..4 {
                let a = engine.rgba[eo + c] as u32;
                let b = gold.rgba[go + c] as u32;
                let d = a.abs_diff(b);
                chan_hist[d as usize] += 1;
                sum_rgba += d as u64;
                if c < 3 {
                    sum_rgb += d as u64;
                }
                if d > 0 {
                    any = true;
                }
                pmax = pmax.max(d);
            }
            pixel_hist[pmax as usize] += 1;
            if any {
                changed_pixels += 1;
                max_diff = max_diff.max(pmax);
                if pmax > 1 {
                    gt[0] += 1;
                }
                if pmax > 4 {
                    gt[1] += 1;
                }
                if pmax > 16 {
                    gt[2] += 1;
                }
                if pmax > 64 {
                    gt[3] += 1;
                }
                if first_diff.is_none() {
                    first_diff = Some([x, y]);
                }
                bbox = Some(match bbox {
                    None => [x, y, x, y],
                    Some([x0, y0, x1, y1]) => [x0.min(x), y0.min(y), x1.max(x), y1.max(y)],
                });
                diff_row_flags[y as usize] = true;
                diff_col_flags[x as usize] = true;
            }
        }
    }
    let diff_rows = diff_row_flags.iter().filter(|&&b| b).count() as u64;
    let diff_cols = diff_col_flags.iter().filter(|&&b| b).count() as u64;

    let channel_samples = total * 4;
    Ok(PixelDiff {
        engine_size: [engine.width, engine.height],
        gold_size: [gold.width, gold.height],
        total_pixels: total,
        exact_equal: changed_pixels == 0,
        changed_pixels,
        changed_fraction: changed_pixels as f64 / total.max(1) as f64,
        max_channel_diff: max_diff,
        mae_rgb: sum_rgb as f64 / (total.max(1) * 3) as f64,
        mae_rgba: sum_rgba as f64 / channel_samples.max(1) as f64,
        pixels_gt_1: gt[0],
        pixels_gt_4: gt[1],
        pixels_gt_16: gt[2],
        pixels_gt_64: gt[3],
        channel_abs_histogram_rgba: chan_hist,
        pixel_max_diff_histogram: pixel_hist,
        diff_bbox: bbox,
        first_diff,
        diff_rows,
        diff_cols,
        engine_pixels_sha256: engine.pixels_sha256(),
        gold_pixels_sha256: gold.pixels_sha256(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(w: u32, h: u32, px: &[[u8; 4]]) -> DecodedImage {
        DecodedImage::new(w, h, px.iter().flatten().copied().collect()).unwrap()
    }

    #[test]
    fn identical_images_are_exact() {
        let a = img(2, 2, &[[1, 2, 3, 4]; 4]);
        let b = a.clone();
        let d = compare_pixels(&a, &b).unwrap();
        assert!(d.exact_equal);
        assert_eq!(d.changed_pixels, 0);
        assert_eq!(d.max_channel_diff, 0);
        assert_eq!(d.diff_bbox, None);
        assert_eq!(d.mae_rgb, 0.0);
        assert_eq!(d.diff_rows, 0);
        assert_eq!(d.diff_cols, 0);
        assert_eq!(d.pixel_max_diff_histogram[0], 4);
    }

    #[test]
    fn one_pixel_difference_is_counted_exactly() {
        let a = img(2, 2, &[[10, 10, 10, 255]; 4]);
        let mut b = a.clone();
        // (1,0), red channel +5
        b.rgba[4] = 15;
        let d = compare_pixels(&a, &b).unwrap();
        assert!(!d.exact_equal);
        assert_eq!(d.changed_pixels, 1);
        assert_eq!(d.max_channel_diff, 5);
        assert_eq!(d.diff_bbox, Some([1, 0, 1, 0]));
        assert_eq!(d.first_diff, Some([1, 0]));
        assert_eq!(d.diff_rows, 1);
        assert_eq!(d.diff_cols, 1);
        assert_eq!(d.pixels_gt_1, 1);
        assert_eq!(d.pixels_gt_4, 1);
        assert_eq!(d.pixels_gt_16, 0);
        assert_eq!(d.mae_rgb, 5.0 / 12.0);
        assert_eq!(d.mae_rgba, 5.0 / 16.0);
        assert_eq!(d.pixel_max_diff_histogram[5], 1);
        assert_eq!(d.channel_abs_histogram_rgba[5], 1);
        assert_eq!(d.channel_abs_histogram_rgba[0], 15);
    }

    #[test]
    fn alpha_only_difference_counts_but_not_in_rgb_mae() {
        let a = img(1, 1, &[[1, 2, 3, 4]]);
        let b = img(1, 1, &[[1, 2, 3, 5]]);
        let d = compare_pixels(&a, &b).unwrap();
        assert_eq!(d.changed_pixels, 1);
        assert_eq!(d.mae_rgb, 0.0);
        assert_eq!(d.mae_rgba, 0.25);
        assert_eq!(d.max_channel_diff, 1);
    }

    #[test]
    fn dimension_mismatch_is_an_error() {
        let a = img(1, 1, &[[0; 4]]);
        let b = img(2, 1, &[[0; 4]; 2]);
        assert!(compare_pixels(&a, &b).is_err());
    }

    fn encode_png(w: u32, h: u32, color: ColorType, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, w, h);
            enc.set_color(color);
            enc.set_depth(BitDepth::Eight);
            let mut writer = enc.write_header().unwrap();
            writer.write_image_data(data).unwrap();
        }
        out
    }

    #[test]
    fn png_decode_normalises_rgb_to_rgba() {
        let bytes = encode_png(1, 1, ColorType::Rgb, &[10, 20, 30]);
        let im = decode_png_bytes(&bytes).unwrap();
        assert_eq!((im.width, im.height), (1, 1));
        assert_eq!(im.rgba, vec![10, 20, 30, 255]);
    }

    #[test]
    fn png_decode_keeps_rgba_bytes() {
        let bytes = encode_png(2, 1, ColorType::Rgba, &[1, 2, 3, 4, 5, 6, 7, 8]);
        let im = decode_png_bytes(&bytes).unwrap();
        assert_eq!(im.rgba, vec![1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(im.pixel(1, 0), [5, 6, 7, 8]);
    }
}
