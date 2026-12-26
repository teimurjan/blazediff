#!/usr/bin/env node

import hitchhikersSSIM, {
	type SsimOptions,
} from "@blazediff/ssim/hitchhikers-ssim";
import { runScoreCommand } from "./_score-shared";

function printUsage(): void {
	console.log(`
Usage: blazediff-cli hitchhikers-ssim <image1> <image2> [options]

Arguments:
  image1    Path to the first image
  image2    Path to the second image

Options:
  -o, --output <path>      Output path for SSIM map visualization
  --codec <name>           Specify codec to use (pngjs, sharp, jsquash-png)
  --window-size <size>     Window size (default: 11)
  --window-stride <size>   Window stride (default: windowSize for non-overlapping)
  --no-cov-pooling         Use mean pooling instead of CoV pooling
  -h, --help               Show this help message

About Hitchhiker's SSIM:
  - Uses rectangular windows with integral images (summed area tables)
  - O(1) window computation regardless of window size
  - Coefficient of Variation (CoV) pooling by default
  - Significantly faster than Gaussian-based SSIM

  Reference: "A Hitchhiker's Guide to Structural Similarity"
  (IEEE Access, 2021) by Venkataramanan et al.

Examples:
  blazediff hitchhikers-ssim image1.png image2.png
  blazediff hitchhikers-ssim image1.png image2.png -o ssim-map.png
  blazediff hitchhikers-ssim image1.png image2.png --window-size 16 --window-stride 8
  blazediff hitchhikers-ssim image1.png image2.png --no-cov-pooling
`);
}

export default async function main(): Promise<void> {
	const hitchhikers: NonNullable<SsimOptions["hitchhikers"]> = {
		covPooling: true,
	};
	const options: SsimOptions = { hitchhikers };

	await runScoreCommand({
		printUsage,
		scoreLabel: "Hitchhiker's SSIM score",
		mapName: "SSIM map",
		valueFlags: {
			"--window-size": (value) => {
				const size = Number.parseInt(value, 10);
				if (Number.isNaN(size) || size <= 0) {
					throw new Error(`Invalid window size: ${value}`);
				}
				options.windowSize = size;
			},
			"--window-stride": (value) => {
				const stride = Number.parseInt(value, 10);
				if (Number.isNaN(stride) || stride <= 0) {
					throw new Error(`Invalid window stride: ${value}`);
				}
				hitchhikers.windowStride = stride;
			},
		},
		switches: {
			"--no-cov-pooling": () => {
				hitchhikers.covPooling = false;
			},
		},
		details: () => {
			const windowSize = options.windowSize || 11;
			const windowStride = hitchhikers.windowStride || windowSize;
			return [
				`window: ${windowSize}x${windowSize} (stride: ${windowStride})`,
				`pooling: ${hitchhikers.covPooling === false ? "mean" : "CoV"}`,
			];
		},
		compare: (a, b, output) => hitchhikersSSIM(a, b, { ...options, output }),
	});
}

if (typeof require !== "undefined" && require.main === module) {
	main();
}
