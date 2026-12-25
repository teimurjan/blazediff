/**
 * MS-SSIM (Multi-Scale Structural Similarity Index)
 *
 * Reference:
 * Z. Wang, E. P. Simoncelli and A. C. Bovik, "Multi-scale structural similarity
 * for image quality assessment," Invited Paper, IEEE Asilomar Conference on
 * Signals, Systems and Computers, Nov. 2003
 *
 * This implementation matches the original MATLAB implementation exactly.
 */

import {
	convolveSeparableSymmetric,
	createGaussianWindow1D,
	downsampleImages,
} from "./filters";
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

const DEFAULT_WEIGHTS = [0.0448, 0.2856, 0.3001, 0.2363, 0.1333];

/** SSIM statistics for a single scale. */
interface ScaleResult {
	/** Mean SSIM (luminance × contrast × structure) */
	mssim: number;
	/** Contrast-structure component only (for MS-SSIM) */
	mcs: number;
	/** SSIM map (per-pixel SSIM values) */
	ssimMap: Float32Array;
}

/**
 * Compute MS-SSIM between two images
 *
 * @param a - First image (RGBA, 4 bytes per pixel)
 * @param b - Second image, the same size as `a`
 * @param options - Shared SSIM knobs, `msSsim` weights and pooling, and an optional map `output`
 * @returns The pooled score (0-1, 1 when identical), or `dimension-mismatch`
 *
 * @example
 * ```typescript
 * const result = msssim(a, b, { msSsim: { method: "weighted-sum" } });
 * if (result.kind === "compared") console.log(result.score);
 * ```
 */
export function msssim(
	a: Image,
	b: Image,
	options: SsimOptions = {},
): SsimResult {
	const mismatch = checkPair(a, b, options.output);
	if (mismatch) return mismatch;
	return { kind: "compared", score: msssimScore(a, b, options) };
}

function msssimScore(a: Image, b: Image, options: SsimOptions): number {
	const { windowSize = 11, k1 = 0.01, k2 = 0.03, bitDepth = 8 } = options;
	const { weights: weight = DEFAULT_WEIGHTS, method = "product" } =
		options.msSsim ?? {};
	if (method !== "product" && method !== "weighted-sum")
		throw new RangeError(
			`Unknown msSsim.method: ${method}. Expected "product" or "weighted-sum".`,
		);
	const level = weight.length;
	const { width, height } = a;
	const output = options.output?.data;

	// Convert RGBA to grayscale
	let gray1 = rgbaToGrayscale(a.data, width, height);
	let gray2 = rgbaToGrayscale(b.data, width, height);
	let currentWidth = width;
	let currentHeight = height;

	const mssimArray: number[] = [];
	const mcsArray: number[] = [];
	let ssimMapAtFinestScale: Float32Array | undefined;

	// Process each scale
	for (let l = 0; l < level; l++) {
		// Compute SSIM at current scale
		const result = computeSsimAtScale(
			gray1,
			gray2,
			currentWidth,
			currentHeight,
			windowSize,
			k1,
			k2,
			bitDepth,
		);

		mssimArray.push(result.mssim);
		mcsArray.push(result.mcs);

		// Store SSIM map from the finest scale (last level) for visualization
		if (l === level - 1 && output) {
			ssimMapAtFinestScale = result.ssimMap;
		}

		// Don't downsample after the last level
		if (l < level - 1) {
			// Downsample for next iteration
			const downsampled = downsampleImages(
				gray1,
				gray2,
				currentWidth,
				currentHeight,
				2,
			);
			gray1 = downsampled.img1;
			gray2 = downsampled.img2;
			currentWidth = downsampled.width;
			currentHeight = downsampled.height;
		}
	}

	// Fill output buffer with SSIM map if provided
	if (output && ssimMapAtFinestScale) {
		fillSsimMap(
			output,
			ssimMapAtFinestScale,
			currentWidth,
			currentHeight,
			width,
			height,
		);
	}

	// Combine scales using specified method
	if (method === "product") {
		// Product method: product of (mcs^weight) for levels 1 to n-1, times (mssim^weight) for level n
		let overallMssim = 1;

		// Multiply contrast-structure components for all levels except the last
		for (let l = 0; l < level - 1; l++) {
			overallMssim *= mcsArray[l] ** weight[l];
		}

		// Multiply by full SSIM at the finest scale
		overallMssim *= mssimArray[level - 1] ** weight[level - 1];

		return overallMssim;
	} else {
		// Weighted sum method
		const normalizedWeight = weight.map(
			(w) => w / weight.reduce((a, b) => a + b, 0),
		);
		let overallMssim = 0;

		// Sum contrast-structure components for all levels except the last
		for (let l = 0; l < level - 1; l++) {
			overallMssim += mcsArray[l] * normalizedWeight[l];
		}

		// Add full SSIM at the finest scale
		overallMssim += mssimArray[level - 1] * normalizedWeight[level - 1];

		return overallMssim;
	}
}

