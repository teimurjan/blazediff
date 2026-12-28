//! What the N-API and PyO3 bindings have in common: loading, the two ways of
//! locating regions and the defaults they share. Each binding only converts its
//! own argument and error types.

use crate::{interpret, interpret_diff, ChangeSource, InterpretError, InterpretResult};
use blazediff::DiffOptions;
use blazediff_shared::Image;
use blazediff_ssim::{
    hitchhikers_ssim, ms_ssim, ssim, HitchhikersOptions, MsSsimOptions, Plane, Rgba8, SsimOptions,
};

/// Score at or below which a map window counts as changed when locating
/// regions with a similarity metric.
const DEFAULT_REGION_FLOOR: f64 = 0.99;

/// The knobs for the diff-driven path. Interpret keeps its own default: AA
/// pixels count unless `antialiasing` is set.
pub(crate) fn diff_options(threshold: Option<f64>, antialiasing: Option<bool>) -> DiffOptions {
    let defaults = DiffOptions::default();
    DiffOptions {
        threshold: threshold.unwrap_or(defaults.threshold),
        antialiasing: antialiasing.unwrap_or(false),
        ..defaults
    }
}

pub(crate) fn load(base_path: &str, compare_path: &str) -> Result<(Image, Image), String> {
    blazediff_shared::load_image_pair(base_path, compare_path)
        .map_err(|e| format!("Failed to load images: {e}"))
}

pub(crate) fn decode(base: &[u8], comparison: &[u8]) -> Result<(Image, Image), String> {
    blazediff_shared::decode_image_pair(base, comparison)
        .map_err(|e| format!("Failed to load images: {e}"))
}

/// Why [`interpret_to_file`] failed, so each binding can pick its error type.
pub(crate) enum PixelError {
    Interpret(InterpretError),
    Save(String),
}

/// Interpret the pixel diff between two images. The visualization is written to
/// `diff_output` only when something differs.
pub(crate) fn interpret_to_file(
    image1: &Image,
    image2: &Image,
    diff_output: Option<&str>,
    options: &DiffOptions,
    compression: Option<u8>,
    quality: Option<u8>,
) -> Result<InterpretResult, PixelError> {
    // SAFETY: the diff writes every byte before the output is saved or copied.
    let mut output = diff_output.map(|_| unsafe { Image::new_uninit(image1.width, image1.height) });
    let result =
        interpret_diff(image1, image2, output.as_mut(), options).map_err(PixelError::Interpret)?;

    if let (Some(path), Some(image)) = (diff_output, &output) {
        if result.diff_count > 0 {
            blazediff_shared::save_image(
                image,
                path,
                compression.unwrap_or(0),
                quality.unwrap_or(90),
            )
            .map_err(|e| PixelError::Save(format!("Failed to save diff: {e}")))?;
        }
    }

    Ok(result)
}

/// Interpret two images, locating the regions with a similarity metric.
///
/// `window_size_name` is how the caller's language spells that option, for the
/// error message.
pub(crate) fn interpret_metric(
    image1: &Image,
    image2: &Image,
    metric: Option<&str>,
    window_size: Option<u32>,
    window_size_name: &str,
    region_floor: Option<f64>,
) -> Result<InterpretResult, String> {
    let mut shared = SsimOptions::default();
    if let Some(size) = window_size {
        if size == 0 {
            return Err(format!("{window_size_name} must be greater than 0"));
        }
        shared.window_size = size as usize;
    }

    let plane = |image: &Image| {
        Plane::from_rgba8(Rgba8::new(
            &image.data,
            image.width as usize,
            image.height as usize,
        ))
        .map_err(|e| e.to_string())
    };
    let (plane1, plane2) = (plane(image1)?, plane(image2)?);

    let metric = metric
        .unwrap_or("ssim")
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-");
    let outcome = match metric.as_str() {
        "ssim" => ssim(&plane1, &plane2, &shared),
        "ms-ssim" | "msssim" | "multiscale-ssim" => {
            ms_ssim(&plane1, &plane2, &shared, &MsSsimOptions::default())
        }
        "hitchhikers-ssim" | "hitchhikers" | "hssim" => {
            hitchhikers_ssim(&plane1, &plane2, &shared, &HitchhikersOptions::default())
        }
        other => {
            return Err(format!(
                "Unknown metric '{other}'. Expected one of: ssim, ms-ssim, hitchhikers-ssim"
            ))
        }
    }
    .map_err(|e| e.to_string())?;

    interpret(
        image1,
        image2,
        ChangeSource::Ssim {
            outcome: &outcome,
            floor: region_floor.unwrap_or(DEFAULT_REGION_FLOOR) as f32,
        },
    )
    .map_err(|e| e.to_string())
}
