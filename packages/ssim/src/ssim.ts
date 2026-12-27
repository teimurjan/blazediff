/**
 * SSIM (Structural Similarity Index) with automatic downsampling
 *
 * Reference:
 * Z. Wang, A. C. Bovik, H. R. Sheikh, and E. P. Simoncelli,
 * "Image quality assessment: From error visibility to structural similarity,"
 * IEEE Transactions on Image Processing, vol. 13, no. 4, pp. 600-612, Apr. 2004.
 *
 * This implementation matches the MATLAB ssim.m reference implementation.
 */

import { createGaussianWindow1D, downsampleImages } from "./filters";
import { checkPair } from "./image";
import rgbaToGrayscale from "./rgba-to-grayscale";
import { fillSsimMap } from "./ssim-map";
import type { Image, SsimOptions, SsimResult } from "./types";

export type {
	HitchhikersOptions,
	Image,
	MsSsimOptions,
	PoolingMethod,
	Size,
	SsimOptions,
	SsimResult,
} from "./types";

/**
 * Compute SSIM between two images with automatic downsampling
 *
 * @param a - First image (RGBA, 4 bytes per pixel)
 * @param b - Second image, the same size as `a`
 * @param options - Window, stability constants, bit depth and an optional map `output`
 * @returns The pooled score (0-1, 1 when identical), or `dimension-mismatch`
 * @throws {RangeError} When a side of the images is shorter than `windowSize`
 *
 * @example
 * ```typescript
 * const result = ssim(a, b);
 * if (result.kind === "compared") console.log(result.score);
 *
 * // With the SSIM map drawn into an RGBA buffer
 * const output = { data: new Uint8ClampedArray(width * height * 4), width, height };
 * ssim(a, b, { output });
 * ```
 */
export function ssim(
	a: Image,
	b: Image,
	options: SsimOptions = {},
): SsimResult {
	const { output } = options;
	const mismatch = checkPair(a, b, output);
	if (mismatch) return mismatch;
	return { kind: "compared", score: ssimScore(a, b, options) };
}

function ssimScore(a: Image, b: Image, options: SsimOptions): number {
	const { windowSize = 11, k1 = 0.01, k2 = 0.03, bitDepth = 8 } = options;
	const { width, height } = a;
	const output = options.output?.data;
	const L = 2 ** bitDepth - 1;

	// Convert RGBA to grayscale
	let gray1 = rgbaToGrayscale(a.data, width, height);
	let gray2 = rgbaToGrayscale(b.data, width, height);
	let currentWidth = width;
	let currentHeight = height;

	// Automatic downsampling - downsample if image is larger than 256 on any dimension
	const f = Math.max(1, Math.round(Math.min(width, height) / 256));

	if (f > 1) {
		// Downsample using averaging filter
		const downsampled = downsampleImages(
			gray1,
			gray2,
			currentWidth,
			currentHeight,
			f,
		);
		gray1 = downsampled.img1;
		gray2 = downsampled.img2;
		currentWidth = downsampled.width;
		currentHeight = downsampled.height;
	}

	// The valid convolution has no output unless the window fits in both sides
	if (currentWidth < windowSize || currentHeight < windowSize)
		throw new RangeError(
			`ssim needs at least ${windowSize}x${windowSize} pixels to fit its window, got ${currentWidth}x${currentHeight}.`,
		);

	// Create Gaussian window (1D vector for separable convolution)
	const sigma = 1.5;
	const window1d = createGaussianWindow1D(windowSize, sigma);

	// Compute SSIM
	const c1 = (k1 * L) ** 2;
	const c2 = (k2 * L) ** 2;

	// Output dimensions after valid convolution
	const outWidth = currentWidth - windowSize + 1;
	const outHeight = currentHeight - windowSize + 1;
	const outLen = outWidth * outHeight;

	// Allocate all output buffers upfront for better memory locality
	const mu1 = new Float32Array(outLen);
	const mu2 = new Float32Array(outLen);
	const sigma1Sq = new Float32Array(outLen);
	const sigma2Sq = new Float32Array(outLen);
	const sigma12 = new Float32Array(outLen);

	// Temporary buffers for separable convolution (reused across all convolutions)
	const tempBuffer = new Float32Array(currentWidth * currentHeight);

	// Compute local statistics using separable convolution
	convolveSeparable(
		gray1,
		mu1,
		tempBuffer,
		currentWidth,
		currentHeight,
		window1d,
		windowSize,
	);
	convolveSeparable(
		gray2,
		mu2,
		tempBuffer,
		currentWidth,
		currentHeight,
		window1d,
		windowSize,
	);

	// Compute squared images and products IN-PLACE (reuse gray1, gray2 buffers)
	const len = gray1.length;
	for (let i = 0; i < len; i++) {
		const g1 = gray1[i];
		const g2 = gray2[i];
		tempBuffer[i] = g1 * g2; // Store g1*g2 in temp
		gray1[i] = g1 * g1; // Reuse gray1 for gray1Sq
		gray2[i] = g2 * g2; // Reuse gray2 for gray2Sq
	}

	// Compute variance and covariance terms (reusing tempBuffer for intermediate results)
	const tempConv = new Float32Array(currentWidth * currentHeight);
	convolveSeparable(
		gray1,
		sigma1Sq,
		tempConv,
		currentWidth,
		currentHeight,
		window1d,
		windowSize,
	);
	convolveSeparable(
		gray2,
		sigma2Sq,
		tempConv,
		currentWidth,
		currentHeight,
		window1d,
		windowSize,
	);
	convolveSeparable(
		tempBuffer,
		sigma12,
		tempConv,
		currentWidth,
		currentHeight,
		window1d,
		windowSize,
	);

	// Compute SSIM map - combine all operations in one loop
	const ssimMap = new Float32Array(mu1.length);

	for (let i = 0; i < mu1.length; i++) {
		const m1 = mu1[i];
		const m2 = mu2[i];
		const m1Sq = m1 * m1;
		const m2Sq = m2 * m2;
		const m1m2 = m1 * m2;

		// Variance and covariance
		const var1 = sigma1Sq[i] - m1Sq;
		const var2 = sigma2Sq[i] - m2Sq;
		const cov12 = sigma12[i] - m1m2;

		// SSIM formula
		const numerator = (2 * m1m2 + c1) * (2 * cov12 + c2);
		const denominator = (m1Sq + m2Sq + c1) * (var1 + var2 + c2);
		ssimMap[i] = numerator / denominator;
	}

	// Fill output buffer with SSIM map if provided
	if (output) {
		const mapWidth = currentWidth - windowSize + 1;
		const mapHeight = currentHeight - windowSize + 1;
		fillSsimMap(output, ssimMap, mapWidth, mapHeight, width, height);
	}

	// Compute mean SSIM
	let sum = 0;
	for (let i = 0; i < ssimMap.length; i++) {
		sum += ssimMap[i];
	}

	return sum / ssimMap.length;
}

