// Cache Gaussian windows to avoid recalculating
const gaussianWindow1DCache = new Map<string, Float32Array>();

/**
 * Create a 1D Gaussian window for separable convolution
 * Since Gaussian is separable: G(x,y) = G(x) * G(y)
 */
export function createGaussianWindow1D(
	size: number,
	sigma: number,
): Float32Array {
	const cacheKey = `${size}_${sigma}`;
	const cached = gaussianWindow1DCache.get(cacheKey);
	if (cached) return cached;

	const window = new Float32Array(size);
	const center = (size - 1) / 2;
	const twoSigmaSquared = 2 * sigma * sigma;
	let sum = 0;

	for (let i = 0; i < size; i++) {
		const d = i - center;
		const value = Math.exp(-(d * d) / twoSigmaSquared);
		window[i] = value;
		sum += value;
	}

	// Normalize
	for (let i = 0; i < size; i++) {
		window[i] /= sum;
	}

	gaussianWindow1DCache.set(cacheKey, window);
	return window;
}

/**
 * Mirror an index that fell outside [0, size) back inside (symmetric padding),
 * clamped for kernels wider than the image
 */
function mirrorIndex(i: number, size: number): number {
	const mirrored = i < 0 ? -i : i >= size ? 2 * size - i - 2 : i;
	return Math.max(0, Math.min(size - 1, mirrored));
}

/**
 * Downsample images by factor f using separable averaging filter
 * Matches MATLAB's: imfilter(img, ones(f,f)/f^2, 'symmetric', 'same') then subsample
 *
 * Only the samples that survive the subsampling are filtered.
 */
export function downsampleImages(
	img1: Float32Array,
	img2: Float32Array,
	width: number,
	height: number,
	f: number,
): { img1: Float32Array; img2: Float32Array; width: number; height: number } {
	const newWidth = Math.floor(width / f);
	const newHeight = Math.floor(height / f);

	// Shared temporary buffer for the horizontal pass (reused for both images)
	const temp = new Float32Array(newWidth * height);

	return {
		img1: downsample(img1, temp, width, height, f),
		img2: downsample(img2, temp, width, height, f),
		width: newWidth,
		height: newHeight,
	};
}

function downsample(
	input: Float32Array,
	temp: Float32Array,
	width: number,
	height: number,
	f: number,
): Float32Array {
	const newWidth = Math.floor(width / f);
	const newHeight = Math.floor(height / f);
	const output = new Float32Array(newWidth * newHeight);
	const pad = Math.floor(f / 2);
	// Separable filter: ones(f,f)/f^2 = ones(f,1)/f * ones(1,f)/f, in float32
	const weight = Math.fround(1 / f);

	// Horizontal pass, at the sampled columns only
	for (let y = 0; y < height; y++) {
		const rowStart = y * width;
		for (let x = 0; x < newWidth; x++) {
			let sum = 0;
			for (let k = 0; k < f; k++) {
				sum += input[rowStart + mirrorIndex(x * f + k - pad, width)] * weight;
			}
			temp[y * newWidth + x] = sum;
		}
	}

	// Vertical pass, at the sampled rows only
	for (let y = 0; y < newHeight; y++) {
		for (let x = 0; x < newWidth; x++) {
			let sum = 0;
			for (let k = 0; k < f; k++) {
				const sy = mirrorIndex(y * f + k - pad, height);
				sum += temp[sy * newWidth + x] * weight;
			}
			output[y * newWidth + x] = sum;
		}
	}

	return output;
}

/**
 * Separable 2D convolution with symmetric padding
 * Same output size as input ('same' mode)
 */
export function convolveSeparableSymmetric(
	input: Float32Array,
	output: Float32Array,
	temp: Float32Array,
	width: number,
	height: number,
	kernel1d: Float32Array,
	kernelSize: number,
): void {
	const pad = Math.floor(kernelSize / 2);

	// Step 1: Horizontal convolution with symmetric padding
	for (let y = 0; y < height; y++) {
		const rowStart = y * width;

		for (let x = 0; x < width; x++) {
			let sum = 0;
			const first = x - pad;

			if (first >= 0 && first + kernelSize <= width) {
				// Interior: the whole window is inside the row
				for (let k = 0; k < kernelSize; k++) {
					sum += input[rowStart + first + k] * kernel1d[k];
				}
			} else {
				for (let k = 0; k < kernelSize; k++) {
					sum += input[rowStart + mirrorIndex(first + k, width)] * kernel1d[k];
				}
			}

			temp[rowStart + x] = sum;
		}
	}

	// Step 2: Vertical convolution with symmetric padding
	const rowStarts = new Int32Array(kernelSize);
	for (let y = 0; y < height; y++) {
		// The padded rows are the same for every column
		for (let k = 0; k < kernelSize; k++) {
			rowStarts[k] = mirrorIndex(y + k - pad, height) * width;
		}

		for (let x = 0; x < width; x++) {
			let sum = 0;

			for (let k = 0; k < kernelSize; k++) {
				sum += temp[rowStarts[k] + x] * kernel1d[k];
			}

			output[y * width + x] = sum;
		}
	}
}
