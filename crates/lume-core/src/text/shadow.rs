//! Blurred copies of a text or a glyph for the text shadow (`--text-shadow`).
//!
//! The shadow is a real blur of the glyph's coverage, made once per glyph on the CPU and kept in
//! the atlas like the glyph itself: three separable box passes approximate a Gaussian in O(n) per
//! pixel whatever the radius. A blur has no detail finer than its spread, so both layers are kept
//! smaller and stretched back with linear filtering when drawn: the contact at half of the
//! resolution on each side, the wide halo at an eighth (the margin of 3 sigma would otherwise be
//! bigger than the letter itself).

/// A glyph's blurred shadow: its bitmap and where it sits around the glyph.
pub(super) struct Blurred {
    pub bitmap: Vec<u8>,
    /// Size of `bitmap`, in atlas texels (`factor` device px each).
    pub width: u32,
    pub height: u32,
    /// Device px the bitmap's left edge moves left of the glyph's own.
    pub grow_left: i32,
    /// Device px the bitmap's bottom edge moves below the glyph's own.
    pub grow_bottom: i32,
}

/// Blurs a coverage bitmap (`width` by `height`, rows top to bottom) with a Gaussian of `sigma`
/// device px after widening it by `spread` device px (CSS `spread`), stored at `1 / factor` of the
/// resolution on each side. The bitmap grows by a margin of at least the spread and 4 sigma on
/// every side, so the blur fades out to nothing inside it (at 3 sigma a faint edge still showed
/// over a white wallpaper).
pub(super) fn blur(
    bitmap: &[u8],
    width: u32,
    height: u32,
    sigma: f32,
    spread: u32,
    factor: u32,
) -> Blurred {
    let factor = factor.max(1) as usize;
    let (w, h) = (width as usize, height as usize);
    let spread = spread as usize;
    let margin = ((4.0 * sigma).ceil() as usize + 1 + spread).next_multiple_of(factor);
    let dilated;
    let (bitmap, w, h, margin_in) = if spread > 0 {
        dilated = dilate(bitmap, w, h, spread);
        (
            dilated.as_slice(),
            w + 2 * spread,
            h + 2 * spread,
            margin - spread,
        )
    } else {
        (bitmap, w, h, margin)
    };
    // `w` and `h` now include the spread: what is left of the margin goes around them.
    let margin_total = margin;
    let margin = margin_in;
    let full_w = (w + 2 * margin).next_multiple_of(factor);
    let full_h = (h + 2 * margin).next_multiple_of(factor);
    // The rounding up goes to the right and to the bottom, so the left and top margins stay.
    let extra_bottom = full_h - (h + 2 * margin);

    let (out_w, out_h) = (full_w / factor, full_h / factor);
    let mut canvas = vec![0.0f32; out_w * out_h];
    // Box downsample: each texel is the mean of its `factor` x `factor` device pixels.
    let share = 1.0 / (factor * factor) as f32;
    for y in 0..h {
        let row = (y + margin) / factor;
        for x in 0..w {
            let value = f32::from(bitmap[y * w + x]);
            if value > 0.0 {
                canvas[row * out_w + (x + margin) / factor] += value * share;
            }
        }
    }

    let reduced_sigma = sigma / factor as f32;
    let mut scratch = vec![0.0f32; out_w.max(out_h)];
    let mut line = vec![0.0f32; out_w.max(out_h)];
    for radius in box_radii(reduced_sigma) {
        if radius == 0 {
            continue;
        }
        for y in 0..out_h {
            line[..out_w].copy_from_slice(&canvas[y * out_w..(y + 1) * out_w]);
            box_pass(&line[..out_w], &mut scratch[..out_w], radius);
            canvas[y * out_w..(y + 1) * out_w].copy_from_slice(&scratch[..out_w]);
        }
    }
    for radius in box_radii(reduced_sigma) {
        if radius == 0 {
            continue;
        }
        for x in 0..out_w {
            for y in 0..out_h {
                line[y] = canvas[y * out_w + x];
            }
            box_pass(&line[..out_h], &mut scratch[..out_h], radius);
            for y in 0..out_h {
                canvas[y * out_w + x] = scratch[y];
            }
        }
    }

    Blurred {
        bitmap: canvas
            .iter()
            .map(|v| v.round().clamp(0.0, 255.0) as u8)
            .collect(),
        width: out_w as u32,
        height: out_h as u32,
        grow_left: margin_total as i32,
        grow_bottom: (margin_total + extra_bottom) as i32,
    }
}

