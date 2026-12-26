#!/usr/bin/env node

import ssim from "@blazediff/ssim/ssim";
import { runScoreCommand } from "./_score-shared";

function printUsage(): void {
	console.log(`
Usage: blazediff-cli ssim <image1> <image2> [options]

Arguments:
  image1    Path to the first image
  image2    Path to the second image

Options:
  -o, --output <path>    Output path for SSIM map visualization
  --codec <name>         Specify codec to use (pngjs, sharp, jsquash-png)
  -h, --help             Show this help message

Examples:
  blazediff ssim image1.png image2.png
  blazediff ssim image1.png image2.png -o ssim-map.png
`);
}

export default async function main(): Promise<void> {
	await runScoreCommand({
		printUsage,
		scoreLabel: "SSIM score",
		mapName: "SSIM map",
		compare: (a, b, output) => ssim(a, b, { output }),
	});
}

if (typeof require !== "undefined" && require.main === module) {
	main();
}
