//! N-API bindings for `@blazediff/ssim-native`.
//!
//! Where `blazediff`'s binding exposes one knob per metric (`metric`,
//! `minScore`, `ssimWindowSize`), this one exposes the whole crate: `k1`, `k2`,
//! `bitDepth`, MS-SSIM weights and pooling method, Hitchhiker's stride and CoV
//! pooling, every `perceptual_ssim` dial, and the local score map itself.
//!
//! Decoding comes from `blazediff-shared`, so paths and encoded buffers work the
//! same way they do in `@blazediff/core-native`: PNG, JPEG and QOI, detected by
//! extension for paths and by magic bytes for buffers.

use crate::binding::{
    parse_color_space, parse_method, parse_pooling, render_map_rgba, run, save_map, verdict, view,
    weights_or_default, Metric, MetricOptions,
};
use crate::{
    HitchhikersOptions, MsSsimMethod, MsSsimOptions, PerceptualOptions, Rgba8, SsimError,
    SsimOptions, SsimOutcome,
};
use blazediff_shared::Image;
use napi::bindgen_prelude::*;
use napi_derive::napi;

// ─── Options ─────────────────────────────────────────────────────────────────

/// Knobs specific to `ms-ssim`.
#[napi(object)]
pub struct NapiMsSsimOptions {
    /// Per-scale weights; the length sets the number of scales.
    /// Default: `[0.0448, 0.2856, 0.3001, 0.2363, 0.1333]`.
    pub weights: Option<Vec<f64>>,
    /// `"product"` (default) or `"weighted-sum"`. Product returns `NaN` for
    /// globally anticorrelated content, which is what both references do.
    pub method: Option<String>,
}

/// Knobs specific to `hitchhikers-ssim`.
#[napi(object)]
pub struct NapiHitchhikersOptions {
    /// Distance between window origins. Omit for non-overlapping windows.
    pub window_stride: Option<u32>,
    /// Pool with `1 - stddev/mean` instead of the plain mean. Default: true.
    pub cov_pooling: Option<bool>,
}

/// Knobs specific to `perceptual-ssim`. With all of them left out this
/// reduces bit-identically to `ms-ssim`.
#[napi(object)]
pub struct NapiPerceptualOptions {
    pub weights: Option<Vec<f64>>,
    /// `"product"` (default) or `"weighted-sum"`.
    pub method: Option<String>,
    /// `"gamma-luma"` (default) or `"lab"`. Only `"lab"` can see colour.
    pub color: Option<String>,
    /// Weight on each chroma channel relative to lightness. Default: 0.
    pub chroma_weight: Option<f64>,
    /// Extra octaves of downscaling applied to a*/b*. Default: 0.
    pub chroma_subsample: Option<u32>,
    /// `"mean"` (default) or `"mad"` for mean-absolute-deviation pooling.
    pub pooling: Option<String>,
    /// λ in the MAD pooling. Default: 1.
    pub deviation_weight: Option<f64>,
}

/// Everything a comparison takes.
#[napi(object)]
pub struct NapiSsimOptions {
    /// One of "ssim", "ms-ssim", "hitchhikers-ssim", "perceptual-ssim".
    /// Default: "ssim".
    pub metric: Option<String>,
    /// Score at or above which the images count as identical. Default: 1.
    pub min_score: Option<f64>,
    /// Side of the local window. Default: 11.
    pub window_size: Option<u32>,
    /// Luminance stability constant. Default: 0.01.
    pub k1: Option<f64>,
    /// Contrast stability constant. Default: 0.03.
    pub k2: Option<f64>,
    /// Sample bit depth, setting `L = 2^bitDepth - 1`. Default: 8.
    pub bit_depth: Option<u32>,
    /// Return the local score map alongside the score. Default: false —
    /// the map is a copy, and most callers only want the number.
    pub return_map: Option<bool>,
    /// PNG compression level (0-9) for a rendered map. Default: 0.
    pub compression: Option<u8>,
    /// JPEG quality (1-100) for a rendered map. Default: 90.
    pub quality: Option<u8>,
    pub ms_ssim: Option<NapiMsSsimOptions>,
    pub hitchhikers: Option<NapiHitchhikersOptions>,
    pub perceptual: Option<NapiPerceptualOptions>,
}

