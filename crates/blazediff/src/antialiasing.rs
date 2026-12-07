//! Anti-aliasing detection based on "Anti-aliased Pixel and Intensity Slope Detector"
//! by V. Vysniauskas (2009). Examines 3x3 neighborhood to find gradient patterns.

use crate::types::{Image, Px};
use crate::yiq::{brightness_delta, unpack_pixel, YIQ_Y};

/// Check if pixel has more than 2 identical neighbors (not anti-aliased edge)
#[inline]
fn has_many_siblings(image_u32: &[u32], x: u32, y: u32, width: u32, height: u32) -> bool {
    // Boundary pixels get +1 implicit match
    let on_boundary = x == 0 || x == width - 1 || y == 0 || y == height - 1;

    // Interior pixels can use fast SIMD path.
    //
    // The vector paths read a full 4-lane word starting at `row_below - 1`
    // even though only 3 lanes are used, so the bottom-right interior pixel
    // would load index `width * height`, one past the buffer. Require the
    // whole load to be in bounds; the handful of pixels that fails this take
    // the scalar path, which counts identically.
    let pos = (y as usize) * (width as usize) + x as usize;
    if !on_boundary && pos + width as usize + 2 < image_u32.len() {
        return has_many_siblings_simd(image_u32, x, y, width);
    }

    // Boundary fallback - scalar with bounds checking. Only genuine boundary
    // pixels get the implicit +1; an interior pixel that merely failed the
    // load-width check must count from zero.
    has_many_siblings_scalar(image_u32, x, y, width, height, u32::from(on_boundary))
}

/// SIMD-accelerated sibling check for interior pixels (no bounds checking needed)
#[inline]
fn has_many_siblings_simd(image_u32: &[u32], x: u32, y: u32, width: u32) -> bool {
    #[cfg(target_arch = "aarch64")]
    {
        has_many_siblings_neon(image_u32, x, y, width)
    }

    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("sse4.1") {
            unsafe { has_many_siblings_sse(image_u32, x, y, width) }
        } else {
            has_many_siblings_scalar(image_u32, x, y, width, u32::MAX, 0)
        }
    }

    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        has_many_siblings_scalar(image_u32, x, y, width, u32::MAX, 0)
    }
}

