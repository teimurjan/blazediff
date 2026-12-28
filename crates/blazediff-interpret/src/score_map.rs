use crate::region::detect_regions;
use crate::types::BoundingBox;

/// Turn a lower-resolution scalar score map into regions in image coordinates.
///
/// This is how a similarity metric becomes a region producer: threshold its
/// local map at `floor`, take connected components at map resolution, then
/// scale each box back up. The result is deliberately coarse — a box is only
/// ever as precise as the map's grid — but [`interpret`](crate::interpret) refines
/// against the source pixels before measuring anything, so the statistics it
/// derives are still per-pixel.
///
/// Scores are "higher is more similar", matching `blazediff-ssim`, so a cell
/// counts as changed when it falls *below* `floor`. `NaN` cells count as
/// changed: `ms-ssim` with product pooling yields `NaN` on globally
/// anticorrelated content, which is emphatically not a match.
pub fn regions_from_score_map(
    map: &[f32],
    map_width: usize,
    map_height: usize,
    width: u32,
    height: u32,
    floor: f32,
) -> Vec<BoundingBox> {
    if map_width == 0 || map_height == 0 || width == 0 || height == 0 {
        return Vec::new();
    }
    if map.len() < map_width * map_height {
        return Vec::new();
    }

    let changed: Vec<bool> = map[..map_width * map_height]
        .iter()
        .map(|score| !(*score >= floor))
        .collect();

    // Map cell `m` covers image pixels [m * size / map_size, (m + 1) * size / map_size),
    // so the same floor division gives both edges and the cells tile the image
    // exactly. Rounding the upper edge up instead would widen every box by a
    // pixel and make the boxes of two adjacent components overlap.
    let scale =
        |m: u32, size: u32, map_size: u32| (m as u64 * size as u64 / map_size as u64) as u32;

    detect_regions(&changed, map_width as u32, map_height as u32)
        .into_iter()
        .filter_map(|component| {
            let bbox = component.bbox;
            let x = scale(bbox.x, width, map_width as u32);
            let y = scale(bbox.y, height, map_height as u32);
            let right = scale(bbox.x + bbox.width, width, map_width as u32);
            let bottom = scale(bbox.y + bbox.height, height, map_height as u32);
            // A map cell can scale to zero pixels when the map is larger than
            // the image, which `ssim`'s 'valid' convolution never produces but
            // a caller-supplied map might.
            (right > x && bottom > y).then_some(BoundingBox {
                x,
                y,
                width: right - x,
                height: bottom - y,
            })
        })
        .collect()
}

#[cfg(test)]
mod score_map_tests {
    use super::*;

    #[test]
    fn an_all_similar_map_yields_no_regions() {
        let map = vec![1.0f32; 4 * 4];
        assert!(regions_from_score_map(&map, 4, 4, 64, 64, 0.99).is_empty());
    }

    #[test]
    fn a_low_cell_becomes_a_scaled_box() {
        let mut map = vec![1.0f32; 4 * 4];
        map[5] = 0.1; // cell (1, 1) of a 4x4 map over a 64x64 image
        let regions = regions_from_score_map(&map, 4, 4, 64, 64, 0.99);
        assert_eq!(
            regions,
            vec![BoundingBox {
                x: 16,
                y: 16,
                width: 16,
                height: 16
            }]
        );
    }

    /// The cells tile the image exactly, so a box stops where the next cell
    /// starts — including when the image size isn't a multiple of the map's,
    /// which is every 'valid' convolution the metrics produce. Rounding the
    /// upper edge up instead would hand two adjacent components a shared pixel.
    #[test]
    fn a_cell_maps_to_its_exact_slice_of_a_non_divisible_image() {
        let mut map = vec![1.0f32; 3 * 3];
        map[4] = 0.1; // cell (1, 1) of a 3x3 map over a 64x64 image
        let regions = regions_from_score_map(&map, 3, 3, 64, 64, 0.99);
        assert_eq!(
            regions,
            vec![BoundingBox {
                x: 21,
                y: 21,
                width: 21,
                height: 21
            }]
        );
    }

    #[test]
    fn adjacent_cells_merge_into_one_region() {
        let mut map = vec![1.0f32; 4 * 4];
        map[5] = 0.1;
        map[6] = 0.1;
        let regions = regions_from_score_map(&map, 4, 4, 64, 64, 0.99);
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].width, 32);
    }

    #[test]
    fn nan_counts_as_changed() {
        let mut map = vec![1.0f32; 4 * 4];
        map[0] = f32::NAN;
        assert_eq!(regions_from_score_map(&map, 4, 4, 64, 64, 0.99).len(), 1);
    }

    #[test]
    fn a_degenerate_map_yields_nothing() {
        assert!(regions_from_score_map(&[], 0, 0, 64, 64, 0.99).is_empty());
        assert!(regions_from_score_map(&[0.0], 4, 4, 64, 64, 0.99).is_empty());
    }
}
