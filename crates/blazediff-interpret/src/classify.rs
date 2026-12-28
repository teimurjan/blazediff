//! Measure and label known regions: everything that happens once something
//! else has said where the change is.

use crate::chroma::compute_chroma_stats;
use crate::color_delta::compute_color_delta;
use crate::content_analysis::analyze_content;
use crate::error::InterpretError;
use crate::gradient::{compute_gradient_stats, compute_luminance_ncc};
use crate::interpretation::classify_change_type;
use crate::shape::{classify_shape, compute_shape_stats};
use crate::shifts::detect_shifts;
use crate::spatial::classify_position;
use crate::types::{self, BoundingBox, ChangeRegion};
use blazediff_shared::yiq::color_delta;
use blazediff_shared::Image;

/// YIQ squared-delta floor for treating a pixel as actually changed.
/// 100.0 corresponds to a YIQ-weighted distance of 10, roughly equivalent to
/// a perceptual delta of ~0.017 — filters near-identical pixels without
/// throwing away genuine edits.
const REFINE_DELTA_FLOOR_SQ: f32 = 100.0;

/// Refine a coarse mask down to the actually-changed pixels inside the given
/// bboxes. Pixels marked true in `input_mask` but with a tiny YIQ delta between
/// `img1` and `img2` are dropped. Used by classifier-only paths so callers can
/// pass a bbox-filled mask without polluting statistics with unchanged content.
fn refine_change_mask_in_bboxes(
    img1: &Image,
    img2: &Image,
    input_mask: &[bool],
    bboxes: &[types::BoundingBox],
    width: u32,
) -> Vec<bool> {
    let pixels1 = img1.as_u32();
    let pixels2 = img2.as_u32();
    let mut refined = input_mask.to_vec();
    for bbox in bboxes {
        let mut survivors = 0u32;
        let mut any_delta = false;
        for y in bbox.y..bbox.y + bbox.height {
            for x in bbox.x..bbox.x + bbox.width {
                let idx = (y * width + x) as usize;
                if !refined[idx] {
                    continue;
                }
                let delta = color_delta(pixels1[idx], pixels2[idx], idx).abs() as f32;
                if delta < REFINE_DELTA_FLOOR_SQ {
                    refined[idx] = false;
                    any_delta |= delta > 0.0;
                } else {
                    survivors += 1;
                }
            }
        }
        // A caller claimed a change here and the pixels do differ, just all
        // below the floor (a sub-threshold edit, e.g. a subtle uniform
        // recolor). Refining to nothing would erase the region and zero out
        // every statistic, so keep the caller's mask for this bbox. Byte-
        // identical content stays refined away.
        if survivors == 0 && any_delta {
            for y in bbox.y..bbox.y + bbox.height {
                for x in bbox.x..bbox.x + bbox.width {
                    let idx = (y * width + x) as usize;
                    refined[idx] = input_mask[idx];
                }
            }
        }
    }
    refined
}

fn count_mask_pixels(mask: &[bool], bbox: &types::BoundingBox, width: u32) -> u32 {
    let mut pixel_count = 0u32;
    for y in bbox.y..bbox.y + bbox.height {
        for x in bbox.x..bbox.x + bbox.width {
            if mask[(y * width + x) as usize] {
                pixel_count += 1;
            }
        }
    }
    pixel_count
}

pub(crate) fn classify_region_with_mask(
    img1: &Image,
    img2: &Image,
    mask: &[bool],
    bbox: types::BoundingBox,
) -> ChangeRegion {
    let width = img1.width;
    let height = img1.height;
    let total_pixels = (width * height) as f64;
    let pixel_count = count_mask_pixels(mask, &bbox, width);
    let percentage = if total_pixels > 0.0 {
        100.0 * pixel_count as f64 / total_pixels
    } else {
        0.0
    };
    let shape_stats = compute_shape_stats(mask, width, &bbox, pixel_count);
    let shape = classify_shape(&shape_stats);
    let position = classify_position(&bbox, width, height);

    let color_delta = compute_color_delta(img1, img2, mask, &bbox, width);
    let gradient_stats = compute_gradient_stats(img1, img2, mask, &bbox, width, height);
    let luminance_ncc = compute_luminance_ncc(img1, img2, mask, &bbox, width);
    let content = analyze_content(img1, img2, mask, &bbox, width, height);
    let chroma_stats = compute_chroma_stats(img1, img2, mask, &bbox, width);
    let (change_type, signals) = classify_change_type(
        &content,
        &color_delta,
        &gradient_stats,
        &shape_stats,
        &chroma_stats,
        &bbox,
        luminance_ncc,
    );

    ChangeRegion {
        bbox,
        pixel_count,
        percentage,
        position,
        shape,
        shape_stats,
        change_type,
        signals,
        confidence: signals.confidence,
        color_delta,
        gradient: gradient_stats,
        chroma: chroma_stats,
    }
}