#[cfg(target_arch = "aarch64")]
#[inline]
fn has_many_siblings_neon(image_u32: &[u32], x: u32, y: u32, width: u32) -> bool {
    use std::arch::aarch64::*;

    let pos = y as usize * width as usize + x as usize;
    let val = image_u32[pos];

    unsafe {
        let center = vdupq_n_u32(val);

        // Load 3 pixels from row above: [x-1, x, x+1] at y-1
        let row_above = pos - width as usize;
        let above = vld1q_u32(image_u32.as_ptr().add(row_above - 1));
        // above contains [y-1,x-1], [y-1,x], [y-1,x+1], [y-1,x+2] - we need first 3

        // Load 3 pixels from current row: [x-1, x, x+1] at y (middle one is center, skip it)
        let left = image_u32[pos - 1];
        let right = image_u32[pos + 1];

        // Load 3 pixels from row below: [x-1, x, x+1] at y+1
        let row_below = pos + width as usize;
        let below = vld1q_u32(image_u32.as_ptr().add(row_below - 1));

        // Compare above row (first 3 elements)
        let cmp_above = vceqq_u32(above, center);
        // Count matches in above row (lanes 0,1,2)
        let above_bits = [
            vgetq_lane_u32(cmp_above, 0),
            vgetq_lane_u32(cmp_above, 1),
            vgetq_lane_u32(cmp_above, 2),
        ];
        let mut count =
            (above_bits[0] != 0) as u32 + (above_bits[1] != 0) as u32 + (above_bits[2] != 0) as u32;

        // Check left and right
        if left == val {
            count += 1;
        }
        if right == val {
            count += 1;
        }

        // Compare below row (first 3 elements)
        let cmp_below = vceqq_u32(below, center);
        let below_bits = [
            vgetq_lane_u32(cmp_below, 0),
            vgetq_lane_u32(cmp_below, 1),
            vgetq_lane_u32(cmp_below, 2),
        ];
        count +=
            (below_bits[0] != 0) as u32 + (below_bits[1] != 0) as u32 + (below_bits[2] != 0) as u32;

        count > 2
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.1")]
#[inline]
unsafe fn has_many_siblings_sse(image_u32: &[u32], x: u32, y: u32, width: u32) -> bool {
    use std::arch::x86_64::*;

    let pos = y as usize * width as usize + x as usize;
    let val = image_u32[pos];
    let center = _mm_set1_epi32(val as i32);

    // Load 4 pixels from row above starting at x-1
    let row_above = pos - width as usize;
    let above = _mm_loadu_si128(image_u32.as_ptr().add(row_above - 1) as *const __m128i);

    // Load left and right from current row
    let left = image_u32[pos - 1];
    let right = image_u32[pos + 1];

    // Load 4 pixels from row below starting at x-1
    let row_below = pos + width as usize;
    let below = _mm_loadu_si128(image_u32.as_ptr().add(row_below - 1) as *const __m128i);

    // Compare and count
    let cmp_above = _mm_cmpeq_epi32(above, center);
    let cmp_below = _mm_cmpeq_epi32(below, center);

    // Extract comparison results as mask
    let mask_above = _mm_movemask_ps(_mm_castsi128_ps(cmp_above)) & 0b0111; // first 3 bits
    let mask_below = _mm_movemask_ps(_mm_castsi128_ps(cmp_below)) & 0b0111;

    let mut count = mask_above.count_ones() + mask_below.count_ones();
    if left == val {
        count += 1;
    }
    if right == val {
        count += 1;
    }

    count > 2
}

/// Scalar fallback with bounds checking
#[inline]
fn has_many_siblings_scalar(
    image_u32: &[u32],
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    initial_count: u32,
) -> bool {
    let pos = y as usize * width as usize + x as usize;
    let val = image_u32[pos];
    let mut count = initial_count;

    let x0 = x.saturating_sub(1);
    let y0 = y.saturating_sub(1);
    let x1 = (x + 1).min(width - 1);
    let y1 = (y + 1).min(height - 1);

    for ny in y0..=y1 {
        for nx in x0..=x1 {
            if nx == x && ny == y {
                continue;
            }
            let idx = (ny * width + nx) as usize;
            if image_u32[idx] == val {
                count += 1;
                if count > 2 {
                    return true;
                }
            }
        }
    }

    count > 2
}

pub fn is_antialiased(image1: &Image, image2: &Image, x: u32, y: u32) -> bool {
    antialiased::<false>(Px::of(image1), Px::of(image2), x, y)
}

#[inline]
pub(crate) fn is_antialiased_px(image1: Px, image2: Px, x: u32, y: u32) -> bool {
    antialiased::<false>(image1, image2, x, y)
}

/// pixelmatch 8's detector, used with the OKLab metric: semi-transparent
/// pixels are composited over white with an alpha tie-break, and neighbours
/// are visited x-outer like the JS reference.
pub fn is_antialiased_over_white(image1: &Image, image2: &Image, x: u32, y: u32) -> bool {
    antialiased::<true>(Px::of(image1), Px::of(image2), x, y)
}

#[inline]
pub(crate) fn is_antialiased_over_white_px(image1: Px, image2: Px, x: u32, y: u32) -> bool {
    antialiased::<true>(image1, image2, x, y)
}

/// Luma delta with both pixels composited over white. When the composite luma
/// cancels out but alpha differs, half the alpha delta gives the ramp direction.
#[inline]
fn brightness_delta_over_white(center: u32, neighbor: u32) -> f64 {
    let (r1, g1, b1, a1) = unpack_pixel(center);
    let (r2, g2, b2, a2) = unpack_pixel(neighbor);
    let (r1, g1, b1, a1) = (r1 as f64, g1 as f64, b1 as f64, a1 as f64);
    let (r2, g2, b2, a2) = (r2 as f64, g2 as f64, b2 as f64, a2 as f64);
    let da = a1 - a2;
    let (dr, dg, db) = if a1 < 255.0 || a2 < 255.0 {
        (
            (r1 * a1 - r2 * a2 - 255.0 * da) / 255.0,
            (g1 * a1 - g2 * a2 - 255.0 * da) / 255.0,
            (b1 * a1 - b2 * a2 - 255.0 * da) / 255.0,
        )
    } else {
        (r1 - r2, g1 - g2, b1 - b2)
    };
    let delta = dr * YIQ_Y[0] + dg * YIQ_Y[1] + db * YIQ_Y[2];
    if delta == 0.0 && da != 0.0 {
        da / 2.0
    } else {
        delta
    }
}

#[inline]
fn antialiased<const OVER_WHITE: bool>(image1: Px, image2: Px, x: u32, y: u32) -> bool {
    let a32 = image1.data;
    let b32 = image2.data;

    let width = image1.width;
    let height = image1.height;

    // Neighborhood bounds
    let x0 = x.saturating_sub(1);
    let y0 = y.saturating_sub(1);
    let x1 = (x + 1).min(width - 1);
    let y1 = (y + 1).min(height - 1);

    let pos = y as usize * width as usize + x as usize;
    let center_pixel = a32[pos];

    // Start with 1 if on boundary
    let mut zeroes = if x == x0 || x == x1 || y == y0 || y == y1 {
        1
    } else {
        0
    };

    let mut min_delta = 0.0f64;
    let mut max_delta = 0.0f64;
    let mut min_x = 0u32;
    let mut min_y = 0u32;
    let mut max_x = 0u32;
    let mut max_y = 0u32;

    // Examine 8 adjacent pixels
    for outer in if OVER_WHITE { x0..=x1 } else { y0..=y1 } {
        for inner in if OVER_WHITE { y0..=y1 } else { x0..=x1 } {
            let (nx, ny) = if OVER_WHITE {
                (outer, inner)
            } else {
                (inner, outer)
            };
            if nx == x && ny == y {
                continue;
            }

            let idx = (ny * width + nx) as usize;
            let adj_pixel = a32[idx];

            // Identical pixels have a zero delta by definition, so short-circuit
            // rather than doing the arithmetic. Everything else goes through the
            // canonical kernel, which blends semi-transparent pixels against the
            // checkerboard using the **centre** pixel's offset: the JS
            // reference passes `centerPixelOffset` even for the neighbour.
            let delta = if adj_pixel == center_pixel {
                0.0
            } else if OVER_WHITE {
                brightness_delta_over_white(center_pixel, adj_pixel)
            } else {
                brightness_delta(center_pixel, adj_pixel, pos)
            };

            // Branch on the delta, not on pixel equality: two different pixels
            // can still yield a zero brightness delta, and the JS reference
            // counts those toward `zeroes` too.
            if delta == 0.0 {
                zeroes += 1;
                // If found more than 2 equal siblings, it's definitely not anti-aliasing
                if zeroes > 2 {
                    return false;
                }
            } else if delta < min_delta {
                min_delta = delta;
                min_x = nx;
                min_y = ny;
            } else if delta > max_delta {
                max_delta = delta;
                max_x = nx;
                max_y = ny;
            }
        }
    }

    // No contrast gradient means not antialiased
    if min_delta == 0.0 || max_delta == 0.0 {
        return false;
    }

    // Check if darkest/brightest sibling has many same-colored neighbors in both images
    // If either the darkest or the brightest pixel has 3+ equal siblings in both images
    // (definitely not anti-aliased), this pixel is anti-aliased
    (has_many_siblings(a32, min_x, min_y, width, height)
        && has_many_siblings(b32, min_x, min_y, width, height))
        || (has_many_siblings(a32, max_x, max_y, width, height)
            && has_many_siblings(b32, max_x, max_y, width, height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yiq::pack_pixel;

    #[test]
    fn test_solid_region_not_antialiased() {
        // Create an image with a solid region
        let mut img = Image::new(10, 10);
        let white = pack_pixel(255, 255, 255, 255);

        // Fill entire image with white
        for pixel in img.as_u32_mut() {
            *pixel = white;
        }

        // Center pixel should NOT be antialiased (all neighbors identical)
        assert!(!is_antialiased(&img, &img, 5, 5));
    }

    #[test]
    fn test_edge_pixel_handling() {
        let mut img = Image::new(10, 10);
        let white = pack_pixel(255, 255, 255, 255);

        for pixel in img.as_u32_mut() {
            *pixel = white;
        }

        // Edge pixels should not crash
        assert!(!is_antialiased(&img, &img, 0, 0));
        assert!(!is_antialiased(&img, &img, 9, 9));
        assert!(!is_antialiased(&img, &img, 0, 9));
        assert!(!is_antialiased(&img, &img, 9, 0));
    }

    #[test]
    fn test_gradient_detection() {
        // Create an image with a gradient pattern
        let mut img = Image::new(10, 10);

        // Create a simple gradient
        for y in 0..10 {
            for x in 0..10 {
                let gray = ((x + y) * 12) as u8;
                let pixel = pack_pixel(gray, gray, gray, 255);
                img.set_pixel(x, y, pixel);
            }
        }

        // A gradient pixel might be detected as AA depending on the pattern
        // This is mainly a smoke test to ensure the algorithm runs
        let _ = is_antialiased(&img, &img, 5, 5);
    }
}
