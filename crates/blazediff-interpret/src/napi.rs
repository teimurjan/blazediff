//! N-API bindings for `@blazediff/interpret-native`.
//!
//! This crate sits above both producers, so the binding can run either of them
//! and interpret the result: a pixel diff for exact regions, a similarity
//! metric for a coarse map. Both come out as the same `InterpretResult`.

use crate::binding::{self, PixelError};
use crate::{interpret, interpret_diff, ChangeSource};
use blazediff::DiffOptions;
use blazediff_shared::Image;
use napi::bindgen_prelude::*;
use napi_derive::napi;

/// Options for the diff-driven path.
#[napi(object)]
pub struct NapiInterpretOptions {
    /// Color difference threshold (0.0-1.0). Lower = more strict. Default: 0.1
    pub threshold: Option<f64>,
    /// Enable anti-aliasing detection to exclude AA pixels. Default: false
    pub antialiasing: Option<bool>,
    /// PNG compression level (0-9) for a written diff image. Default: 0
    pub compression: Option<u8>,
    /// JPEG quality (1-100) for a written diff image. Default: 90
    pub quality: Option<u8>,
}

/// Options for the metric-driven path.
#[napi(object)]
pub struct NapiSsimInterpretOptions {
    /// One of "ssim", "ms-ssim", "hitchhikers-ssim". Default: "ssim"
    pub metric: Option<String>,
    /// Local window size. Default: 11
    pub window_size: Option<u32>,
    /// Score at or below which a map window counts as changed. Default: 0.99
    pub region_floor: Option<f64>,
}

/// A region supplied by the caller, in image coordinates.
#[napi(object)]
pub struct NapiRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

fn diff_options(options: &Option<NapiInterpretOptions>) -> DiffOptions {
    match options {
        Some(options) => binding::diff_options(options.threshold, options.antialiasing),
        // Without an options object the pixel diff's own defaults apply.
        None => DiffOptions::default(),
    }
}

fn load_failure(message: String) -> Error {
    Error::new(Status::GenericFailure, message)
}

fn load(base: &str, comparison: &str) -> Result<(Image, Image)> {
    binding::load(base, comparison).map_err(load_failure)
}

fn to_value(result: crate::InterpretResult) -> Result<serde_json::Value> {
    serde_json::to_value(&result)
        .map_err(|e| Error::new(Status::GenericFailure, format!("Failed to serialize: {e}")))
}

fn interpret_err(e: crate::InterpretError) -> Error {
    Error::new(Status::InvalidArg, e.to_string())
}

/// Interpret the pixel diff between two images, optionally writing the
/// visualization to `diff_output`.
#[napi]
pub fn interpret_images(
    base_path: String,
    compare_path: String,
    diff_output: Option<String>,
    options: Option<NapiInterpretOptions>,
) -> Result<serde_json::Value> {
    let (image1, image2) = load(&base_path, &compare_path)?;
    let result = binding::interpret_to_file(
        &image1,
        &image2,
        diff_output.as_deref(),
        &diff_options(&options),
        options.as_ref().and_then(|o| o.compression),
        options.as_ref().and_then(|o| o.quality),
    )
    .map_err(|e| match e {
        PixelError::Interpret(e) => interpret_err(e),
        PixelError::Save(message) => Error::new(Status::GenericFailure, message),
    })?;

    to_value(result)
}

/// Interpret two encoded image buffers (PNG, JPEG or QOI).
#[napi]
pub fn interpret_buffers(
    base: &[u8],
    comparison: &[u8],
    options: Option<NapiInterpretOptions>,
) -> Result<serde_json::Value> {
    let (image1, image2) = binding::decode(base, comparison).map_err(load_failure)?;
    let result =
        interpret_diff(&image1, &image2, None, &diff_options(&options)).map_err(interpret_err)?;
    to_value(result)
}

/// Interpret two images, locating the regions with a similarity metric instead
/// of a pixel diff.
///
/// The map's grid is coarse, so the boxes are blocky; the statistics are not,
/// because each box is refined against the source pixels before it is measured.
#[napi]
pub fn interpret_ssim(
    base_path: String,
    compare_path: String,
    options: Option<NapiSsimInterpretOptions>,
) -> Result<serde_json::Value> {
    let (image1, image2) = load(&base_path, &compare_path)?;

    let result = binding::interpret_metric(
        &image1,
        &image2,
        options.as_ref().and_then(|o| o.metric.as_deref()),
        options.as_ref().and_then(|o| o.window_size),
        "windowSize",
        options.as_ref().and_then(|o| o.region_floor),
    )
    .map_err(|message| Error::new(Status::InvalidArg, message))?;
    to_value(result)
}

/// Interpret regions the caller already knows about.
#[napi]
pub fn interpret_regions(
    base_path: String,
    compare_path: String,
    regions: Vec<NapiRegion>,
) -> Result<serde_json::Value> {
    let (image1, image2) = load(&base_path, &compare_path)?;
    let boxes: Vec<crate::BoundingBox> = regions
        .into_iter()
        .map(|r| crate::BoundingBox {
            x: r.x,
            y: r.y,
            width: r.width,
            height: r.height,
        })
        .collect();
    let result =
        interpret(&image1, &image2, ChangeSource::Regions(&boxes)).map_err(interpret_err)?;
    to_value(result)
}