/**
 * Compute SSIM at a single scale with separable convolution
 * Returns both MSSIM (full) and MCS (contrast-structure only)
 * Optimized version with memory reuse and separable filtering
 */
function computeSsimAtScale(
	gray1: Float32Array,
	gray2: Float32Array,
	width: number,
	height: number,
	windowSize: number,
	k1: number,
	k2: number,
	bitDepth: number,
): ScaleResult {
	const L = 2 ** bitDepth - 1;
	const c1 = (k1 * L) ** 2;
	const c2 = (k2 * L) ** 2;

	// Get cached 1D Gaussian window for separable convolution
	const window1d = createGaussianWindow1D(windowSize, 1.5);

	// Allocate output arrays once
	const mu1 = new Float32Array(width * height);
	const mu2 = new Float32Array(width * height);
	const sigma1Sq = new Float32Array(width * height);
	const sigma2Sq = new Float32Array(width * height);
	const sigma12 = new Float32Array(width * height);

	// Allocate temporary buffers for separable convolution
	const tempBuffer1 = new Float32Array(width * height);
	const tempBuffer2 = new Float32Array(width * height);

	// Compute means using separable convolution
	convolveSeparableSymmetric(
		gray1,
		mu1,
		tempBuffer1,
		width,
		height,
		window1d,
		windowSize,
	);
	convolveSeparableSymmetric(
		gray2,
		mu2,
		tempBuffer1,
		width,
		height,
		window1d,
		windowSize,
	);

	// Compute squared images and products
	const gray1Sq = new Float32Array(width * height);
	const gray2Sq = new Float32Array(width * height);
	const gray1gray2 = new Float32Array(width * height);

	const len = gray1.length;
	for (let i = 0; i < len; i++) {
		const g1 = gray1[i];
		const g2 = gray2[i];
		gray1Sq[i] = g1 * g1;
		gray2Sq[i] = g2 * g2;
		gray1gray2[i] = g1 * g2;
	}

	// Compute variance/covariance terms
	convolveSeparableSymmetric(
		gray1Sq,
		sigma1Sq,
		tempBuffer1,
		width,
		height,
		window1d,
		windowSize,
	);
	convolveSeparableSymmetric(
		gray2Sq,
		sigma2Sq,
		tempBuffer1,
		width,
		height,
		window1d,
		windowSize,
	);
	convolveSeparableSymmetric(
		gray1gray2,
		sigma12,
		tempBuffer2,
		width,
		height,
		window1d,
		windowSize,
	);

	// Compute SSIM map components with mean subtraction
	let mssimSum = 0;
	let mcsSum = 0;
	const ssimMap = new Float32Array(mu1.length);

	for (let i = 0; i < mu1.length; i++) {
		const m1 = mu1[i];
		const m2 = mu2[i];
		const m1Sq = m1 * m1;
		const m2Sq = m2 * m2;
		const m1m2 = m1 * m2;

		// Variance and covariance (subtract mean squares)
		const var1 = sigma1Sq[i] - m1Sq;
		const var2 = sigma2Sq[i] - m2Sq;
		const cov12 = sigma12[i] - m1m2;

		// Luminance component
		const l = (2 * m1m2 + c1) / (m1Sq + m2Sq + c1);

		// Contrast-structure component
		const cs = (2 * cov12 + c2) / (var1 + var2 + c2);

		// SSIM = luminance × contrast-structure
		const ssim = l * cs;

		ssimMap[i] = ssim;
		mssimSum += ssim;
		mcsSum += cs;
	}

	return {
		mssim: mssimSum / mu1.length,
		mcs: mcsSum / mu1.length,
		ssimMap,
	};
}

export default msssim;