/// Widens a coverage bitmap by `r` px on every side: each pixel takes the highest coverage within
/// `r` px across and down (a separable max filter), and the bitmap grows by `r` on every side.
fn dilate(bitmap: &[u8], w: usize, h: usize, r: usize) -> Vec<u8> {
    let (ow, oh) = (w + 2 * r, h + 2 * r);
    // Output pixel `o` is centered on source pixel `o - r`: it covers sources `o - 2r ..= o`.
    let span = |o: usize, len: usize| o.saturating_sub(2 * r)..=o.min(len - 1);
    let mut across = vec![0u8; ow * h];
    for y in 0..h {
        for x in 0..ow {
            across[y * ow + x] = span(x, w).map(|sx| bitmap[y * w + sx]).max().unwrap_or(0);
        }
    }
    let mut out = vec![0u8; ow * oh];
    for y in 0..oh {
        for x in 0..ow {
            out[y * ow + x] = span(y, h).map(|sy| across[sy * ow + x]).max().unwrap_or(0);
        }
    }
    out
}

/// Radii of the three box passes whose sum approximates a Gaussian of `sigma` (the box widths
/// `2r + 1` are the two odd widths around the ideal one, mixed to match the variance).
fn box_radii(sigma: f32) -> [usize; 3] {
    const PASSES: f32 = 3.0;
    let variance = 12.0 * sigma * sigma;
    let ideal = (variance / PASSES + 1.0).sqrt();
    let mut lower = ideal.floor() as i32;
    if lower % 2 == 0 {
        lower -= 1;
    }
    let lower = lower.max(1);
    let upper = lower + 2;
    let (l, p) = (lower as f32, PASSES);
    let lower_count = ((variance - p * l * l - 4.0 * p * l - 3.0 * p) / (-4.0 * l - 4.0))
        .round()
        .clamp(0.0, p) as usize;
    std::array::from_fn(|i| {
        let width = if i < lower_count { lower } else { upper };
        (width as usize - 1) / 2
    })
}