/// A pooled score and, on request, the map it came from.
#[napi(object)]
pub struct NapiSsimResult {
    /// Whether `score >= minScore`.
    pub match_result: bool,
    /// `null` on a match, otherwise "score-below-threshold".
    pub reason: Option<String>,
    pub metric: String,
    /// Pooled similarity. 1 means identical.
    pub score: f64,
    /// Map windows scoring below `minScore`.
    pub below_count: u32,
    /// Those windows as a percentage of the map.
    pub below_percentage: f64,
    /// Row-major local scores; present only when `returnMap` is set.
    pub map: Option<Float32Array>,
    pub map_width: u32,
    pub map_height: u32,
}

// ─── Option conversion ───────────────────────────────────────────────────────

fn invalid(message: impl AsRef<str>) -> Error {
    Error::new(Status::InvalidArg, message.as_ref().to_string())
}

fn metric_of(options: &Option<NapiSsimOptions>) -> Result<Metric> {
    Metric::from_name(options.as_ref().and_then(|o| o.metric.as_deref())).map_err(invalid)
}

impl MetricOptions for Option<NapiSsimOptions> {
    type Error = Error;

    fn shared(&self) -> Result<SsimOptions> {
        let defaults = SsimOptions::default();
        let Some(options) = self else {
            return Ok(defaults);
        };
        let window_size = options.window_size.unwrap_or(defaults.window_size as u32);
        if window_size == 0 {
            return Err(invalid("windowSize must be greater than 0"));
        }
        Ok(SsimOptions {
            window_size: window_size as usize,
            k1: options.k1.unwrap_or(defaults.k1),
            k2: options.k2.unwrap_or(defaults.k2),
            bit_depth: options.bit_depth.unwrap_or(defaults.bit_depth),
        })
    }

    fn ms_ssim(&self) -> Result<MsSsimOptions> {
        let Some(source) = self.as_ref().and_then(|o| o.ms_ssim.as_ref()) else {
            return Ok(MsSsimOptions::default());
        };
        Ok(MsSsimOptions {
            weights: weights_or_default(source.weights.clone()).map_err(invalid)?,
            method: match source.method.as_deref() {
                Some(name) => parse_method(name).map_err(invalid)?,
                None => MsSsimMethod::default(),
            },
        })
    }

    fn hitchhikers(&self) -> Result<HitchhikersOptions> {
        let Some(source) = self.as_ref().and_then(|o| o.hitchhikers.as_ref()) else {
            return Ok(HitchhikersOptions::default());
        };
        if source.window_stride == Some(0) {
            return Err(invalid("windowStride must be greater than 0"));
        }
        Ok(HitchhikersOptions {
            window_stride: source.window_stride.map(|stride| stride as usize),
            cov_pooling: source.cov_pooling.unwrap_or(true),
        })
    }

    fn perceptual(&self) -> Result<PerceptualOptions> {
        let defaults = PerceptualOptions::default();
        let Some(source) = self.as_ref().and_then(|o| o.perceptual.as_ref()) else {
            return Ok(defaults);
        };
        Ok(PerceptualOptions {
            weights: weights_or_default(source.weights.clone()).map_err(invalid)?,
            method: match source.method.as_deref() {
                Some(name) => parse_method(name).map_err(invalid)?,
                None => defaults.method,
            },
            color: match source.color.as_deref() {
                Some(name) => parse_color_space(name).map_err(invalid)?,
                None => defaults.color,
            },
            chroma_weight: source.chroma_weight.unwrap_or(defaults.chroma_weight),
            chroma_subsample: source.chroma_subsample.unwrap_or(defaults.chroma_subsample),
            pooling: match source.pooling.as_deref() {
                Some(name) => parse_pooling(name).map_err(invalid)?,
                None => defaults.pooling,
            },
            deviation_weight: source.deviation_weight.unwrap_or(defaults.deviation_weight),
        })
    }
}

// ─── Running a metric ────────────────────────────────────────────────────────