/// Classify a known change region against a provided full-image change mask.
///
/// The mask is evaluated only inside `bbox`, so callers may pass a sparse mask
/// with one or more labeled regions already marked.
pub fn classify_region(
    img1: &Image,
    img2: &Image,
    mask: &[bool],
    bbox: types::BoundingBox,
) -> ChangeRegion {
    classify_region_with_mask(img1, img2, mask, bbox)
}

/// Classify multiple known regions, then run the same shift relabeling pass used
/// by `interpret()` so classifier-only verification can evaluate final labels.
///
/// The caller-supplied `mask` may be coarse (e.g., bbox-filled for verifier
/// tooling); we refine it to actually-changed pixels inside each bbox before
/// classification so per-pixel statistics aren't diluted by unchanged content.
pub fn classify_regions(
    img1: &Image,
    img2: &Image,
    mask: &[bool],
    bboxes: &[types::BoundingBox],
) -> Vec<ChangeRegion> {
    let width = img1.width;
    let refined = refine_change_mask_in_bboxes(img1, img2, mask, bboxes, width);
    let mut regions: Vec<ChangeRegion> = bboxes
        .iter()
        .copied()
        .map(|bbox| classify_region_with_mask(img1, img2, &refined, bbox))
        .collect();
    detect_shifts(&mut regions, img1, img2, &refined, width);
    regions
}

/// Classify boxes that may be coarser than a pixel: fill them into a mask,
/// refine that against the source pixels, then measure.
pub(crate) fn classify_coarse(
    image1: &Image,
    image2: &Image,
    boxes: &[BoundingBox],
) -> Result<(Vec<ChangeRegion>, Vec<bool>), InterpretError> {
    let (width, height) = (image1.width, image1.height);
    let total_pixels = (width as f64) * (height as f64);

    for bbox in boxes {
        // u32 arithmetic, so check the sums for overflow rather than trusting
        // `x + width <= image_width` to stay in range.
        let right = bbox.x.checked_add(bbox.width);
        let bottom = bbox.y.checked_add(bbox.height);
        let fits = matches!((right, bottom), (Some(r), Some(b)) if r <= width && b <= height);
        if !fits {
            return Err(InterpretError::RegionOutOfBounds {
                bbox: *bbox,
                width,
                height,
            });
        }
    }

    let mut mask = vec![false; (width * height) as usize];
    for bbox in boxes {
        for y in bbox.y..bbox.y + bbox.height {
            let row = (y * width) as usize;
            mask[row + bbox.x as usize..row + (bbox.x + bbox.width) as usize].fill(true);
        }
    }
    let refined = refine_change_mask_in_bboxes(image1, image2, &mask, boxes, width);

    let regions = boxes
        .iter()
        .copied()
        .map(|bbox| {
            let mut region = classify_region_with_mask(image1, image2, &refined, bbox);
            region.percentage = if total_pixels > 0.0 {
                100.0 * region.pixel_count as f64 / total_pixels
            } else {
                0.0
            };
            region
        })
        .collect();

    Ok((regions, refined))
}

/// Count the changed pixels under `regions`, charging one shared by two boxes
/// only once.
///
/// Overlap is normal for a coarse source — DOM rectangles nest and overlap —
/// and summing each region's own `pixel_count` would count the shared pixels
/// twice, which can push `diff_percentage` past 100%. Each pixel is cleared as
/// it is counted, so a second box over it finds nothing left to count.
pub(crate) fn count_masked_union(mask: &mut [bool], width: u32, regions: &[ChangeRegion]) -> u32 {
    let mut count = 0;
    for region in regions {
        let bbox = region.bbox;
        for y in bbox.y..bbox.y + bbox.height {
            let row = (y * width) as usize;
            for pixel in &mut mask[row + bbox.x as usize..row + (bbox.x + bbox.width) as usize] {
                if *pixel {
                    *pixel = false;
                    count += 1;
                }
            }
        }
    }
    count
}
