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
 * Downsample images by factor f using separable averaging filter
 * Optimized version using 1D convolutions: faster and uses less memory
 * Matches MATLAB's: imfilter(img, ones(f,f)/f^2, 'symmetric', 'same') then subsample
 */
export function downsampleImages(
	img1: Float32Array,
	img2: Float32Array,
	width: number,
	height: number,
	f: number,
): { img1: Float32Array; img2: Float32Array; width: number; height: number } {
	// Create 1D averaging filter (separable: ones(f,f)/f^2 = ones(f,1)/f * ones(1,f)/f)
	const filter1d = new Float32Array(f);
	const filterValue = 1 / f;
	for (let i = 0; i < f; i++) {
		filter1d[i] = filterValue;
	}

	// Shared temporary buffer for separable convolution (reused for both images)
	const temp = new Float32Array(width * height);

	// Apply separable filter to img1
	const filtered1 = new Float32Array(width * height);
	convolveSeparableSymmetric(img1, filtered1, temp, width, height, filter1d, f);

	// Reuse temp buffer for img2 filtering
	const filtered2 = new Float32Array(width * height);
	convolveSeparableSymmetric(img2, filtered2, temp, width, height, filter1d, f);

	// Subsample by f
	const newWidth = Math.floor(width / f);
	const newHeight = Math.floor(height / f);
	const downsampled1 = new Float32Array(newWidth * newHeight);
	const downsampled2 = new Float32Array(newWidth * newHeight);

	for (let y = 0; y < newHeight; y++) {
		const srcRowStart = y * f * width;
		const dstRowStart = y * newWidth;
		for (let x = 0; x < newWidth; x++) {
			downsampled1[dstRowStart + x] = filtered1[srcRowStart + x * f];
			downsampled2[dstRowStart + x] = filtered2[srcRowStart + x * f];
		}
	}

	return {
		img1: downsampled1,
		img2: downsampled2,
		width: newWidth,
		height: newHeight,
	};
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

			for (let k = 0; k < kernelSize; k++) {
				let sx = x + k - pad;

				// Symmetric padding
				if (sx < 0) sx = -sx;
				else if (sx >= width) sx = 2 * width - sx - 2;
				sx = Math.max(0, Math.min(width - 1, sx));

				sum += input[rowStart + sx] * kernel1d[k];
			}

			temp[rowStart + x] = sum;
		}
	}

	// Step 2: Vertical convolution with symmetric padding
	for (let y = 0; y < height; y++) {
		for (let x = 0; x < width; x++) {
			let sum = 0;

			for (let k = 0; k < kernelSize; k++) {
				let sy = y + k - pad;

				// Symmetric padding
				if (sy < 0) sy = -sy;
				else if (sy >= height) sy = 2 * height - sy - 2;
				sy = Math.max(0, Math.min(height - 1, sy));

				sum += temp[sy * width + x] * kernel1d[k];
			}

			output[y * width + x] = sum;
		}
	}
}