/**
 * Separable 2D convolution with 'valid' mode
 * Performs: output = conv2(conv2(input, kernel_horizontal), kernel_vertical)
 * This is ~2x faster than direct 2D convolution for square kernels
 *
 * @param input - Input image
 * @param output - Pre-allocated output buffer (valid size)
 * @param temp - Pre-allocated temporary buffer (same size as input)
 * @param width - Image width
 * @param height - Image height
 * @param kernel1d - 1D Gaussian kernel
 * @param kernelSize - Kernel size
 */
function convolveSeparable(
	input: Float32Array,
	output: Float32Array,
	temp: Float32Array,
	width: number,
	height: number,
	kernel1d: Float32Array,
	kernelSize: number,
): void {
	const pad = Math.floor(kernelSize / 2);

	// Step 1: Horizontal convolution (input -> temp)
	// Process interior pixels (fast path - no bounds checking)
	for (let y = 0; y < height; y++) {
		const rowStart = y * width;

		// Left border (with bounds checking)
		for (let x = 0; x < pad; x++) {
			let sum = 0;
			for (let k = 0; k < kernelSize; k++) {
				const xSrc = x + k - pad;
				const xClamped = Math.max(0, Math.min(width - 1, xSrc));
				sum += input[rowStart + xClamped] * kernel1d[k];
			}
			temp[rowStart + x] = sum;
		}

		// Interior (fast - no bounds checking)
		for (let x = pad; x < width - pad; x++) {
			let sum = 0;
			const srcStart = rowStart + x - pad;
			for (let k = 0; k < kernelSize; k++) {
				sum += input[srcStart + k] * kernel1d[k];
			}
			temp[rowStart + x] = sum;
		}

		// Right border (with bounds checking)
		for (let x = width - pad; x < width; x++) {
			let sum = 0;
			for (let k = 0; k < kernelSize; k++) {
				const xSrc = x + k - pad;
				const xClamped = Math.max(0, Math.min(width - 1, xSrc));
				sum += input[rowStart + xClamped] * kernel1d[k];
			}
			temp[rowStart + x] = sum;
		}
	}

	// Step 2: Vertical convolution with 'valid' output (temp -> output)
	const outWidth = width - kernelSize + 1;
	const outHeight = height - kernelSize + 1;

	let outIdx = 0;
	for (let y = 0; y < outHeight; y++) {
		for (let x = 0; x < outWidth; x++) {
			let sum = 0;
			const srcX = x + pad;

			for (let k = 0; k < kernelSize; k++) {
				const srcY = y + k;
				sum += temp[srcY * width + srcX] * kernel1d[k];
			}

			output[outIdx++] = sum;
		}
	}
}

export default ssim;
