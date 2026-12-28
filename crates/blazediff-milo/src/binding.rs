//! What `napi.rs` and `python.rs` share: loading, the thread option, the match
//! verdict and the error map.
//!
//! Errors come back as plain messages, so that each binding raises them as its
//! own exception type.

use crate::{render_map, MiloOptions, MiloOutcome, Rgba8};
use blazediff_shared::Image;

// ─── Input ───────────────────────────────────────────────────────────────────

pub(crate) fn load(base_path: &str, compare_path: &str) -> Result<(Image, Image), String> {
    blazediff_shared::load_image_pair(base_path, compare_path)
        .map_err(|e| format!("Failed to load images: {e}"))
}

pub(crate) fn decode(base: &[u8], comparison: &[u8]) -> Result<(Image, Image), String> {
    blazediff_shared::decode_image_pair(base, comparison)
        .map_err(|e| format!("Failed to load images: {e}"))
}

/// Borrow an [`Image`]'s pixels in the shape the metric takes.
pub(crate) fn view(image: &Image) -> Rgba8<'_> {
    Rgba8::new(&image.data, image.width as usize, image.height as usize)
}

pub(crate) fn milo_options(threads: Option<u32>) -> MiloOptions {
    MiloOptions {
        threads: threads.map(|threads| threads as usize),
    }
}

// ─── Result ──────────────────────────────────────────────────────────────────

/// How a raw error fares against `max_error`.
pub(crate) struct Verdict {
    pub(crate) match_result: bool,
    pub(crate) reason: Option<String>,
}

/// The ceiling is `max_error` (default 0), a policy of the bindings rather than
/// of the metric.
pub(crate) fn verdict(raw_error: f64, max_error: Option<f64>) -> Verdict {
    let match_result = raw_error <= max_error.unwrap_or(0.0);

    Verdict {
        match_result,
        reason: (!match_result).then(|| "error-above-threshold".to_string()),
    }
}

// ─── Maps ────────────────────────────────────────────────────────────────────

/// [`render_map`] into a fresh RGBA8 buffer of `width` x `height`.
pub(crate) fn render_map_rgba(map: &[f32], width: u32, height: u32) -> Vec<u8> {
    let (width, height) = (width as usize, height as usize);
    let mut output = vec![0u8; width * height * 4];
    render_map(&mut output, width, height, map);
    output
}

/// Render the error map into `path`, at the size of the compared images.
pub(crate) fn save_map(
    path: &str,
    outcome: &MiloOutcome,
    compression: Option<u8>,
    quality: Option<u8>,
) -> Result<(), String> {
    let mut image = Image::new(outcome.width as u32, outcome.height as u32);
    render_map(
        &mut image.data,
        outcome.width,
        outcome.height,
        &outcome.error_map,
    );
    blazediff_shared::save_image(
        &image,
        path,
        compression.unwrap_or(0),
        quality.unwrap_or(90),
    )
    .map_err(|e| format!("Failed to save map: {e}"))
}
