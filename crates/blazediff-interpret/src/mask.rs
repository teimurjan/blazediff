//! The marker colours that let a diff visualization be read back as a mask.

use blazediff::DiffOptions;
use blazediff_shared::Image;

/// Stable non-grayscale marker colors, so a mask can be read back out of a
/// diff visualization whatever colours the caller asked for — including
/// grayscale ones, which would otherwise be indistinguishable from background.
const MASK_DIFF_COLOR: [u8; 3] = [255, 0, 0];
const MASK_DIFF_COLOR_ALT: [u8; 3] = [0, 0, 255];
const MASK_AA_COLOR: [u8; 3] = [255, 255, 0];

/// The [`DiffOptions`] a diff must run with for
/// [`ChangeSource::Diff`](crate::ChangeSource::Diff) to be
/// able to recover its mask.
///
/// Everything except the three marker colours is taken from `options`, so
/// threshold and anti-aliasing behave exactly as the caller asked.
pub fn mask_options(options: &DiffOptions) -> DiffOptions {
    DiffOptions {
        render: blazediff::RenderOptions {
            aa_color: MASK_AA_COLOR,
            diff_color: MASK_DIFF_COLOR,
            diff_color_alt: Some(MASK_DIFF_COLOR_ALT),
            ..options.render.clone()
        },
        ..options.clone()
    }
}

/// Repaint a mask-coloured visualization in the caller's palette.
///
/// Call it after [`interpret`](crate::interpret) has read the mask, never before.
pub fn recolor_output(output: &mut Image, options: &DiffOptions) {
    let render = &options.render;
    let diff_color_alt = render.diff_color_alt.unwrap_or(render.diff_color);

    for pixel in output.data.chunks_exact_mut(4) {
        let color = match [pixel[0], pixel[1], pixel[2]] {
            MASK_DIFF_COLOR => render.diff_color,
            MASK_DIFF_COLOR_ALT => diff_color_alt,
            MASK_AA_COLOR => render.aa_color,
            _ => continue,
        };
        pixel[..3].copy_from_slice(&color);
    }
}
