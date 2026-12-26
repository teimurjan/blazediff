#!/usr/bin/env node

import gmsd, { type GmsdOptions } from "@blazediff/gmsd";
import { runScoreCommand } from "./_score-shared";

function printUsage(): void {
	console.log(`
Usage: blazediff-cli gmsd <image1> <image2> [options]

Arguments:
  image1    Path to the first image
  image2    Path to the second image

Options:
  -o, --output <path>    Output path for GMS similarity map (grayscale visualization)
  --downsample <0|1>     Downsample factor: 0=full-res, 1=2x downsample (default: 0)
  --gmsd-c <num>         Stability constant for GMSD (default: 170)
  --codec <name>         Specify codec to use (pngjs, sharp, jsquash-png)
  -h, --help             Show this help message

Examples:
  blazediff gmsd image1.png image2.png
  blazediff gmsd image1.png image2.png --downsample 1
  blazediff gmsd image1.png image2.png -o gms-map.png
`);
}

export default async function main(): Promise<void> {
	const options: GmsdOptions = { downsample: 0 };

	await runScoreCommand({
		printUsage,
		scoreLabel: "similarity score",
		mapName: "GMS map",
		valueFlags: {
			"--downsample": (value) => {
				const downsample = parseInt(value, 10);
				if (downsample !== 0 && downsample !== 1) {
					throw new Error(`Invalid downsample: ${value}. Must be 0 or 1`);
				}
				options.downsample = downsample;
			},
			"--gmsd-c": (value) => {
				const gmsdC = parseFloat(value);
				if (Number.isNaN(gmsdC) || gmsdC <= 0) {
					throw new Error(
						`Invalid gmsd-c: ${value}. Must be a positive number`,
					);
				}
				options.c = gmsdC;
			},
		},
		compare: (a, b, output) => gmsd(a, b, { ...options, output }),
	});
}

if (typeof require !== "undefined" && require.main === module) {
	main();
}