/// One box pass of radius `radius` along a line, zero outside it (a running sum).
fn box_pass(input: &[f32], output: &mut [f32], radius: usize) {
    let n = input.len() as isize;
    let r = radius as isize;
    let scale = 1.0 / (2 * radius + 1) as f32;
    let at = |i: isize| {
        if i < 0 || i >= n {
            0.0
        } else {
            input[i as usize]
        }
    };
    let mut sum: f32 = (-r..=r).map(at).sum();
    for i in 0..n {
        output[i as usize] = sum * scale;
        sum += at(i + r + 1) - at(i - r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A filled disk of `radius` px, antialiased by 4x4 supersampling.
    fn disk(size: u32, radius: f32) -> Vec<u8> {
        let center = size as f32 / 2.0;
        let mut out = Vec::with_capacity((size * size) as usize);
        for y in 0..size {
            for x in 0..size {
                let mut hits = 0;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let px = x as f32 + (sx as f32 + 0.5) / 4.0 - center;
                        let py = y as f32 + (sy as f32 + 0.5) / 4.0 - center;
                        if px * px + py * py <= radius * radius {
                            hits += 1;
                        }
                    }
                }
                out.push((hits * 255 / 16) as u8);
            }
        }
        out
    }

    fn sum(bitmap: &[u8]) -> f64 {
        bitmap.iter().map(|&v| f64::from(v)).sum()
    }

    #[test]
    fn the_blur_keeps_the_total_alpha() {
        let source = disk(40, 16.0);
        for (sigma, factor) in [
            (2.25, 1),
            (2.25, 2),
            (12.0, 4),
            (12.0, 8),
            (8.0, 8),
            (1.5, 2),
        ] {
            let blurred = blur(&source, 40, 40, sigma, 0, factor);
            let total = sum(&blurred.bitmap) * f64::from(factor * factor);
            let expected = sum(&source);
            let error = (total - expected).abs() / expected;
            assert!(
                error < 0.01,
                "sigma {sigma} factor {factor}: {total} vs {expected} ({:.2}%)",
                error * 100.0
            );
        }
    }

    #[test]
    fn the_blur_falls_off_smoothly_without_steps() {
        let source = disk(40, 12.0);
        for (sigma, factor) in [(2.25, 1), (2.25, 2), (12.0, 4), (12.0, 8)] {
            let b = blur(&source, 40, 40, sigma, 0, factor);
            let (w, h) = (b.width as usize, b.height as usize);
            // From the disk's center to the right edge along its middle row: never rising again
            // (a step or a repeated contour would rise), and no jump bigger than the blur allows.
            let c = (b.grow_left as usize + 20) / factor as usize;
            assert!(c < w && c < h);
            let row: Vec<u8> = (c..w).map(|x| b.bitmap[c * w + x]).collect();
            for pair in row.windows(2) {
                assert!(
                    pair[1] <= pair[0].saturating_add(1),
                    "sigma {sigma}: rises along the radius: {row:?}"
                );
            }
            let biggest_drop = row
                .windows(2)
                .map(|p| i32::from(p[0]) - i32::from(p[1]))
                .max()
                .unwrap();
            let allowed = (255.0 * factor as f32 / (sigma * 2.0)).ceil() as i32;
            assert!(
                biggest_drop <= allowed,
                "sigma {sigma}: a drop of {biggest_drop} is a hard edge: {row:?}"
            );
        }
    }

    #[test]
    fn the_margin_holds_the_tail_of_the_blur() {
        let source = vec![255u8; 30 * 50];
        for (sigma, factor) in [(2.25, 1), (2.25, 2), (12.0, 8), (3.0, 1)] {
            let b = blur(&source, 30, 50, sigma, 0, factor);
            let (w, h) = (b.width as usize, b.height as usize);
            assert!(b.grow_left as f32 >= 4.0 * sigma);
            assert!(b.grow_bottom as f32 >= 3.0 * sigma);
            let edge = (0..w)
                .flat_map(|x| [b.bitmap[x], b.bitmap[(h - 1) * w + x]])
                .chain((0..h).flat_map(|y| [b.bitmap[y * w], b.bitmap[y * w + w - 1]]))
                .max()
                .unwrap();
            assert!(edge <= 2, "sigma {sigma}: the edge still has {edge}");
        }
    }

    #[test]
    fn the_spread_widens_the_shape_before_the_blur() {
        let source = disk(20, 6.0);
        let plain = blur(&source, 20, 20, 2.0, 0, 1);
        let spread = blur(&source, 20, 20, 2.0, 2, 1);
        assert_eq!(spread.grow_left, plain.grow_left + 2);
        // A disk 2 px wider: more alpha, and still centered where the plain one is.
        assert!(sum(&spread.bitmap) > sum(&plain.bitmap) * 1.4);
        let center = |b: &Blurred| {
            let w = b.width as usize;
            let (mut sx, mut total) = (0.0, 0.0);
            for (i, &v) in b.bitmap.iter().enumerate() {
                sx += (i % w) as f64 * f64::from(v);
                total += f64::from(v);
            }
            sx / total - f64::from(b.grow_left)
        };
        assert!((center(&spread) - center(&plain)).abs() < 0.3);
    }

    #[test]
    fn the_halo_is_stored_at_a_quarter_of_the_resolution() {
        let source = vec![255u8; 40 * 60];
        let full = blur(&source, 40, 60, 12.0, 0, 1);
        let quarter = blur(&source, 40, 60, 12.0, 0, 4);
        assert!(quarter.width * quarter.height * 12 < full.width * full.height);
    }
}
