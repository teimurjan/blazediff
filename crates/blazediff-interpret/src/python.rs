//! PyO3 bindings for the `blazediff-interpret` wheel.
//!
//! Mirrors `napi.rs`: this crate sits above both producers, so the binding can
//! run either of them and interpret the result — a pixel diff for exact regions,
//! a similarity metric for a coarse map — and both come out as the same
//! `InterpretResult`, handed over as a plain dict.

use crate::binding::{self, diff_options, PixelError};
use crate::{interpret, interpret_diff, BoundingBox, ChangeSource};
use blazediff_shared::Image;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyMapping;

fn invalid(message: impl AsRef<str>) -> PyErr {
    PyValueError::new_err(message.as_ref().to_string())
}

impl From<crate::InterpretError> for PyErr {
    fn from(error: crate::InterpretError) -> Self {
        PyValueError::new_err(error.to_string())
    }
}

fn load(base_path: &str, compare_path: &str) -> PyResult<(Image, Image)> {
    binding::load(base_path, compare_path).map_err(invalid)
}

/// `InterpretResult` already derives `Serialize`, so the whole nested shape
/// crosses as a dict without a second set of `#[pyclass]` declarations. Keys
/// stay camelCase, matching the N-API result and the CLI's `--json`.
fn to_dict(py: Python<'_>, result: crate::InterpretResult) -> PyResult<PyObject> {
    pythonize::pythonize(py, &result)
        .map(|value| value.unbind())
        .map_err(|e| invalid(format!("Failed to serialize: {e}")))
}

/// A caller-supplied region: `(x, y, width, height)`, or any mapping carrying
/// those four keys — which is the shape a prior result's `bbox` comes back in,
/// so regions round-trip without being rewritten.
fn bounding_box(region: &Bound<'_, PyAny>) -> PyResult<BoundingBox> {
    if let Ok(mapping) = region.downcast::<PyMapping>() {
        let field = |name: &str| -> PyResult<u32> {
            mapping
                .get_item(name)
                .map_err(|_| invalid(format!("region is missing '{name}'")))?
                .extract()
        };
        return Ok(BoundingBox {
            x: field("x")?,
            y: field("y")?,
            width: field("width")?,
            height: field("height")?,
        });
    }
    let (x, y, width, height) = region.extract().map_err(|_| {
        invalid("region must be an (x, y, width, height) tuple or a mapping with those keys")
    })?;
    Ok(BoundingBox {
        x,
        y,
        width,
        height,
    })
}

/// Interpret the pixel diff between two images, optionally writing the
/// visualization to `diff_output`.
#[pyfunction]
#[pyo3(signature = (
    base_path,
    compare_path,
    diff_output=None,
    *,
    threshold=None,
    antialiasing=None,
    compression=None,
    quality=None,
))]
#[allow(clippy::too_many_arguments)]
fn interpret_images(
    py: Python<'_>,
    base_path: &str,
    compare_path: &str,
    diff_output: Option<&str>,
    threshold: Option<f64>,
    antialiasing: Option<bool>,
    compression: Option<u8>,
    quality: Option<u8>,
) -> PyResult<PyObject> {
    let (image1, image2) = load(base_path, compare_path)?;
    let options = diff_options(threshold, antialiasing);

    let result = binding::interpret_to_file(
        &image1,
        &image2,
        diff_output,
        &options,
        compression,
        quality,
    )
    .map_err(|e| match e {
        PixelError::Interpret(e) => PyErr::from(e),
        PixelError::Save(message) => invalid(message),
    })?;

    to_dict(py, result)
}

/// Interpret two encoded images (PNG, JPEG or QOI) held in `bytes`.
#[pyfunction]
#[pyo3(signature = (
    base,
    comparison,
    *,
    threshold=None,
    antialiasing=None,
    compression=None,
))]
fn interpret_buffers(
    py: Python<'_>,
    base: &[u8],
    comparison: &[u8],
    threshold: Option<f64>,
    antialiasing: Option<bool>,
    compression: Option<u8>,
) -> PyResult<PyObject> {
    // Kept so existing callers still bind; no image is written here.
    let _ = compression;
    let (image1, image2) = binding::decode(base, comparison).map_err(invalid)?;
    let result = interpret_diff(
        &image1,
        &image2,
        None,
        &diff_options(threshold, antialiasing),
    )?;
    to_dict(py, result)
}

/// Interpret two images, locating the regions with a similarity metric instead
/// of a pixel diff.
///
/// The map's grid is coarse, so the boxes are blocky; the statistics are not,
/// because each box is refined against the source pixels before it is measured.
#[pyfunction]
#[pyo3(signature = (base_path, compare_path, *, metric=None, window_size=None, region_floor=None))]
fn interpret_ssim(
    py: Python<'_>,
    base_path: &str,
    compare_path: &str,
    metric: Option<&str>,
    window_size: Option<u32>,
    region_floor: Option<f64>,
) -> PyResult<PyObject> {
    let (image1, image2) = load(base_path, compare_path)?;

    let result = binding::interpret_metric(
        &image1,
        &image2,
        metric,
        window_size,
        "window_size",
        region_floor,
    )
    .map_err(invalid)?;
    to_dict(py, result)
}

/// Interpret regions the caller already knows about.
#[pyfunction]
fn interpret_regions(
    py: Python<'_>,
    base_path: &str,
    compare_path: &str,
    regions: Vec<Bound<'_, PyAny>>,
) -> PyResult<PyObject> {
    let (image1, image2) = load(base_path, compare_path)?;
    let boxes = regions
        .iter()
        .map(bounding_box)
        .collect::<PyResult<Vec<_>>>()?;
    let result = interpret(&image1, &image2, ChangeSource::Regions(&boxes))?;
    to_dict(py, result)
}

#[pymodule]
fn blazediff_interpret(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(interpret_images, m)?)?;
    m.add_function(wrap_pyfunction!(interpret_buffers, m)?)?;
    m.add_function(wrap_pyfunction!(interpret_ssim, m)?)?;
    m.add_function(wrap_pyfunction!(interpret_regions, m)?)?;
    Ok(())
}