/// Every way a metric can refuse is the caller handing it something it cannot
/// work with — a mismatched pair, an image below the metric's floor, or
/// options it cannot honour — so they all surface as `InvalidArg`, carrying
/// the crate's message verbatim.
impl From<SsimError> for Error {
    fn from(error: SsimError) -> Self {
        Error::new(Status::InvalidArg, error.to_string())
    }
}

fn shape(
    metric: Metric,
    outcome: SsimOutcome,
    options: &Option<NapiSsimOptions>,
) -> NapiSsimResult {
    let verdict = verdict(&outcome, options.as_ref().and_then(|o| o.min_score));
    let return_map = options.as_ref().and_then(|o| o.return_map).unwrap_or(false);

    NapiSsimResult {
        match_result: verdict.match_result,
        reason: verdict.reason,
        metric: metric.as_str().to_string(),
        score: outcome.score,
        below_count: verdict.below_count,
        below_percentage: verdict.below_percentage,
        map_width: outcome.map_width as u32,
        map_height: outcome.map_height as u32,
        // Moved, not copied — the map is one f32 per window and callers who
        // don't ask for it shouldn't pay to marshal it.
        map: return_map.then(|| Float32Array::new(outcome.map)),
    }
}

fn compare_images(
    image1: Image,
    image2: Image,
    map_output: Option<String>,
    options: Option<NapiSsimOptions>,
) -> Result<NapiSsimResult> {
    let metric = metric_of(&options)?;
    let outcome = run(metric, view(&image1), view(&image2), &options)?;

    if let Some(path) = &map_output {
        let compression = options.as_ref().and_then(|o| o.compression);
        let quality = options.as_ref().and_then(|o| o.quality);
        save_map(
            path,
            image1.width,
            image1.height,
            &outcome,
            compression,
            quality,
        )
        .map_err(|e| Error::new(Status::GenericFailure, e))?;
    }

    Ok(shape(metric, outcome, &options))
}

// ─── Exported functions ──────────────────────────────────────────────────────

/// Compare two image files, optionally rendering the local score map to a path.
#[napi]
pub fn compare(
    base_path: String,
    compare_path: String,
    map_output: Option<String>,
    options: Option<NapiSsimOptions>,
) -> Result<NapiSsimResult> {
    let (image1, image2) =
        blazediff_shared::load_image_pair(&base_path, &compare_path).map_err(|e| {
            Error::new(
                Status::GenericFailure,
                format!("Failed to load images: {e}"),
            )
        })?;
    compare_images(image1, image2, map_output, options)
}

/// Compare two encoded image buffers (PNG, JPEG or QOI).
#[napi]
pub fn compare_buffers(
    base: &[u8],
    comparison: &[u8],
    map_output: Option<String>,
    options: Option<NapiSsimOptions>,
) -> Result<NapiSsimResult> {
    let (image1, image2) = blazediff_shared::decode_image_pair(base, comparison).map_err(|e| {
        Error::new(
            Status::GenericFailure,
            format!("Failed to load images: {e}"),
        )
    })?;
    compare_images(image1, image2, map_output, options)
}

/// Compare two raw RGBA8 buffers — no decoding, the crate's native shape.
#[napi]
pub fn compare_rgba(
    base: &[u8],
    comparison: &[u8],
    width: u32,
    height: u32,
    options: Option<NapiSsimOptions>,
) -> Result<NapiSsimResult> {
    let metric = metric_of(&options)?;
    let (width, height) = (width as usize, height as usize);
    let outcome = run(
        metric,
        Rgba8::new(base, width, height),
        Rgba8::new(comparison, width, height),
        &options,
    )?;
    Ok(shape(metric, outcome, &options))
}

/// Paint a local score map into a fresh RGBA8 buffer, dark where the score is
/// low. Nearest-neighbour stretched to `width` x `height`.
#[napi]
pub fn render_map(
    map: Float32Array,
    map_width: u32,
    map_height: u32,
    width: u32,
    height: u32,
) -> Result<Buffer> {
    let output = render_map_rgba(map.as_ref(), map_width, map_height, width, height);
    Ok(output.into())
}

/// Every metric name this binding accepts, for feature detection.
#[napi]
pub fn metrics() -> Vec<String> {
    Metric::NAMES.iter().map(|name| name.to_string()).collect()
}
