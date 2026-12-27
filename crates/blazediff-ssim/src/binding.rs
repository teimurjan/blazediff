//! What `napi.rs` and `python.rs` share: the metric names, the option
//! spellings, the dispatch and the match verdict.
//!
//! Errors come back as plain messages, so that each binding raises them as its
//! own exception type.

use crate::{
    hitchhikers_ssim, ms_ssim, perceptual_ssim, render_map, ssim, ColorSpace, HitchhikersOptions,
    MsSsimMethod, MsSsimOptions, PerceptualOptions, Plane, Pooling, Rgba8, SsimError, SsimOptions,
    SsimOutcome, DEFAULT_WEIGHTS,
};
use blazediff_shared::Image;

// ─── Metric ──────────────────────────────────────────────────────────────────

/// Which member of the family to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Metric {
    Ssim,
    MsSsim,
    HitchhikersSsim,
    PerceptualSsim,
}

impl Metric {
    /// Canonical name, as accepted below and echoed back in the result.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Metric::Ssim => "ssim",
            Metric::MsSsim => "ms-ssim",
            Metric::HitchhikersSsim => "hitchhikers-ssim",
            Metric::PerceptualSsim => "perceptual-ssim",
        }
    }

    pub(crate) fn from_name(name: Option<&str>) -> Result<Self, String> {
        let Some(name) = name else {
            return Ok(Metric::Ssim);
        };
        Self::parse(name).ok_or_else(|| {
            format!(
                "Unknown metric '{name}'. Expected one of: {}",
                Metric::NAMES.join(", ")
            )
        })
    }

    /// Every accepted spelling, matching the aliases `blazediff`'s CLI takes.
    fn parse(name: &str) -> Option<Self> {
        match normalize(name).as_str() {
            "ssim" => Some(Metric::Ssim),
            "ms-ssim" | "msssim" | "multiscale-ssim" => Some(Metric::MsSsim),
            "hitchhikers-ssim" | "hitchhikers" | "hssim" => Some(Metric::HitchhikersSsim),
            "perceptual-ssim" | "perceptual" => Some(Metric::PerceptualSsim),
            _ => None,
        }
    }

    pub(crate) const NAMES: [&'static str; 4] =
        ["ssim", "ms-ssim", "hitchhikers-ssim", "perceptual-ssim"];
}

// ─── Options ─────────────────────────────────────────────────────────────────

fn normalize(name: &str) -> String {
    name.trim().to_ascii_lowercase().replace('_', "-")
}

pub(crate) fn parse_method(name: &str) -> Result<MsSsimMethod, String> {
    match normalize(name).as_str() {
        "product" => Ok(MsSsimMethod::Product),
        "weighted-sum" | "weightedsum" | "sum" => Ok(MsSsimMethod::WeightedSum),
        other => Err(format!(
            "Unknown pooling method '{other}'. Expected one of: product, weighted-sum"
        )),
    }
}

pub(crate) fn parse_color_space(name: &str) -> Result<ColorSpace, String> {
    match normalize(name).as_str() {
        "gamma-luma" | "luma" => Ok(ColorSpace::GammaLuma),
        "lab" => Ok(ColorSpace::Lab),
        other => Err(format!(
            "Unknown color space '{other}'. Expected one of: gamma-luma, lab"
        )),
    }
}

pub(crate) fn parse_pooling(name: &str) -> Result<Pooling, String> {
    match normalize(name).as_str() {
        "mean" => Ok(Pooling::Mean),
        "mad" | "mean-absolute-deviation" => Ok(Pooling::MeanAbsoluteDeviation),
        other => Err(format!(
            "Unknown pooling '{other}'. Expected one of: mean, mad"
        )),
    }
}

pub(crate) fn weights_or_default(weights: Option<Vec<f64>>) -> Result<Vec<f64>, String> {
    match weights {
        None => Ok(DEFAULT_WEIGHTS.to_vec()),
        Some(weights) if weights.is_empty() => Err("weights must not be empty".to_string()),
        Some(weights) => Ok(weights),
    }
}

/// The options of one call, converted only for the metric that runs, so that
/// a bad value meant for another metric is never looked at.
pub(crate) trait MetricOptions {
    type Error: From<SsimError>;

