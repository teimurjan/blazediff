use crate::types::BoundingBox;

/// Why a set of regions could not be interpreted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InterpretError {
    /// The two images are not the same size, so one mask cannot describe both.
    SizeMismatch {
        img1_width: u32,
        img1_height: u32,
        img2_width: u32,
        img2_height: u32,
    },
    /// A supplied region falls outside the image. Regions arrive from callers
    /// now — including across the wasm and N-API boundaries — so this is a
    /// rejection rather than an out-of-bounds panic.
    RegionOutOfBounds {
        bbox: BoundingBox,
        width: u32,
        height: u32,
    },
    /// The diff or metric this was asked to interpret failed first.
    Producer(String),
}

impl std::fmt::Display for InterpretError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InterpretError::SizeMismatch {
                img1_width,
                img1_height,
                img2_width,
                img2_height,
            } => write!(
                f,
                "Image sizes do not match: {}x{} vs {}x{}",
                img1_width, img1_height, img2_width, img2_height
            ),
            InterpretError::RegionOutOfBounds {
                bbox,
                width,
                height,
            } => write!(
                f,
                "Region {}x{} at ({}, {}) falls outside the {}x{} image",
                bbox.width, bbox.height, bbox.x, bbox.y, width, height
            ),
            InterpretError::Producer(e) => write!(f, "{}", e),
        }
    }
}

impl std::error::Error for InterpretError {}