    fn shared(&self) -> Result<SsimOptions, Self::Error>;
    fn ms_ssim(&self) -> Result<MsSsimOptions, Self::Error>;
    fn hitchhikers(&self) -> Result<HitchhikersOptions, Self::Error>;
    fn perceptual(&self) -> Result<PerceptualOptions, Self::Error>;
}

// ─── Running a metric ────────────────────────────────────────────────────────

/// Borrow an [`Image`]'s pixels in the shape the metrics take.
pub(crate) fn view(image: &Image) -> Rgba8<'_> {
    Rgba8::new(&image.data, image.width as usize, image.height as usize)
}

pub(crate) fn run<O: MetricOptions>(
    metric: Metric,
    image1: Rgba8<'_>,
    image2: Rgba8<'_>,
    options: &O,
) -> Result<SsimOutcome, O::Error> {
    let shared = options.shared()?;

    // Only perceptual_ssim sees colour; the rest reduce to luma first.
    if metric == Metric::PerceptualSsim {
        return Ok(perceptual_ssim(
            image1,
            image2,
            &shared,
            &options.perceptual()?,
        )?);
    }

    let plane1 = Plane::from_rgba8(image1)?;
    let plane2 = Plane::from_rgba8(image2)?;

    Ok(match metric {
        Metric::Ssim => ssim(&plane1, &plane2, &shared)?,
        Metric::MsSsim => ms_ssim(&plane1, &plane2, &shared, &options.ms_ssim()?)?,
        Metric::HitchhikersSsim => {
            hitchhikers_ssim(&plane1, &plane2, &shared, &options.hitchhikers()?)?
        }
        Metric::PerceptualSsim => unreachable!("handled above"),
    })
}

// ─── Result ──────────────────────────────────────────────────────────────────

/// How an outcome fares against `min_score`.
pub(crate) struct Verdict {
    pub(crate) match_result: bool,
    pub(crate) reason: Option<String>,
    pub(crate) below_count: u32,
    pub(crate) below_percentage: f64,
}

/// The floor is `min_score` (default 1), a policy of the bindings rather than
/// of the metrics, which have no opinion about what counts as "different
/// enough".
pub(crate) fn verdict(outcome: &SsimOutcome, min_score: Option<f64>) -> Verdict {
    let min_score = min_score.unwrap_or(1.0);
    let floor = min_score as f32;
    let below_count = outcome.map.iter().filter(|value| **value < floor).count() as u32;
    let below_percentage = if outcome.map.is_empty() {
        0.0
    } else {
        (below_count as f64 / outcome.map.len() as f64) * 100.0
    };
    // NaN fails every comparison, which is the right answer here: `ms-ssim`
    // with product pooling returns NaN for globally anticorrelated content,
    // and that is emphatically not a match.
    let match_result = outcome.score >= min_score;

    Verdict {
        match_result,
        reason: (!match_result).then(|| "score-below-threshold".to_string()),
        below_count,
        below_percentage,
    }
}

// ─── Maps ────────────────────────────────────────────────────────────────────

/// [`render_map`] into a fresh RGBA8 buffer of `width` x `height`.
pub(crate) fn render_map_rgba(
    map: &[f32],
    map_width: u32,
    map_height: u32,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let (width, height) = (width as usize, height as usize);
    let mut output = vec![0u8; width * height * 4];
    render_map(
        &mut output,
        width,
        height,
        map,
        map_width as usize,
        map_height as usize,
    );
    output
}

/// Render the local map into `path`, at the size of the compared images.
pub(crate) fn save_map(
    path: &str,
    width: u32,
    height: u32,
    outcome: &SsimOutcome,
    compression: Option<u8>,
    quality: Option<u8>,
) -> Result<(), String> {
    let mut image = Image::new(width, height);
    render_map(
        &mut image.data,
        width as usize,
        height as usize,
        &outcome.map,
        outcome.map_width,
        outcome.map_height,
    );
    blazediff_shared::save_image(
        &image,
        path,
        compression.unwrap_or(0),
        quality.unwrap_or(90),
    )
    .map_err(|e| format!("Failed to save map: {e}"))
}
